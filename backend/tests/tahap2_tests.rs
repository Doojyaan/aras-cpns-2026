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
        scoring::{ScoringItemInput, ScoringOptionInput, SkdRulesetConfig, score_skd_attempt},
    },
};
use sea_orm::{ConnectionTrait, Database};
use sea_orm_migration::MigratorTrait;
use tower::ServiceExt;

const KEPMEN_674_JSON: &str = r#"{
  "sections": {
    "TWK": {"count": 30, "correct": 5, "wrong": 0, "empty": 0, "max": 150},
    "TIU": {"count": 35, "correct": 5, "wrong": 0, "empty": 0, "max": 175},
    "TKP": {"count": 45, "min": 1, "max_option": 5, "empty": 0, "max": 225}
  },
  "max_total": 550,
  "thresholds": {
    "umum": {"TWK": 65, "TIU": 80, "TKP": 166},
    "cumlaude": {"total": 311, "TIU": 85},
    "diaspora": {"total": 311, "TIU": 85},
    "disabilitas": {"total": 286, "TIU": 60},
    "papua": {"total": 286, "TIU": 60}
  }
}"#;

fn make_mock_skd_items(twk_correct: usize, tiu_correct: usize, tkp_score_target: i32) -> Vec<ScoringItemInput> {
    let mut items = Vec::with_capacity(110);
    let mut pos = 1;

    for i in 0..30 {
        items.push(ScoringItemInput {
            position: pos,
            question_id: format!("TWK-{:03}", i + 1),
            section: "TWK".into(),
            topic: "Pilar Negara".into(),
            stem: "Stem TWK".into(),
            figure_svg: None,
            explanation: "Exp".into(),
            options: vec![
                ScoringOptionInput { key: "A".into(), text: "A".into(), weight: 5 },
                ScoringOptionInput { key: "B".into(), text: "B".into(), weight: 0 },
                ScoringOptionInput { key: "C".into(), text: "C".into(), weight: 0 },
                ScoringOptionInput { key: "D".into(), text: "D".into(), weight: 0 },
                ScoringOptionInput { key: "E".into(), text: "E".into(), weight: 0 },
            ],
            selected_key: if i < twk_correct { Some("A".into()) } else { Some("B".into()) },
            flagged: false,
        });
        pos += 1;
    }

    for i in 0..35 {
        items.push(ScoringItemInput {
            position: pos,
            question_id: format!("TIU-{:03}", i + 1),
            section: "TIU".into(),
            topic: "Penalaran Matriks".into(),
            stem: "Stem TIU".into(),
            figure_svg: None,
            explanation: "Exp".into(),
            options: vec![
                ScoringOptionInput { key: "A".into(), text: "A".into(), weight: 5 },
                ScoringOptionInput { key: "B".into(), text: "B".into(), weight: 0 },
                ScoringOptionInput { key: "C".into(), text: "C".into(), weight: 0 },
                ScoringOptionInput { key: "D".into(), text: "D".into(), weight: 0 },
                ScoringOptionInput { key: "E".into(), text: "E".into(), weight: 0 },
            ],
            selected_key: if i < tiu_correct { Some("A".into()) } else { Some("B".into()) },
            flagged: false,
        });
        pos += 1;
    }

    // Distribute tkp_score_target across 45 TKP items using weights 1..5 or empty (0)
    let mut rem = tkp_score_target;
    for i in 0..45 {
        let pick = if rem >= 5 {
            rem -= 5;
            Some("E".to_string())
        } else if rem > 0 {
            let k = match rem {
                4 => "D",
                3 => "C",
                2 => "B",
                _ => "A",
            };
            rem = 0;
            Some(k.to_string())
        } else {
            None
        };

        items.push(ScoringItemInput {
            position: pos,
            question_id: format!("TKP-{:03}", i + 1),
            section: "TKP".into(),
            topic: "Adaptasi terhadap Perkembangan TIK".into(),
            stem: "Stem TKP".into(),
            figure_svg: None,
            explanation: "Exp".into(),
            options: vec![
                ScoringOptionInput { key: "A".into(), text: "A".into(), weight: 1 },
                ScoringOptionInput { key: "B".into(), text: "B".into(), weight: 2 },
                ScoringOptionInput { key: "C".into(), text: "C".into(), weight: 3 },
                ScoringOptionInput { key: "D".into(), text: "D".into(), weight: 4 },
                ScoringOptionInput { key: "E".into(), text: "E".into(), weight: 5 },
            ],
            selected_key: pick,
            flagged: false,
        });
        pos += 1;
    }

    items
}

