use std::collections::HashMap;

use axum::{
    Json,
    extract::{Path, Query, State},
    routing::{delete, get, patch, post},
};
use chrono::{NaiveDate, Utc};
use loco_rs::{app::AppContext, controller::Routes};
use sea_orm::{ConnectionTrait, DatabaseBackend, Statement, Value};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    error::ApiError,
    services::{
        auth::AuthUser,
        catalog::{
            MajorMatchEvaluation, QualificationEntry, current_date_wib, evaluate_major_match,
            format_close_label_wib, format_indonesian_date, normalize_major,
        },
    },
};

#[derive(Debug, Deserialize)]
pub struct FormationQuery {
    pub q: Option<String>,
    pub major: Option<String>,
    pub level: Option<String>,
    pub agency: Option<String>,
    pub need_category: Option<String>,
    pub match_status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct FormationDto {
    pub id: String,
    pub fiscal_year: i32,
    pub agency_code: String,
    pub agency_name: String,
    pub job_title: String,
    pub formation_code: String,
    pub education_level: String,
    pub raw_qualifications: Vec<String>,
    pub match_s1_informatika: String,
    pub match_s1_teknik_informatika: String,
    pub profile_match: MajorMatchEvaluation,
    pub need_category: String,
    pub quota_total: i32,
    pub quota_umum: Option<i32>,
    pub quota_cumlaude: Option<i32>,
    pub quota_disabilitas: Option<i32>,
    pub quota_papua: Option<i32>,
    pub placement_unit: String,
    pub placement_location: String,
    pub registration_open_date: String,
    pub registration_close_date: String,
    pub registration_close_time_wib: Option<String>,
    pub registration_close_label: String,
    pub days_remaining: i64,
    pub min_gpa: Option<f64>,
    pub accreditation_req: String,
    pub english_req: String,
    pub skb_format: String,
    pub special_requirements: String,
    pub source_id: String,
    pub source_url: String,
    pub source_ref: String,
    pub verification_status: String,
    pub checked_at: String,
    pub is_shortlisted: bool,
    pub personal_notes: String,
}

#[derive(Debug, Serialize)]
pub struct FormationsResponse {
    pub checked_at_wib: String,
    pub today_wib: String,
    pub evaluated_for_major: String,
    pub evaluated_for_level: String,
    pub total: usize,
    pub agencies: Vec<AgencyOption>,
    pub items: Vec<FormationDto>,
}

#[derive(Debug, Serialize)]
pub struct AgencyOption {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct SourceDto {
    pub source_id: String,
    pub url: String,
    pub portal_url: Option<String>,
    pub issuer: String,
    pub doc_number: String,
    pub title: String,
    pub published_date: Option<String>,
    pub checked_at: String,
    pub scope: String,
    pub reference_pages: String,
    pub status: String,
    pub version: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduleEventDto {
    pub event_id: String,
    pub fiscal_year: i32,
    pub calendar_year_label: String,
    pub agency_code: Option<String>,
    pub stage_name: String,
    pub start_date: String,
    pub end_date: String,
    pub date_range_label: String,
    pub close_time_wib: Option<String>,
    pub close_label: String,
    pub time_precision: String,
    pub days_until_end: i64,
    pub days_until_start: i64,
    pub phase_state: String,
    pub source_id: String,
    pub source_url: String,
    pub status: String,
    pub notes: String,
    pub checked_at: String,
}

#[derive(Debug, Serialize)]
pub struct ChecklistItemDto {
    pub item_key: String,
    pub label: String,
    pub category: String,
    pub is_checked: bool,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct UpsertShortlistPayload {
    pub formation_id: String,
    pub personal_notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateShortlistNotePayload {
    pub personal_notes: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateChecklistPayload {
    pub is_checked: bool,
}

#[derive(Debug, Serialize)]
pub struct DashboardResponse {
    pub today_wib: String,
    pub nearest_registration_deadline: Option<ScheduleEventDto>,
    pub nearest_skd_event: Option<ScheduleEventDto>,
    pub shortlist_count: usize,
    pub shortlisted_formations: Vec<FormationDto>,
    pub checklist_completed: usize,
    pub checklist_total: usize,
    pub verified_formations_count: usize,
    pub verified_sources_count: usize,
    pub skd_ruleset_summary: serde_json::Value,
    pub skb_syllabus_status: String,
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "app": "Ruang Siap CPNS 2026",
        "timezone": "Asia/Jakarta"
    }))
}

async fn load_qualifications_map(
    ctx: &AppContext,
) -> Result<HashMap<String, Vec<QualificationEntry>>, ApiError> {
    let rows = ctx
        .db
        .query_all_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT formation_id, raw_label, normalized_label, education_level, match_type, scope_agency_code, evidence_source_id FROM qualifications".to_string(),
        ))
        .await?;

