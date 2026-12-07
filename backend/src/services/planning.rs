use chrono::{Duration, Utc};
use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, Statement, Value};
use serde::{Deserialize, Serialize};

use crate::error::ApiError;

#[derive(Debug, Clone, Serialize)]
pub struct StudyPlanDto {
    pub weekly_target_sessions: i32,
    pub weekly_target_questions: i32,
    pub focus_topics: Vec<String>,
    pub notes: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WeeklyProgressDto {
    pub sessions_completed_7d: i32,
    pub questions_answered_7d: i32,
    pub latest_skd_score: Option<i32>,
    pub latest_skb_score: Option<i32>,
    pub shortlist_count: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PartnerSummaryDto {
    pub nickname: String,
    pub exact_major_name: String,
    pub sessions_completed_7d: i32,
    pub questions_answered_7d: i32,
    pub weekly_target_sessions: i32,
    pub weekly_target_questions: i32,
    pub latest_skd_score: Option<i32>,
    pub shortlist_count: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanningOverviewDto {
    pub study_plan: StudyPlanDto,
    pub weekly_progress: WeeklyProgressDto,
    pub my_share_consent: bool,
    pub partner_mutual_enabled: bool,
    pub partner_summary: Option<PartnerSummaryDto>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateStudyPlanInput {
    pub weekly_target_sessions: i32,
    pub weekly_target_questions: i32,
    #[serde(default)]
    pub focus_topics: Vec<String>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdatePartnerConsentInput {
    pub share_progress: bool,
}

async fn load_or_default_plan(
    db: &DatabaseConnection,
    user_id: &str,
) -> Result<StudyPlanDto, ApiError> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT weekly_target_sessions, weekly_target_questions, focus_topics_json, notes, updated_at
             FROM study_plans WHERE user_id = ?",
            vec![Value::from(user_id.to_string())],
        ))
        .await?;

    if let Some(r) = row {
        let topics_raw: String = r.try_get("", "focus_topics_json").unwrap_or_else(|_| "[]".into());
        let focus_topics: Vec<String> = serde_json::from_str(&topics_raw).unwrap_or_default();
        return Ok(StudyPlanDto {
            weekly_target_sessions: r.try_get("", "weekly_target_sessions").unwrap_or(4),
            weekly_target_questions: r.try_get("", "weekly_target_questions").unwrap_or(150),
            focus_topics,
            notes: r.try_get("", "notes").unwrap_or_default(),
            updated_at: r.try_get("", "updated_at").unwrap_or_default(),
        });
    }

    Ok(StudyPlanDto {
        weekly_target_sessions: 4,
        weekly_target_questions: 150,
        focus_topics: vec![
            "Penalaran Induktif".to_string(),
            "Penalaran Matriks".to_string(),
            "Adaptasi terhadap Perkembangan TIK".to_string(),
        ],
        notes: "Fokus penguatan topik baru KepmenPANRB 674/2026 menuju SKD 2–21 Feb 2027."
            .to_string(),
        updated_at: Utc::now().to_rfc3339(),
    })
}

async fn compute_weekly_progress(
    db: &DatabaseConnection,
    user_id: &str,
) -> Result<WeeklyProgressDto, ApiError> {
    let cutoff = (Utc::now() - Duration::days(7)).to_rfc3339();

    let sess_row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT COUNT(*) AS cnt FROM attempts
             WHERE user_id = ? AND status = 'finished' AND finished_at >= ?",
            vec![Value::from(user_id.to_string()), Value::from(cutoff.clone())],
        ))
        .await?;
    let sessions_completed_7d = sess_row
        .and_then(|r| r.try_get::<i64>("", "cnt").ok())
        .unwrap_or(0) as i32;

    let ans_row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT COUNT(*) AS cnt
             FROM attempt_answers aa
             JOIN attempts a ON a.id = aa.attempt_id
             WHERE a.user_id = ? AND aa.selected_key IS NOT NULL AND aa.saved_at >= ?",
            vec![Value::from(user_id.to_string()), Value::from(cutoff)],
        ))
        .await?;
    let questions_answered_7d = ans_row
        .and_then(|r| r.try_get::<i64>("", "cnt").ok())
        .unwrap_or(0) as i32;

    let latest_skd = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT a.total_score
             FROM attempts a
             JOIN question_packages p ON p.package_id = a.package_id
             WHERE a.user_id = ? AND a.status = 'finished' AND p.exam_kind = 'skd_cat'
             ORDER BY a.finished_at DESC LIMIT 1",
            vec![Value::from(user_id.to_string())],
        ))
        .await?
        .and_then(|r| r.try_get::<i32>("", "total_score").ok());

    let latest_skb = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT a.total_score
             FROM attempts a
             JOIN question_packages p ON p.package_id = a.package_id
             WHERE a.user_id = ? AND a.status = 'finished' AND p.exam_kind = 'skb_cat'
             ORDER BY a.finished_at DESC LIMIT 1",
            vec![Value::from(user_id.to_string())],
        ))
        .await?
        .and_then(|r| r.try_get::<i32>("", "total_score").ok());

    let sl_row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT COUNT(*) AS cnt FROM shortlists WHERE user_id = ?",
            vec![Value::from(user_id.to_string())],
        ))
        .await?;
    let shortlist_count = sl_row
        .and_then(|r| r.try_get::<i64>("", "cnt").ok())
        .unwrap_or(0) as i32;

    Ok(WeeklyProgressDto {
        sessions_completed_7d,
        questions_answered_7d,
        latest_skd_score: latest_skd,
        latest_skb_score: latest_skb,
        shortlist_count,
    })
}