#[test]
fn test_scoring_empty_max_exact_nab_and_single_section_fail() {
    let ruleset: SkdRulesetConfig = serde_json::from_str(KEPMEN_674_JSON).unwrap();

    // 1. All empty -> 0 / 550, fail
    let mut empty_items = make_mock_skd_items(0, 0, 0);
    for it in &mut empty_items {
        it.selected_key = None;
    }
    let out_empty = score_skd_attempt(&ruleset, "umum", true, &empty_items);
    assert_eq!(out_empty.total_score, 0);
    assert_eq!(out_empty.max_total, 550);
    assert_eq!(out_empty.passed_all, Some(false));

    // 2. Max score -> 550 / 550, pass
    let max_items = make_mock_skd_items(30, 35, 225);
    let out_max = score_skd_attempt(&ruleset, "umum", true, &max_items);
    assert_eq!(out_max.total_score, 550);
    assert_eq!(out_max.passed_all, Some(true));

    // 3. Exact NAB Umum (TWK 65 = 13*5, TIU 80 = 16*5, TKP 166) -> pass
    let exact_items = make_mock_skd_items(13, 16, 166);
    let out_exact = score_skd_attempt(&ruleset, "umum", true, &exact_items);
    assert_eq!(out_exact.total_score, 311);
    assert_eq!(out_exact.passed_all, Some(true));
    assert!(out_exact.sections.iter().all(|s| s.passed == Some(true)));

    // 4. Fail 1 section (TWK 60 = 12*5, TIU 175, TKP 225 -> total 460) -> MUST fail!
    let fail_one = make_mock_skd_items(12, 35, 225);
    let out_fail = score_skd_attempt(&ruleset, "umum", true, &fail_one);
    assert_eq!(out_fail.total_score, 460);
    assert_eq!(out_fail.passed_all, Some(false));
    assert_eq!(out_fail.sections[0].passed, Some(false));
    assert_eq!(out_fail.sections[1].passed, Some(true));
    assert_eq!(out_fail.sections[2].passed, Some(true));
}