    let mut map: HashMap<String, Vec<QualificationEntry>> = HashMap::new();
    for r in rows {
        let fid: String = r.try_get("", "formation_id")?;
        map.entry(fid).or_default().push(QualificationEntry {
            raw_label: r.try_get("", "raw_label")?,
            normalized_label: r.try_get("", "normalized_label")?,
            education_level: r.try_get("", "education_level")?,
            match_type: r.try_get("", "match_type")?,
            scope_agency_code: r.try_get("", "scope_agency_code")?,
            evidence_source_id: r.try_get("", "evidence_source_id")?,
        });
    }
    Ok(map)
}

async fn load_user_shortlist_map(
    ctx: &AppContext,
    user_id: &str,
) -> Result<HashMap<String, String>, ApiError> {
    let rows = ctx
        .db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT formation_id, personal_notes FROM shortlists WHERE user_id = ?",
            vec![Value::from(user_id.to_string())],
        ))
        .await?;

    let mut map = HashMap::new();
    for r in rows {
        let fid: String = r.try_get("", "formation_id")?;
        let note: String = r.try_get("", "personal_notes")?;
        map.insert(fid, note);
    }
    Ok(map)
}

async fn load_all_formations(
    ctx: &AppContext,
    user_id: &str,
    eval_major: &str,
    eval_level: &str,
) -> Result<Vec<FormationDto>, ApiError> {
    let qual_map = load_qualifications_map(ctx).await?;
    let shortlist_map = load_user_shortlist_map(ctx, user_id).await?;
    let today = current_date_wib();

    let rows = ctx
        .db
        .query_all_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT f.*, a.name AS agency_name
             FROM formations f
             JOIN agencies a ON a.code = f.agency_code
             WHERE f.lifecycle_status = 'published'
             ORDER BY f.quota_total DESC, a.name ASC"
                .to_string(),
        ))
        .await?;

    let mut items = Vec::with_capacity(rows.len());
    for r in rows {
        let id: String = r.try_get("", "id")?;
        let agency_code: String = r.try_get("", "agency_code")?;
        let education_level: String = r.try_get("", "education_level")?;
        let raw_q_str: String = r.try_get("", "raw_qualifications")?;
        let close_date: String = r.try_get("", "registration_close_date")?;
        let close_time: Option<String> = r.try_get("", "registration_close_time_wib")?;

        let quals = qual_map.get(&id).map(Vec::as_slice).unwrap_or(&[]);
        let profile_match = evaluate_major_match(
            eval_major,
            eval_level,
            &agency_code,
            &education_level,
            quals,
        );

        let days_remaining = NaiveDate::parse_from_str(&close_date, "%Y-%m-%d")
            .map(|d| (d - today).num_days())
            .unwrap_or(0);

        let is_shortlisted = shortlist_map.contains_key(&id);
        let personal_notes = shortlist_map.get(&id).cloned().unwrap_or_default();

        items.push(FormationDto {
            id,
            fiscal_year: r.try_get("", "fiscal_year")?,
            agency_code,
            agency_name: r.try_get("", "agency_name")?,
            job_title: r.try_get("", "job_title")?,
            formation_code: r.try_get("", "formation_code")?,
            education_level,
            raw_qualifications: raw_q_str
                .split(';')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            match_s1_informatika: r.try_get("", "match_s1_informatika")?,
            match_s1_teknik_informatika: r.try_get("", "match_s1_teknik_informatika")?,
            profile_match,
            need_category: r.try_get("", "need_category")?,
            quota_total: r.try_get("", "quota_total")?,
            quota_umum: r.try_get("", "quota_umum")?,
            quota_cumlaude: r.try_get("", "quota_cumlaude")?,
            quota_disabilitas: r.try_get("", "quota_disabilitas")?,
            quota_papua: r.try_get("", "quota_papua")?,
            placement_unit: r.try_get("", "placement_unit")?,
            placement_location: r.try_get("", "placement_location")?,
            registration_open_date: r.try_get("", "registration_open_date")?,
            registration_close_label: format_close_label_wib(&close_date, close_time.as_deref()),
            registration_close_date: close_date,
            registration_close_time_wib: close_time,
            days_remaining,
            min_gpa: r.try_get("", "min_gpa")?,
            accreditation_req: r.try_get("", "accreditation_req")?,
            english_req: r.try_get("", "english_req")?,
            skb_format: r.try_get("", "skb_format")?,
            special_requirements: r.try_get("", "special_requirements")?,
            source_id: r.try_get("", "source_id")?,
            source_url: r.try_get("", "source_url")?,
            source_ref: r.try_get("", "source_ref")?,
            verification_status: r.try_get("", "verification_status")?,
            checked_at: r.try_get("", "checked_at")?,
            is_shortlisted,
            personal_notes,
        });
    }

    // Sort matching formations first (Tercantum -> Padanan resmi -> Perlu konfirmasi -> Tidak tercantum), then quota desc
    items.sort_by(|a, b| {
        match_rank(&a.profile_match.status)
            .cmp(&match_rank(&b.profile_match.status))
            .then_with(|| b.quota_total.cmp(&a.quota_total))
            .then_with(|| a.agency_name.cmp(&b.agency_name))
    });

    Ok(items)
}

