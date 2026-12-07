use std::path::PathBuf;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use loco_rs::{
    app::AppContext,
    config::Config,
    environment::Environment,
};
use ruang_siap_backend::{
    app::App,
    controllers,
    migration::Migrator,
    services::{
        auth::seed_private_users,
        catalog::{
            QualificationEntry, evaluate_major_match, format_close_label_wib, import_data_dir,
            mark_formation_superseded, normalize_major, validate_data_dir,
        },
    },
};
use sea_orm::{ConnectionTrait, Database, DatabaseBackend, Statement};
use sea_orm_migration::MigratorTrait;
use tower::ServiceExt;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

async fn setup_test_router() -> (Router, AppContext) {
    let db = Database::connect("sqlite::memory:")
        .await
        .expect("connect sqlite memory");
    db.execute_unprepared("PRAGMA foreign_keys = ON;")
        .await
        .expect("enable fk");
    Migrator::up(&db, None).await.expect("run migrations");

    seed_private_users(&db).await.expect("seed 2 private users");
    import_data_dir(&db, &data_dir())
        .await
        .expect("import verified data");

    let config: Config = Environment::Test.load().expect("load config/test.yaml");

    let ctx = AppContext::builder(Environment::Test, db, config).build();

    let router = loco_rs::controller::AppRoutes::with_default_routes()
        .add_route(controllers::auth::routes())
        .add_route(controllers::catalog::routes())
        .to_router::<App>(ctx.clone(), Router::new())
        .expect("build router");

    (router, ctx)
}

async fn body_json(res: axum::response::Response) -> serde_json::Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or_else(|e| {
        panic!(
            "invalid json ({e}): {}",
            String::from_utf8_lossy(&bytes)
        )
    })
}

async fn login_cookie(router: &Router, email: &str, password: &str) -> String {
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::json!({ "email": email, "password": password }).to_string(),
        ))
        .unwrap();

    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK, "login failed for {email}");
    let set_cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .expect("missing Set-Cookie header")
        .to_str()
        .unwrap()
        .to_string();
    set_cookie.split(';').next().unwrap().to_string()
}

#[test]
fn test_major_match_kemlu_equivalence_is_strictly_agency_scoped() {
    let kemlu_quals = vec![
        QualificationEntry {
            raw_label: "S-1 Teknik Informatika".into(),
            normalized_label: normalize_major("S-1 Teknik Informatika"),
            education_level: "S-1".into(),
            match_type: "tercantum".into(),
            scope_agency_code: None,
            evidence_source_id: "SRC-KEMLU-FORMASI-64".into(),
        },
        QualificationEntry {
            raw_label: "S-1 Informatika".into(),
            normalized_label: normalize_major("S-1 Informatika"),
            education_level: "S-1".into(),
            match_type: "padanan_resmi".into(),
            scope_agency_code: Some("KEMLU".into()),
            evidence_source_id: "SRC-KEMLU-FAQ-2026".into(),
        },
    ];

    // Inside KEMLU: S-1 Informatika is Padanan resmi
    let kemlu_eval = evaluate_major_match("S-1 Informatika", "S-1", "KEMLU", "S-1", &kemlu_quals);
    assert_eq!(kemlu_eval.status, "Padanan resmi");
    assert_eq!(
        kemlu_eval.evidence_source_id.as_deref(),
        Some("SRC-KEMLU-FAQ-2026")
    );

    // Even if a KEMLU padanan row were mistakenly inspected under KEMENTAN, agency scope blocks leakage!
    let leaked_eval =
        evaluate_major_match("S-1 Informatika", "S-1", "KEMENTAN", "S-1", &kemlu_quals);
    assert_eq!(leaked_eval.status, "Tidak tercantum");

    // S-1 user viewing D-III formation must be Tidak tercantum
    let d3_quals = vec![QualificationEntry {
        raw_label: "D-III Teknik Informatika".into(),
        normalized_label: normalize_major("D-III Teknik Informatika"),
        education_level: "D-III".into(),
        match_type: "tercantum".into(),
        scope_agency_code: None,
        evidence_source_id: "SRC-KEJAKSAAN-PENG1-2026".into(),
    }];
    let d3_eval = evaluate_major_match(
        "S-1 Teknik Informatika",
        "S-1",
        "KEJAKSAAN",
        "D-III",
        &d3_quals,
    );
    assert_eq!(d3_eval.status, "Tidak tercantum");
}

#[test]
fn test_closing_date_without_time_shows_jam_perlu_dicek() {
    assert_eq!(
        format_close_label_wib("2026-12-21", None),
        "21 Desember 2026 · Jam perlu dicek"
    );
    assert_eq!(
        format_close_label_wib("2026-12-21", Some("Jam perlu dicek")),
        "21 Desember 2026 · Jam perlu dicek"
    );
    assert_eq!(
        format_close_label_wib("2026-12-21", Some("23:59")),
        "21 Desember 2026, pukul 23:59 WIB"
    );
}