#[test]
fn test_scoring_special_categories_and_legacy_ruleset() {
    let ruleset: SkdRulesetConfig = serde_json::from_str(KEPMEN_674_JSON).unwrap();

    // Cumlaude: total >= 311 AND TIU >= 85 (17*5) -> TWK 50, TIU 85, TKP 176 => total 311 PASS
    let cum_ok = make_mock_skd_items(10, 17, 176);
    let out_cum = score_skd_attempt(&ruleset, "Cum Laude", true, &cum_ok);
    assert_eq!(out_cum.need_category, "cumlaude");
    assert_eq!(out_cum.total_score, 311);
    assert_eq!(out_cum.passed_all, Some(true));

    // Cumlaude fail TIU (80 < 85) even with high total 400 -> FAIL
    let cum_fail = make_mock_skd_items(20, 16, 220);
    let out_cum_fail = score_skd_attempt(&ruleset, "cumlaude", true, &cum_fail);
    assert_eq!(out_cum_fail.passed_all, Some(false));

    // Disabilitas: total >= 286 AND TIU >= 60 (12*5) -> PASS
    let dis_ok = make_mock_skd_items(10, 12, 176);
    let out_dis = score_skd_attempt(&ruleset, "disabilitas", true, &dis_ok);
    assert_eq!(out_dis.total_score, 286);
    assert_eq!(out_dis.passed_all, Some(true));

    // Diagnosis/Latihan mode: thresholds_applicable = false -> passed_all = None
    let out_diag = score_skd_attempt(&ruleset, "umum", false, &dis_ok);
    assert_eq!(out_diag.passed_all, None);
    assert!(out_diag.sections.iter().all(|s| s.threshold.is_none() && s.passed.is_none()));

    // Legacy ruleset with custom wrong penalty (-1) and stricter TWK threshold (75)
    let legacy_json = r#"{
      "sections": {
        "TWK": {"count": 30, "correct": 5, "wrong": -1, "empty": 0, "max": 150},
        "TIU": {"count": 35, "correct": 5, "wrong": 0, "empty": 0, "max": 175},
        "TKP": {"count": 45, "min": 1, "max_option": 5, "empty": 0, "max": 225}
      },
      "max_total": 550,
      "thresholds": {
        "umum": {"TWK": 75, "TIU": 80, "TKP": 166}
      }
    }"#;
    let legacy: SkdRulesetConfig = serde_json::from_str(legacy_json).unwrap();
    let legacy_items = make_mock_skd_items(15, 16, 166); // TWK: 15*5 + 15*(-1) = 60 < 75
    let out_legacy = score_skd_attempt(&legacy, "umum", true, &legacy_items);
    assert_eq!(out_legacy.sections[0].score, 60);
    assert_eq!(out_legacy.passed_all, Some(false));
}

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
        .expect("import catalog data");

    // Import 110-question SKD package twice to verify idempotency
    let q_dir = data_dir().join("questions");
    let r1 = import_questions_dir(&db, &q_dir)
        .await
        .expect("first question import must pass validation");
    let r2 = import_questions_dir(&db, &q_dir)
        .await
        .expect("second idempotent question import must pass");
    assert!(r1.questions_upserted >= 110);
    assert_eq!(r2.questions_upserted, r1.questions_upserted);

    let config: Config = Environment::Test.load().expect("load config/test.yaml");
    let ctx = AppContext::builder(Environment::Test, db, config).build();

    let router = loco_rs::controller::AppRoutes::with_default_routes()
        .add_route(controllers::auth::routes())
        .add_route(controllers::catalog::routes())
        .add_route(controllers::assessment::routes())
        .to_router::<App>(ctx.clone(), Router::new())
        .expect("build router");

    (router, ctx)
}