fn match_rank(status: &str) -> u8 {
    match status {
        "Tercantum" => 0,
        "Padanan resmi" => 1,
        "Perlu konfirmasi" => 2,
        _ => 3,
    }
}

async fn list_formations(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Query(query): Query<FormationQuery>,
) -> Result<Json<FormationsResponse>, ApiError> {
    let eval_major = query
        .major
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&user.exact_major_name);
    let eval_level = query
        .level
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&user.education_level);

    let all = load_all_formations(&ctx, &user.id, eval_major, eval_level).await?;

    let agency_rows = ctx
        .db
        .query_all_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT code, name FROM agencies ORDER BY name ASC".to_string(),
        ))
        .await?;
    let mut agencies = Vec::new();
    for r in agency_rows {
        agencies.push(AgencyOption {
            code: r.try_get("", "code")?,
            name: r.try_get("", "name")?,
        });
    }

    let q_norm = query.q.as_deref().map(normalize_major).unwrap_or_default();
    let agency_filter = query
        .agency
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "ALL");
    let level_filter = query
        .level
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "ALL");
    let need_filter = query
        .need_category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "ALL");
    let match_filter = query
        .match_status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "ALL");

    let filtered: Vec<FormationDto> = all
        .into_iter()
        .filter(|item| {
            if let Some(a) = agency_filter
                && !item.agency_code.eq_ignore_ascii_case(a)
            {
                return false;
            }
            if let Some(lvl) = level_filter
                && !item.education_level.to_uppercase().contains(&lvl.to_uppercase())
            {
                return false;
            }
            if let Some(need) = need_filter
                && !item
                    .need_category
                    .to_lowercase()
                    .contains(&need.to_lowercase())
            {
                return false;
            }
            if let Some(ms) = match_filter {
                if ms == "ELIGIBLE" {
                    if !matches!(
                        item.profile_match.status.as_str(),
                        "Tercantum" | "Padanan resmi"
                    ) {
                        return false;
                    }
                } else if !item.profile_match.status.eq_ignore_ascii_case(ms) {
                    return false;
                }
            }
            if !q_norm.is_empty() {
                let haystack = normalize_major(&format!(
                    "{} {} {} {} {} {}",
                    item.agency_name,
                    item.job_title,
                    item.placement_unit,
                    item.placement_location,
                    item.formation_code,
                    item.raw_qualifications.join(" ")
                ));
                if !haystack.contains(&q_norm) {
                    return false;
                }
            }
            true
        })
        .collect();

    Ok(Json(FormationsResponse {
        checked_at_wib: "2026-12-07T19:34:00+07:00".to_string(),
        today_wib: current_date_wib().format("%Y-%m-%d").to_string(),
        evaluated_for_major: eval_major.to_string(),
        evaluated_for_level: eval_level.to_string(),
        total: filtered.len(),
        agencies,
        items: filtered,
    }))
}