async fn get_user_consent(db: &DatabaseConnection, user_id: &str) -> Result<bool, ApiError> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT share_progress FROM partner_consents WHERE user_id = ?",
            vec![Value::from(user_id.to_string())],
        ))
        .await?;
    Ok(row
        .and_then(|r| r.try_get::<i32>("", "share_progress").ok())
        .unwrap_or(0)
        != 0)
}

pub async fn get_planning_overview(
    db: &DatabaseConnection,
    user_id: &str,
) -> Result<PlanningOverviewDto, ApiError> {
    let study_plan = load_or_default_plan(db, user_id).await?;
    let weekly_progress = compute_weekly_progress(db, user_id).await?;
    let my_share_consent = get_user_consent(db, user_id).await?;

    // Strict mutual opt-in: partner summary ONLY shown when BOTH users have share_progress = 1
    let mut partner_mutual_enabled = false;
    let mut partner_summary = None;

    if my_share_consent {
        let other = db
            .query_one_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "SELECT id, nickname, exact_major_name FROM users WHERE id != ? ORDER BY created_at ASC LIMIT 1",
                vec![Value::from(user_id.to_string())],
            ))
            .await?;

        if let Some(p_row) = other {
            let partner_id: String = p_row.try_get("", "id")?;
            let partner_consented = get_user_consent(db, &partner_id).await?;
            if partner_consented {
                partner_mutual_enabled = true;
                let p_plan = load_or_default_plan(db, &partner_id).await?;
                let p_prog = compute_weekly_progress(db, &partner_id).await?;
                partner_summary = Some(PartnerSummaryDto {
                    nickname: p_row.try_get("", "nickname")?,
                    exact_major_name: p_row.try_get("", "exact_major_name").unwrap_or_default(),
                    sessions_completed_7d: p_prog.sessions_completed_7d,
                    questions_answered_7d: p_prog.questions_answered_7d,
                    weekly_target_sessions: p_plan.weekly_target_sessions,
                    weekly_target_questions: p_plan.weekly_target_questions,
                    latest_skd_score: p_prog.latest_skd_score,
                    shortlist_count: p_prog.shortlist_count,
                });
            }
        }
    }

    Ok(PlanningOverviewDto {
        study_plan,
        weekly_progress,
        my_share_consent,
        partner_mutual_enabled,
        partner_summary,
    })
}

pub async fn update_study_plan(
    db: &DatabaseConnection,
    user_id: &str,
    input: UpdateStudyPlanInput,
) -> Result<PlanningOverviewDto, ApiError> {
    if !(1..=30).contains(&input.weekly_target_sessions) {
        return Err(ApiError::bad_request(
            "Target sesi mingguan harus antara 1 sampai 30.",
        ));
    }
    if !(10..=2000).contains(&input.weekly_target_questions) {
        return Err(ApiError::bad_request(
            "Target soal mingguan harus antara 10 sampai 2000.",
        ));
    }

    let cleaned_topics: Vec<String> = input
        .focus_topics
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(8)
        .collect();
    let topics_json = serde_json::to_string(&cleaned_topics).unwrap_or_else(|_| "[]".into());
    let now = Utc::now().to_rfc3339();

    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "INSERT INTO study_plans (user_id, weekly_target_sessions, weekly_target_questions, focus_topics_json, notes, updated_at)
         VALUES (?, ?, ?, ?, ?, ?)
         ON CONFLICT(user_id) DO UPDATE SET
            weekly_target_sessions = excluded.weekly_target_sessions,
            weekly_target_questions = excluded.weekly_target_questions,
            focus_topics_json = excluded.focus_topics_json,
            notes = excluded.notes,
            updated_at = excluded.updated_at",
        vec![
            Value::from(user_id.to_string()),
            Value::from(input.weekly_target_sessions),
            Value::from(input.weekly_target_questions),
            Value::from(topics_json),
            Value::from(input.notes.trim().to_string()),
            Value::from(now),
        ],
    ))
    .await?;

    get_planning_overview(db, user_id).await
}

pub async fn update_partner_consent(
    db: &DatabaseConnection,
    user_id: &str,
    share_progress: bool,
) -> Result<PlanningOverviewDto, ApiError> {
    let now = Utc::now().to_rfc3339();
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "INSERT INTO partner_consents (user_id, share_progress, updated_at)
         VALUES (?, ?, ?)
         ON CONFLICT(user_id) DO UPDATE SET
            share_progress = excluded.share_progress,
            updated_at = excluded.updated_at",
        vec![
            Value::from(user_id.to_string()),
            Value::from(if share_progress { 1 } else { 0 }),
            Value::from(now),
        ],
    ))
    .await?;

    get_planning_overview(db, user_id).await
}