#[test]
fn test_real_dataset_validates_cleanly() {
    let ds = validate_data_dir(&data_dir()).expect("real data/ files must validate");
    assert!(ds.sources.sources.len() >= 25);
    assert_eq!(ds.formations.len(), 18);
    assert!(ds.schedules.events.len() >= 15);
}

#[tokio::test]
async fn test_idempotent_reimport_and_addendum_superseding() {
    let (router, ctx) = setup_test_router().await;

    let count_rows = |tbl: &'static str| {
        let db = ctx.db.clone();
        async move {
            db.query_one_raw(Statement::from_string(
                DatabaseBackend::Sqlite,
                format!("SELECT COUNT(*) AS cnt FROM {tbl}"),
            ))
            .await
            .unwrap()
            .unwrap()
            .try_get::<i64>("", "cnt")
            .unwrap()
        }
    };

    let before_sources = count_rows("sources").await;
    let before_formations = count_rows("formations").await;
    let before_quals = count_rows("qualifications").await;
    let before_schedules = count_rows("schedule_events").await;

    // Import a second time -> counts must remain identical
    import_data_dir(&ctx.db, &data_dir())
        .await
        .expect("re-import must succeed");

    assert_eq!(before_sources, count_rows("sources").await);
    assert_eq!(before_formations, count_rows("formations").await);
    assert_eq!(before_quals, count_rows("qualifications").await);
    assert_eq!(before_schedules, count_rows("schedule_events").await);

    // Addendum superseding hides old formation from published API list
    mark_formation_superseded(&ctx.db, "FRM-KEJ-PRANKOM-D3")
        .await
        .expect("supersede formation");

    let cookie = login_cookie(&router, "adit@ruangsiap.local", "ruangsiap-adit-2026").await;
    let req = Request::builder()
        .method(Method::GET)
        .uri("/api/formations")
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let json = body_json(res).await;
    assert_eq!(json["total"].as_u64().unwrap(), (before_formations - 1) as u64);
}

#[tokio::test]
async fn test_two_account_isolation_and_auth_guards() {
    let (router, _ctx) = setup_test_router().await;

    // Unauthenticated request must be rejected with 401
    let unauth_res = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/formations")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth_res.status(), StatusCode::UNAUTHORIZED);

    // Login Adit and Partner separately
    let adit_cookie = login_cookie(&router, "adit@ruangsiap.local", "ruangsiap-adit-2026").await;
    let partner_cookie =
        login_cookie(&router, "pasangan@ruangsiap.local", "ruangsiap-pasangan-2026").await;

    // Adit saves a formation with private note & checks a checklist item
    let add_res = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/shortlists")
                .header(header::COOKIE, &adit_cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "formation_id": "FRM-KEJ-SANDIMAN-01",
                        "personal_notes": "Catatan privat Adit"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(add_res.status(), StatusCode::OK);

    let chk_res = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri("/api/checklists/sscasn-account")
                .header(header::COOKIE, &adit_cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({ "is_checked": true }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(chk_res.status(), StatusCode::OK);

    // Partner sees ZERO shortlists, ZERO checked checklist items, and gets 404 when trying to mutate Adit's shortlist note
    let partner_shl = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/shortlists")
                .header(header::COOKIE, &partner_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(partner_shl.status(), StatusCode::OK);
    assert_eq!(body_json(partner_shl).await.as_array().unwrap().len(), 0);

    let partner_patch = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri("/api/shortlists/FRM-KEJ-SANDIMAN-01")
                .header(header::COOKIE, &partner_cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({ "personal_notes": "Ubah ilegal" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(partner_patch.status(), StatusCode::NOT_FOUND);

    // Verify Partner's formations evaluation uses Partner's major (S-1 Informatika -> Kemlu is Padanan resmi, BGN Prankom is Tercantum!)
    let partner_forms = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/formations")
                .header(header::COOKIE, &partner_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let forms_json = body_json(partner_forms).await;
    assert_eq!(forms_json["evaluated_for_major"], "S-1 Informatika");
    let items = forms_json["items"].as_array().unwrap();
    let kemlu = items.iter().find(|i| i["id"] == "FRM-KEMLU-PID-64").unwrap();
    assert_eq!(kemlu["profile_match"]["status"], "Padanan resmi");
    let bgn = items.iter().find(|i| i["id"] == "FRM-BGN-PRANKOM-506").unwrap();
    assert_eq!(bgn["profile_match"]["status"], "Tercantum");
    let ktn = items.iter().find(|i| i["id"] == "FRM-KTN-PRANKOM-BKP").unwrap();
    assert_eq!(ktn["profile_match"]["status"], "Tidak tercantum");
}