async fn get_formation(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Path(formation_id): Path<String>,
) -> Result<Json<FormationDto>, ApiError> {
    let all = load_all_formations(
        &ctx,
        &user.id,
        &user.exact_major_name,
        &user.education_level,
    )
    .await?;
    let item = all
        .into_iter()
        .find(|f| f.id == formation_id)
        .ok_or_else(|| ApiError::not_found("Formasi tidak ditemukan."))?;
    Ok(Json(item))
}

async fn list_sources(
    State(ctx): State<AppContext>,
    AuthUser(_user): AuthUser,
) -> Result<Json<Vec<SourceDto>>, ApiError> {
    let rows = ctx
        .db
        .query_all_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT source_id, url, portal_url, issuer, doc_number, title, published_date, checked_at, scope, reference_pages, status, version, notes FROM sources ORDER BY status DESC, source_id ASC".to_string(),
        ))
        .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        out.push(SourceDto {
            source_id: r.try_get("", "source_id")?,
            url: r.try_get("", "url")?,
            portal_url: r.try_get("", "portal_url")?,
            issuer: r.try_get("", "issuer")?,
            doc_number: r.try_get("", "doc_number")?,
            title: r.try_get("", "title")?,
            published_date: r.try_get("", "published_date")?,
            checked_at: r.try_get("", "checked_at")?,
            scope: r.try_get("", "scope")?,
            reference_pages: r.try_get("", "reference_pages")?,
            status: r.try_get("", "status")?,
            version: r.try_get("", "version")?,
            notes: r.try_get("", "notes")?,
        });
    }
    Ok(Json(out))
}

async fn load_schedule_events(ctx: &AppContext) -> Result<Vec<ScheduleEventDto>, ApiError> {
    let today = current_date_wib();
    let rows = ctx
        .db
        .query_all_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT e.*, s.url AS source_url
             FROM schedule_events e
             JOIN sources s ON s.source_id = e.source_id
             ORDER BY e.start_date ASC, e.end_date ASC"
                .to_string(),
        ))
        .await?;

    let mut events = Vec::with_capacity(rows.len());
    for r in rows {
        let start_date: String = r.try_get("", "start_date")?;
        let end_date: String = r.try_get("", "end_date")?;
        let close_time: Option<String> = r.try_get("", "close_time_wib")?;

        let start_d = NaiveDate::parse_from_str(&start_date, "%Y-%m-%d").unwrap_or(today);
        let end_d = NaiveDate::parse_from_str(&end_date, "%Y-%m-%d").unwrap_or(today);
        let days_until_start = (start_d - today).num_days();
        let days_until_end = (end_d - today).num_days();
        let phase_state = if days_until_end < 0 {
            "selesai".to_string()
        } else if days_until_start <= 0 {
            "berjalan".to_string()
        } else {
            "akan_datang".to_string()
        };

        events.push(ScheduleEventDto {
            event_id: r.try_get("", "event_id")?,
            fiscal_year: r.try_get("", "fiscal_year")?,
            calendar_year_label: r.try_get("", "calendar_year_label")?,
            agency_code: r.try_get("", "agency_code")?,
            stage_name: r.try_get("", "stage_name")?,
            date_range_label: format!(
                "{} – {}",
                format_indonesian_date(&start_date),
                format_indonesian_date(&end_date)
            ),
            close_label: format_close_label_wib(&end_date, close_time.as_deref()),
            start_date,
            end_date,
            close_time_wib: close_time,
            time_precision: r.try_get("", "time_precision")?,
            days_until_end,
            days_until_start,
            phase_state,
            source_id: r.try_get("", "source_id")?,
            source_url: r.try_get("", "source_url")?,
            status: r.try_get("", "status")?,
            notes: r.try_get("", "notes")?,
            checked_at: r.try_get("", "checked_at")?,
        });
    }
    Ok(events)
}