async fn body_json(res: axum::response::Response) -> serde_json::Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or_else(|e| {
        panic!("invalid json ({e}): {}", String::from_utf8_lossy(&bytes))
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
    assert_eq!(res.status(), StatusCode::OK);
    let set_cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    set_cookie.split(';').next().unwrap().to_string()
}

#[tokio::test]
async fn test_skd_exam_lifecycle_zero_leak_concurrency_and_isolation() {
    let (router, _ctx) = setup_test_router().await;
    let adit_cookie = login_cookie(&router, "adit@ruangsiap.local", "ruangsiap-adit-2026").await;
    let pas_cookie =
        login_cookie(&router, "pasangan@ruangsiap.local", "ruangsiap-pasangan-2026").await;

    // 1. Packages endpoint returns 110 questions (30 TWK / 35 TIU / 45 TKP, 15 diagnostic)
    let res = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/skd/packages")
                .header(header::COOKIE, &adit_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let pkgs = body_json(res).await;
    let skd_pkg = pkgs
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["package_id"] == "SKD-2026-P1")
        .expect("SKD-2026-P1 package must exist");
    assert_eq!(skd_pkg["question_count"], 110);
    assert_eq!(skd_pkg["diagnostic_count"], 15);
    assert_eq!(skd_pkg["section_counts"]["TWK"], 30);
    assert_eq!(skd_pkg["section_counts"]["TIU"], 35);
    assert_eq!(skd_pkg["section_counts"]["TKP"], 45);

    // 2. Start diagnosis attempt -> 201 Created + ZERO-LEAK check
    let res = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/skd/attempts")
                .header(header::COOKIE, &adit_cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({ "package_id": "SKD-2026-P1", "mode": "diagnosis" })
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let raw_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let raw_str = String::from_utf8_lossy(&raw_bytes);
    assert!(!raw_str.contains("\"weight\""), "ZERO-LEAK VIOLATION: weight leaked in active attempt");
    assert!(!raw_str.contains("\"correct_key\""), "ZERO-LEAK VIOLATION: correct_key leaked");
    assert!(!raw_str.contains("\"explanation\""), "ZERO-LEAK VIOLATION: explanation leaked");

    let state: serde_json::Value = serde_json::from_slice(&raw_bytes).unwrap();
    let attempt_id = state["id"].as_str().unwrap().to_string();
    assert_eq!(state["items"].as_array().unwrap().len(), 15);
    let first_qid = state["items"][0]["question_id"].as_str().unwrap().to_string();

    // 3. Result endpoint while active -> 409 ATTEMPT_ACTIVE
    let res = router
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/skd/attempts/{attempt_id}/result"))
                .header(header::COOKIE, &adit_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);
    assert_eq!(body_json(res).await["error"]["code"], "ATTEMPT_ACTIVE");

    // 4. Cross-user isolation: Pasangan cannot access Adit's attempt -> 404
    let res = router
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/skd/attempts/{attempt_id}"))
                .header(header::COOKIE, &pas_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);

    // 5. Save answer with client_seq=1, idempotent replay, stale conflict, then seq=2
    let save_url = format!("/api/skd/attempts/{attempt_id}/answers/1");
    let put = |key: &str, flagged: bool, seq: i32| {
        let router = router.clone();
        let cookie = adit_cookie.clone();
        let url = save_url.clone();
        let key = key.to_string();
        async move {
            router
                .oneshot(
                    Request::builder()
                        .method(Method::PUT)
                        .uri(url)
                        .header(header::COOKIE, cookie)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(
                            serde_json::json!({
                                "selected_key": key,
                                "flagged": flagged,
                                "client_seq": seq
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap()
        }
    };

    assert_eq!(put("A", false, 1).await.status(), StatusCode::OK);
    // Exact replay -> idempotent 200
    assert_eq!(put("A", false, 1).await.status(), StatusCode::OK);
    // Stale conflicting write -> 409 STALE_ANSWER
    let stale = put("B", false, 1).await;
    assert_eq!(stale.status(), StatusCode::CONFLICT);
    assert_eq!(body_json(stale).await["error"]["code"], "STALE_ANSWER");
    // Newer write -> 200
    let newer = put("C", true, 2).await;
    assert_eq!(newer.status(), StatusCode::OK);
    assert_eq!(body_json(newer).await["answer_version"], 2);

    // 6. Finish attempt -> 200 + explanations unlocked; second finish is idempotent
    let finish_req = || {
        Request::builder()
            .method(Method::POST)
            .uri(format!("/api/skd/attempts/{attempt_id}/finish"))
            .header(header::COOKIE, &adit_cookie)
            .body(Body::empty())
            .unwrap()
    };
    let fin1 = router.clone().oneshot(finish_req()).await.unwrap();
    assert_eq!(fin1.status(), StatusCode::OK);
    let r1 = body_json(fin1).await;
    assert_eq!(r1["review"].as_array().unwrap().len(), 15);
    assert!(r1["review"][0]["explanation"].as_str().unwrap().len() > 10);

    let fin2 = router.clone().oneshot(finish_req()).await.unwrap();
    assert_eq!(fin2.status(), StatusCode::OK);
    assert_eq!(body_json(fin2).await["total_score"], r1["total_score"]);

    // 7. Answer after finish -> 409 ATTEMPT_CLOSED
    let closed = put("D", false, 3).await;
    assert_eq!(closed.status(), StatusCode::CONFLICT);
    assert_eq!(body_json(closed).await["error"]["code"], "ATTEMPT_CLOSED");

    // 8. Bookmark isolation
    let bm_res = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri(format!("/api/skd/bookmarks/{first_qid}"))
                .header(header::COOKIE, &adit_cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(serde_json::json!({ "note": "Ulang lagi" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bm_res.status(), StatusCode::OK);

    let pas_bms = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/skd/bookmarks")
                .header(header::COOKIE, &pas_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(body_json(pas_bms).await.as_array().unwrap().len(), 0);
}
