use std::path::PathBuf;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use loco_rs::{app::AppContext, config::Config, environment::Environment};
use ruang_siap_backend::{
    app::App,
    controllers,
    migration::Migrator,
    services::{
        assessment::import_questions_dir,
        auth::seed_private_users,
        catalog::import_data_dir,
    },
};
use sea_orm::{ConnectionTrait, Database};
use sea_orm_migration::MigratorTrait;
use tower::ServiceExt;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

async fn setup_test_router() -> Router {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    db.execute_unprepared("PRAGMA foreign_keys = ON;")
        .await
        .unwrap();
    Migrator::up(&db, None).await.unwrap();
    seed_private_users(&db).await.unwrap();
    import_data_dir(&db, &data_dir()).await.unwrap();

    // Import BOTH SKD (110) and SKB (30) packages idempotently
    let report = import_questions_dir(&db, &data_dir().join("questions"))
        .await
        .expect("import SKD + SKB packages");
    assert_eq!(report.packages_upserted, 2);
    assert_eq!(report.questions_upserted, 140);

    let config: Config = Environment::Test.load().unwrap();
    let ctx = AppContext::builder(Environment::Test, db, config).build();

    loco_rs::controller::AppRoutes::with_default_routes()
        .add_route(controllers::auth::routes())
        .add_route(controllers::catalog::routes())
        .add_route(controllers::assessment::routes())
        .add_route(controllers::planning::routes())
        .to_router::<App>(ctx, Router::new())
        .unwrap()
}

async fn body_json(res: axum::response::Response) -> serde_json::Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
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
    assert_eq!(res.status(), StatusCode::OK);
    res.headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string()
}

#[tokio::test]
async fn test_skb_package_and_mutual_partner_consent_revocation() {
    let router = setup_test_router().await;
    let adit = login_cookie(&router, "adit@ruangsiap.local", "ruangsiap-adit-2026").await;
    let pasangan =
        login_cookie(&router, "pasangan@ruangsiap.local", "ruangsiap-pasangan-2026").await;

    // 1. Verify SKB Pranata Komputer package appears with "Latihan pendukung"
    let pkgs = body_json(
        router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/skd/packages")
                    .header(header::COOKIE, &adit)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap(),
    )
    .await;
    let skb = pkgs
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["exam_kind"] == "skb_cat")
        .expect("skb_cat package must exist");
    assert_eq!(skb["content_label"], "Latihan pendukung");
    assert_eq!(skb["question_count"], 30);

    // 2. Start SKB topic drill ("Basis Data & SQL" -> 6 questions), answer 1, finish
    let start_res = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/skd/attempts")
                .header(header::COOKIE, &adit)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "package_id": "SKB-PK-2026-P1",
                        "mode": "skb",
                        "section": "SKB",
                        "topic": "Basis Data & SQL"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(start_res.status(), StatusCode::CREATED);
    let st = body_json(start_res).await;
    let aid = st["id"].as_str().unwrap();
    assert_eq!(st["items"].as_array().unwrap().len(), 6);

    let fin = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/skd/attempts/{aid}/finish"))
                .header(header::COOKIE, &adit)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fin.status(), StatusCode::OK);
    let res_body = body_json(fin).await;
    assert_eq!(res_body["max_total"], 30);
    assert_eq!(res_body["thresholds_applicable"], false);

    // 3. Mutual opt-in partner consent test (E-07 acceptance criteria):
    // 3a. Neither opted in -> partner_summary MUST be null
    let ov0 = body_json(
        router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/planning/overview")
                    .header(header::COOKIE, &adit)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(ov0["partner_mutual_enabled"], false);
    assert!(ov0["partner_summary"].is_null());

    // 3b. Only Adit opts in -> STILL hidden for both!
    let consent_req = |cookie: &str, share: bool| {
        Request::builder()
            .method(Method::PUT)
            .uri("/api/planning/partner-consent")
            .header(header::COOKIE, cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({ "share_progress": share }).to_string(),
            ))
            .unwrap()
    };
    let ov1 = body_json(router.clone().oneshot(consent_req(&adit, true)).await.unwrap()).await;
    assert_eq!(ov1["my_share_consent"], true);
    assert_eq!(ov1["partner_mutual_enabled"], false);
    assert!(ov1["partner_summary"].is_null());

    // 3c. Pasangan also opts in -> NOW mutually visible for both!
    let ov2 = body_json(
        router
            .clone()
            .oneshot(consent_req(&pasangan, true))
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(ov2["partner_mutual_enabled"], true);
    assert_eq!(ov2["partner_summary"]["nickname"], "Adit");
    assert_eq!(ov2["partner_summary"]["sessions_completed_7d"], 1);

    // 3d. Pasangan revokes -> immediately hidden for Adit!
    let _ = router
        .clone()
        .oneshot(consent_req(&pasangan, false))
        .await
        .unwrap();
    let ov3 = body_json(
        router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/planning/overview")
                    .header(header::COOKIE, &adit)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(ov3["partner_mutual_enabled"], false);
    assert!(ov3["partner_summary"].is_null());
}

#[tokio::test]
async fn test_private_two_slot_invite_only_registration() {
    let router = setup_test_router().await;

    // 1. Both slots initially open (placeholder @ruangsiap.local emails)
    let st0 = body_json(
        router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/auth/registration-status")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(st0["registration_open"], true);
    assert_eq!(st0["open_slots"], serde_json::json!(["adit", "debby"]));

    // 2. Wrong invite code -> 403 FORBIDDEN
    let bad_code = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "slot": "adit",
                        "invite_code": "SALAH-KODE",
                        "email": "adit.personal@example.com",
                        "password": "PasswordKuat2026!"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_code.status(), StatusCode::FORBIDDEN);

    // 3. Adit claims slot with valid invite code -> 200 OK + session cookie
    let reg_adit = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "slot": "adit",
                        "invite_code": "ARAS-ADIT-DEBBY-2026",
                        "email": "adit.personal@example.com",
                        "password": "PasswordAdit2026!"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reg_adit.status(), StatusCode::OK);
    assert!(reg_adit.headers().get(header::SET_COOKIE).is_some());

    // 4. Re-claiming Adit slot -> 403 FORBIDDEN
    let dup_adit = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "slot": "adit",
                        "invite_code": "ARAS-ADIT-DEBBY-2026",
                        "email": "intruder@example.com",
                        "password": "IntruderPassword123!"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(dup_adit.status(), StatusCode::FORBIDDEN);

    // 5. Debby claims slot -> 200 OK
    let reg_debby = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "slot": "debby",
                        "invite_code": "ARAS-ADIT-DEBBY-2026",
                        "email": "debby.personal@example.com",
                        "password": "PasswordDebby2026!"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reg_debby.status(), StatusCode::OK);

    // 6. Registration is now permanently locked (0 open slots)
    let st1 = body_json(
        router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/auth/registration-status")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(st1["registration_open"], false);
    assert_eq!(st1["open_slots"], serde_json::json!([]));

    // 7. Old placeholder login fails (401), new personal login succeeds (200)
    let old_login = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "email": "adit@ruangsiap.local",
                        "password": "ruangsiap-adit-2026"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(old_login.status(), StatusCode::UNAUTHORIZED);

    let _ = login_cookie(&router, "adit.personal@example.com", "PasswordAdit2026!").await;
    let _ = login_cookie(&router, "debby.personal@example.com", "PasswordDebby2026!").await;
}