async fn list_schedules(
    State(ctx): State<AppContext>,
    AuthUser(_user): AuthUser,
) -> Result<Json<Vec<ScheduleEventDto>>, ApiError> {
    let events = load_schedule_events(&ctx).await?;
    Ok(Json(events))
}

async fn list_shortlists(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
) -> Result<Json<Vec<FormationDto>>, ApiError> {
    let all = load_all_formations(
        &ctx,
        &user.id,
        &user.exact_major_name,
        &user.education_level,
    )
    .await?;
    let shortlisted: Vec<FormationDto> = all.into_iter().filter(|f| f.is_shortlisted).collect();
    Ok(Json(shortlisted))
}

async fn add_shortlist(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Json(payload): Json<UpsertShortlistPayload>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let exists = ctx
        .db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT id FROM formations WHERE id = ? AND lifecycle_status = 'published'",
            vec![Value::from(payload.formation_id.clone())],
        ))
        .await?;
    if exists.is_none() {
        return Err(ApiError::not_found("Formasi tidak ditemukan."));
    }

    let now = Utc::now().to_rfc3339();
    let notes = payload.personal_notes.unwrap_or_default();
    ctx.db
        .execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO shortlists (id, user_id, formation_id, personal_notes, created_at)
             VALUES (?, ?, ?, ?, ?)
             ON CONFLICT(user_id, formation_id) DO UPDATE SET personal_notes = excluded.personal_notes",
            vec![
                Value::from(format!("shl-{}", Uuid::new_v4())),
                Value::from(user.id),
                Value::from(payload.formation_id.clone()),
                Value::from(notes),
                Value::from(now),
            ],
        ))
        .await?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "formation_id": payload.formation_id
    })))
}

async fn update_shortlist_note(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Path(formation_id): Path<String>,
    Json(payload): Json<UpdateShortlistNotePayload>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let res = ctx
        .db
        .execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "UPDATE shortlists SET personal_notes = ? WHERE user_id = ? AND formation_id = ?",
            vec![
                Value::from(payload.personal_notes),
                Value::from(user.id),
                Value::from(formation_id.clone()),
            ],
        ))
        .await?;

    if res.rows_affected() == 0 {
        return Err(ApiError::not_found(
            "Formasi tidak ditemukan di daftar simpan pribadi Anda.",
        ));
    }

    Ok(Json(serde_json::json!({
        "ok": true,
        "formation_id": formation_id
    })))
}

async fn remove_shortlist(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Path(formation_id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    ctx.db
        .execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "DELETE FROM shortlists WHERE user_id = ? AND formation_id = ?",
            vec![Value::from(user.id), Value::from(formation_id.clone())],
        ))
        .await?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "formation_id": formation_id
    })))
}

async fn list_checklists(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
) -> Result<Json<Vec<ChecklistItemDto>>, ApiError> {
    let rows = ctx
        .db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT item_key, label, category, is_checked, updated_at FROM checklist_items WHERE user_id = ? ORDER BY rowid ASC",
            vec![Value::from(user.id)],
        ))
        .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let checked_int: i32 = r.try_get("", "is_checked")?;
        out.push(ChecklistItemDto {
            item_key: r.try_get("", "item_key")?,
            label: r.try_get("", "label")?,
            category: r.try_get("", "category")?,
            is_checked: checked_int != 0,
            updated_at: r.try_get("", "updated_at")?,
        });
    }
    Ok(Json(out))
}

async fn update_checklist(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Path(item_key): Path<String>,
    Json(payload): Json<UpdateChecklistPayload>,
) -> Result<Json<ChecklistItemDto>, ApiError> {
    let now = Utc::now().to_rfc3339();
    let res = ctx
        .db
        .execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "UPDATE checklist_items SET is_checked = ?, updated_at = ? WHERE user_id = ? AND item_key = ?",
            vec![
                Value::from(if payload.is_checked { 1i32 } else { 0i32 }),
                Value::from(now.clone()),
                Value::from(user.id.clone()),
                Value::from(item_key.clone()),
            ],
        ))
        .await?;

    if res.rows_affected() == 0 {
        return Err(ApiError::not_found(
            "Item checklist tidak ditemukan pada akun Anda.",
        ));
    }

    let row = ctx
        .db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT item_key, label, category, is_checked, updated_at FROM checklist_items WHERE user_id = ? AND item_key = ?",
            vec![Value::from(user.id), Value::from(item_key)],
        ))
        .await?
        .ok_or_else(|| ApiError::not_found("Item checklist tidak ditemukan."))?;

    let checked_int: i32 = row.try_get("", "is_checked")?;
    Ok(Json(ChecklistItemDto {
        item_key: row.try_get("", "item_key")?,
        label: row.try_get("", "label")?,
        category: row.try_get("", "category")?,
        is_checked: checked_int != 0,
        updated_at: row.try_get("", "updated_at")?,
    }))
}

async fn dashboard(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
) -> Result<Json<DashboardResponse>, ApiError> {
    let events = load_schedule_events(&ctx).await?;
    let nearest_registration_deadline = events
        .iter()
        .find(|e| e.event_id == "SCH-NAS-02-PENDAFTARAN")
        .cloned();
    let nearest_skd_event = events
        .iter()
        .find(|e| e.event_id == "SCH-NAS-08-PELAKSANAAN-SKD")
        .cloned();

    let all_formations = load_all_formations(
        &ctx,
        &user.id,
        &user.exact_major_name,
        &user.education_level,
    )
    .await?;
    let verified_formations_count = all_formations.len();
    let shortlisted_formations: Vec<FormationDto> = all_formations
        .into_iter()
        .filter(|f| f.is_shortlisted)
        .collect();

    let chk_rows = ctx
        .db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT is_checked FROM checklist_items WHERE user_id = ?",
            vec![Value::from(user.id)],
        ))
        .await?;
    let checklist_total = chk_rows.len();
    let checklist_completed = chk_rows
        .iter()
        .filter(|r| r.try_get::<i32>("", "is_checked").unwrap_or(0) != 0)
        .count();

    let src_row = ctx
        .db
        .query_one_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT COUNT(*) AS cnt FROM sources WHERE status = 'terverifikasi'".to_string(),
        ))
        .await?;
    let verified_sources_count: usize = src_row
        .and_then(|r| r.try_get::<i64>("", "cnt").ok())
        .unwrap_or(0) as usize;

    let rs_row = ctx
        .db
        .query_one_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT code, name, duration_minutes, accessibility_duration_minutes, config_json FROM rulesets WHERE code = 'SKD-2026-KEPMEN674-V1'".to_string(),
        ))
        .await?;

    let skd_ruleset_summary = if let Some(r) = rs_row {
        let cfg_raw: String = r.try_get("", "config_json")?;
        let cfg: serde_json::Value = serde_json::from_str(&cfg_raw).unwrap_or_default();
        serde_json::json!({
            "code": r.try_get::<String>("", "code")?,
            "name": r.try_get::<String>("", "name")?,
            "duration_minutes": r.try_get::<i32>("", "duration_minutes")?,
            "accessibility_duration_minutes": r.try_get::<i32>("", "accessibility_duration_minutes")?,
            "config": cfg
        })
    } else {
        serde_json::json!({})
    };

    Ok(Json(DashboardResponse {
        today_wib: current_date_wib().format("%Y-%m-%d").to_string(),
        nearest_registration_deadline,
        nearest_skd_event,
        shortlist_count: shortlisted_formations.len(),
        shortlisted_formations,
        checklist_completed,
        checklist_total,
        verified_formations_count,
        verified_sources_count,
        skd_ruleset_summary,
        skb_syllabus_status: "Belum ditemukan per pemeriksaan terakhir (7 Desember 2026) — menggunakan Latihan pendukung".to_string(),
    }))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("api")
        .add("/health", get(health))
        .add("/dashboard", get(dashboard))
        .add("/formations", get(list_formations))
        .add("/formations/{id}", get(get_formation))
        .add("/sources", get(list_sources))
        .add("/schedules", get(list_schedules))
        .add("/shortlists", get(list_shortlists))
        .add("/shortlists", post(add_shortlist))
        .add("/shortlists/{formation_id}", patch(update_shortlist_note))
        .add("/shortlists/{formation_id}", delete(remove_shortlist))
        .add("/checklists", get(list_checklists))
        .add("/checklists/{item_key}", patch(update_checklist))
}
