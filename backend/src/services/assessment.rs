use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    path::Path,
};

use chrono::{DateTime, Duration, Utc};
use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, Statement, Value};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    error::ApiError,
    services::{
        auth::UserProfile,
        scoring::{
            ReviewItemDto, ScoringItemInput, ScoringOptionInput, SectionScoreDto,
            SkdRulesetConfig, TopicScoreDto, normalize_need_category, score_skd_attempt,
        },
    },
};

/* ============================================================
   1. CONTENT SCHEMA & VALIDATED IDEMPOTENT IMPORTER
   ============================================================ */

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct QuestionPackageFile {
    pub schema_version: String,
    pub package_id: String,
    pub title: String,
    #[serde(default = "default_exam_kind")]
    pub exam_kind: String,
    #[serde(default = "default_content_label")]
    pub content_label: String,
    #[serde(default)]
    pub linked_roles: Vec<String>,
    pub ruleset_code: String,
    pub version: String,
    pub status: String,
    pub review: PackageReviewMeta,
    pub section_files: Vec<String>,
}

fn default_exam_kind() -> String {
    "skd_cat".to_string()
}

fn default_content_label() -> String {
    "Resmi 674/2026".to_string()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PackageReviewMeta {
    pub reviewed_by: String,
    pub reviewed_at: String,
    pub notes: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct QuestionSectionFile {
    pub section: String,
    pub questions: Vec<QuestionRecordInput>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct QuestionRecordInput {
    pub id: String,
    pub topic: String,
    #[serde(default)]
    pub subtopic: String,
    #[serde(default = "default_difficulty")]
    pub difficulty: String,
    #[serde(default)]
    pub diagnostic: bool,
    pub stem: String,
    #[serde(default)]
    pub figure_svg: Option<String>,
    pub options: Vec<QuestionOptionInput>,
    pub explanation: String,
    pub status: String,
}

fn default_difficulty() -> String {
    "sedang".to_string()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct QuestionOptionInput {
    pub key: String,
    pub text: String,
    pub weight: i32,
}

#[derive(Debug, Clone)]
pub struct ValidatedQuestionPackage {
    pub meta: QuestionPackageFile,
    pub questions: Vec<(String, QuestionRecordInput)>, // (section, question)
}

#[derive(Debug, Clone, Serialize)]
pub struct QuestionImportReport {
    pub packages_upserted: usize,
    pub questions_upserted: usize,
    pub options_upserted: usize,
}

fn validate_figure_svg(qid: &str, svg: &str) -> Result<(), String> {
    let trimmed = svg.trim();
    if !trimmed.starts_with("<svg") {
        return Err(format!("{qid}: figure_svg harus diawali <svg"));
    }
    if trimmed.len() > 12 * 1024 {
        return Err(format!("{qid}: figure_svg melebihi batas 12 KB"));
    }
    let lower = trimmed.to_lowercase();
    if !lower.contains("viewbox") {
        return Err(format!("{qid}: figure_svg wajib memiliki viewBox"));
    }
    if lower.contains("<script") || lower.contains("javascript:") {
        return Err(format!("{qid}: figure_svg dilarang mengandung script"));
    }
    let stripped_ns = lower
        .replace("xmlns=\"http://www.w3.org/2000/svg\"", "")
        .replace("xmlns='http://www.w3.org/2000/svg'", "");
    if stripped_ns.contains("http://") || stripped_ns.contains("https://") {
        return Err(format!("{qid}: figure_svg dilarang mengandung tautan eksternal"));
    }
    for forbidden in ["onload=", "onclick=", "onerror=", "onmouseover="] {
        if lower.contains(forbidden) {
            return Err(format!("{qid}: figure_svg dilarang mengandung atribut {forbidden}"));
        }
    }
    Ok(())
}

pub fn validate_questions_package(pkg_dir: &Path) -> Result<ValidatedQuestionPackage, String> {
    let pkg_path = pkg_dir.join("package.json");
    let raw_pkg = fs::read_to_string(&pkg_path)
        .map_err(|e| format!("Gagal membaca {}: {e}", pkg_path.display()))?;
    let meta: QuestionPackageFile = serde_json::from_str(&raw_pkg)
        .map_err(|e| format!("JSON package.json tidak valid: {e}"))?;

    if meta.status != "published" {
        return Err(format!(
            "Paket {} berstatus '{}', hanya status 'published' yang dapat diimpor.",
            meta.package_id, meta.status
        ));
    }

    let mut all_questions: Vec<(String, QuestionRecordInput)> = Vec::new();
    let mut seen_ids: HashSet<String> = HashSet::new();
    let mut seen_stems: HashSet<String> = HashSet::new();
    let mut section_counts: HashMap<String, usize> = HashMap::new();
    let mut diag_counts: HashMap<String, usize> = HashMap::new();

    for sec_file in &meta.section_files {
        let path = pkg_dir.join(sec_file);
        let raw_sec = fs::read_to_string(&path)
            .map_err(|e| format!("Gagal membaca {}: {e}", path.display()))?;
        let sec: QuestionSectionFile = serde_json::from_str(&raw_sec)
            .map_err(|e| format!("JSON {} tidak valid: {e}", path.display()))?;

        let sec_name = sec.section.trim().to_uppercase();
        if !matches!(sec_name.as_str(), "TWK" | "TIU" | "TKP" | "SKB") {
            return Err(format!("Bagian tidak dikenal: {}", sec.section));
        }

        for q in sec.questions {
            if q.status != "published" {
                return Err(format!("Soal {} belum berstatus published.", q.id));
            }
            if !seen_ids.insert(q.id.clone()) {
                return Err(format!("ID soal duplikat: {}", q.id));
            }
            let norm_stem = q.stem.trim().to_lowercase();
            if norm_stem.is_empty() {
                return Err(format!("Stem soal {} kosong.", q.id));
            }
            if !seen_stems.insert(norm_stem) {
                return Err(format!("Stem soal duplikat pada {}.", q.id));
            }
            if q.options.len() != 5 {
                return Err(format!("Soal {} wajib memiliki tepat 5 opsi.", q.id));
            }

            let expected_keys = ["A", "B", "C", "D", "E"];
            let mut seen_opt_texts = HashSet::new();
            let mut weights = Vec::with_capacity(5);
            for (idx, opt) in q.options.iter().enumerate() {
                if opt.key != expected_keys[idx] {
                    return Err(format!(
                        "Soal {}: kunci opsi ke-{} harus {}, ditemukan {}",
                        q.id,
                        idx + 1,
                        expected_keys[idx],
                        opt.key
                    ));
                }
                let t = opt.text.trim().to_lowercase();
                if t.is_empty() {
                    return Err(format!("Soal {} opsi {} kosong.", q.id, opt.key));
                }
                if !seen_opt_texts.insert(t) {
                    return Err(format!("Soal {} memiliki teks opsi duplikat.", q.id));
                }
                weights.push(opt.weight);
            }

            if sec_name == "TKP" {
                let mut sorted = weights.clone();
                sorted.sort();
                if sorted != vec![1, 2, 3, 4, 5] {
                    return Err(format!(
                        "Soal TKP {} harus memiliki bobot unik 1..5, ditemukan {:?}",
                        q.id, weights
                    ));
                }
            } else {
                let fives = weights.iter().filter(|&&w| w == 5).count();
                let zeros = weights.iter().filter(|&&w| w == 0).count();
                if fives != 1 || zeros != 4 {
                    return Err(format!(
                        "Soal {} ({}) harus memiliki tepat 1 bobot 5 dan 4 bobot 0, ditemukan {:?}",
                        q.id, sec_name, weights
                    ));
                }
            }

            if let Some(svg) = q.figure_svg.as_deref() {
                validate_figure_svg(&q.id, svg)?;
            }

            *section_counts.entry(sec_name.clone()).or_insert(0) += 1;
            if q.diagnostic {
                *diag_counts.entry(sec_name.clone()).or_insert(0) += 1;
            }
            all_questions.push((sec_name.clone(), q));
        }
    }

    if meta.exam_kind == "skb_cat" {
        let skb_n = *section_counts.get("SKB").unwrap_or(&0);
        if skb_n < 10 {
            return Err(format!(
                "Paket SKB {} wajib memiliki minimal 10 soal SKB; ditemukan {skb_n}.",
                meta.package_id
            ));
        }
    } else {
        let twk_n = *section_counts.get("TWK").unwrap_or(&0);
        let tiu_n = *section_counts.get("TIU").unwrap_or(&0);
        let tkp_n = *section_counts.get("TKP").unwrap_or(&0);
        if (twk_n, tiu_n, tkp_n) != (30, 35, 45) {
            return Err(format!(
                "Jumlah soal paket {} harus TWK=30, TIU=35, TKP=45; ditemukan TWK={twk_n}, TIU={tiu_n}, TKP={tkp_n}.",
                meta.package_id
            ));
        }

        let d_twk = *diag_counts.get("TWK").unwrap_or(&0);
        let d_tiu = *diag_counts.get("TIU").unwrap_or(&0);
        let d_tkp = *diag_counts.get("TKP").unwrap_or(&0);
        if (d_twk, d_tiu, d_tkp) != (4, 5, 6) {
            return Err(format!(
                "Subset diagnosis paket {} harus TWK=4, TIU=5, TKP=6 (15 soal); ditemukan TWK={d_twk}, TIU={d_tiu}, TKP={d_tkp}.",
                meta.package_id
            ));
        }
    }

    Ok(ValidatedQuestionPackage {
        meta,
        questions: all_questions,
    })
}

pub async fn import_questions_dir(
    db: &DatabaseConnection,
    questions_root: &Path,
) -> Result<QuestionImportReport, String> {
    if !questions_root.exists() {
        return Err(format!(
            "Folder paket soal tidak ditemukan: {}",
            questions_root.display()
        ));
    }

    let mut pkg_dirs = Vec::new();
    for entry in fs::read_dir(questions_root)
        .map_err(|e| format!("Gagal membaca {}: {e}", questions_root.display()))?
    {
        let entry = entry.map_err(|e| e.to_string())?;
        let p = entry.path();
        if p.is_dir() && p.join("package.json").exists() {
            pkg_dirs.push(p);
        }
    }
    pkg_dirs.sort();

    let mut report = QuestionImportReport {
        packages_upserted: 0,
        questions_upserted: 0,
        options_upserted: 0,
    };

    let now = Utc::now().to_rfc3339();

    for dir in pkg_dirs {
        let pkg = validate_questions_package(&dir)?;
        let review_json = serde_json::to_string(&pkg.meta.review).unwrap_or_else(|_| "{}".into());
        let linked_roles_json =
            serde_json::to_string(&pkg.meta.linked_roles).unwrap_or_else(|_| "[]".into());

        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO question_packages (package_id, title, exam_kind, content_label, linked_roles_json, ruleset_code, version, status, review_json, imported_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(package_id) DO UPDATE SET
                title = excluded.title,
                exam_kind = excluded.exam_kind,
                content_label = excluded.content_label,
                linked_roles_json = excluded.linked_roles_json,
                ruleset_code = excluded.ruleset_code,
                version = excluded.version,
                status = excluded.status,
                review_json = excluded.review_json,
                imported_at = excluded.imported_at",
            vec![
                Value::from(pkg.meta.package_id.clone()),
                Value::from(pkg.meta.title.clone()),
                Value::from(pkg.meta.exam_kind.clone()),
                Value::from(pkg.meta.content_label.clone()),
                Value::from(linked_roles_json),
                Value::from(pkg.meta.ruleset_code.clone()),
                Value::from(pkg.meta.version.clone()),
                Value::from(pkg.meta.status.clone()),
                Value::from(review_json),
                Value::from(now.clone()),
            ],
        ))
        .await
        .map_err(|e| format!("Gagal upsert package {}: {e}", pkg.meta.package_id))?;

        let review_id = format!("REV-{}", pkg.meta.package_id);
        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO content_reviews (id, package_id, reviewed_by, reviewed_at, notes, status)
             VALUES (?, ?, ?, ?, ?, 'approved')
             ON CONFLICT(id) DO UPDATE SET
                reviewed_by = excluded.reviewed_by,
                reviewed_at = excluded.reviewed_at,
                notes = excluded.notes,
                status = 'approved'",
            vec![
                Value::from(review_id),
                Value::from(pkg.meta.package_id.clone()),
                Value::from(pkg.meta.review.reviewed_by.clone()),
                Value::from(pkg.meta.review.reviewed_at.clone()),
                Value::from(pkg.meta.review.notes.clone()),
            ],
        ))
        .await
        .map_err(|e| format!("Gagal upsert content_review: {e}"))?;

        report.packages_upserted += 1;

        for (idx, (section, q)) in pkg.questions.iter().enumerate() {
            let fig_val = match &q.figure_svg {
                Some(s) if !s.trim().is_empty() => Value::from(s.clone()),
                _ => Value::String(None),
            };

            db.execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "INSERT INTO questions (id, package_id, section, topic, subtopic, difficulty, is_diagnostic, stem, figure_svg, explanation, status, sort_order)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                 ON CONFLICT(id) DO UPDATE SET
                    package_id = excluded.package_id,
                    section = excluded.section,
                    topic = excluded.topic,
                    subtopic = excluded.subtopic,
                    difficulty = excluded.difficulty,
                    is_diagnostic = excluded.is_diagnostic,
                    stem = excluded.stem,
                    figure_svg = excluded.figure_svg,
                    explanation = excluded.explanation,
                    status = excluded.status,
                    sort_order = excluded.sort_order",
                vec![
                    Value::from(q.id.clone()),
                    Value::from(pkg.meta.package_id.clone()),
                    Value::from(section.clone()),
                    Value::from(q.topic.clone()),
                    Value::from(q.subtopic.clone()),
                    Value::from(q.difficulty.clone()),
                    Value::from(if q.diagnostic { 1 } else { 0 }),
                    Value::from(q.stem.clone()),
                    fig_val,
                    Value::from(q.explanation.clone()),
                    Value::from(q.status.clone()),
                    Value::from((idx + 1) as i32),
                ],
            ))
            .await
            .map_err(|e| format!("Gagal upsert soal {}: {e}", q.id))?;
            report.questions_upserted += 1;

            for opt in &q.options {
                db.execute_raw(Statement::from_sql_and_values(
                    DatabaseBackend::Sqlite,
                    "INSERT INTO question_options (question_id, option_key, option_text, weight)
                     VALUES (?, ?, ?, ?)
                     ON CONFLICT(question_id, option_key) DO UPDATE SET
                        option_text = excluded.option_text,
                        weight = excluded.weight",
                    vec![
                        Value::from(q.id.clone()),
                        Value::from(opt.key.clone()),
                        Value::from(opt.text.clone()),
                        Value::from(opt.weight),
                    ],
                ))
                .await
                .map_err(|e| format!("Gagal upsert opsi {} {}: {e}", q.id, opt.key))?;
                report.options_upserted += 1;
            }
        }
    }

    Ok(report)
}

/* ============================================================
   2. ZERO-LEAK ACTIVE DTOs & RESULT DTOs
   ============================================================ */

#[derive(Debug, Clone, Serialize)]
pub struct PackageTopicDto {
    pub section: String,
    pub topic: String,
    pub count: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PackageSummaryDto {
    pub package_id: String,
    pub title: String,
    pub exam_kind: String,
    pub content_label: String,
    pub linked_roles: Vec<String>,
    pub ruleset_code: String,
    pub question_count: i32,
    pub section_counts: BTreeMap<String, i32>,
    pub diagnostic_count: i32,
    pub duration_minutes: i32,
    pub accessibility_duration_minutes: i32,
    pub topics: Vec<PackageTopicDto>,
}

/// Compile-time zero-leak option DTO: intentionally has NO `weight` field.
#[derive(Debug, Clone, Serialize)]
pub struct ActiveOptionDto {
    pub key: String,
    pub text: String,
}

/// Compile-time zero-leak question DTO: intentionally has NO `correct_key` or `explanation`.
#[derive(Debug, Clone, Serialize)]
pub struct ActiveAttemptItemDto {
    pub position: i32,
    pub question_id: String,
    pub section: String,
    pub topic: String,
    pub stem: String,
    pub figure_svg: Option<String>,
    pub options: Vec<ActiveOptionDto>,
    pub selected_key: Option<String>,
    pub flagged: bool,
    pub answer_version: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct AttemptStateDto {
    pub id: String,
    pub package_id: String,
    pub mode: String,
    pub section: Option<String>,
    pub topic: Option<String>,
    pub status: String,
    pub started_at: String,
    pub deadline_at: String,
    pub server_now: String,
    pub duration_seconds: i32,
    pub items: Vec<ActiveAttemptItemDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AttemptSummaryDto {
    pub id: String,
    pub package_id: String,
    pub mode: String,
    pub section: Option<String>,
    pub topic: Option<String>,
    pub status: String,
    pub started_at: String,
    pub deadline_at: String,
    pub finished_at: Option<String>,
    pub question_count: i32,
    pub answered_count: i32,
    pub total_score: Option<i32>,
    pub max_total: Option<i32>,
    pub passed_all: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SaveAnswerResponseDto {
    pub position: i32,
    pub selected_key: Option<String>,
    pub flagged: bool,
    pub answer_version: i32,
    pub saved_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttemptResultDto {
    pub attempt_id: String,
    pub package_id: String,
    pub mode: String,
    pub section: Option<String>,
    pub topic: Option<String>,
    pub ruleset_code: String,
    pub finish_reason: String,
    pub started_at: String,
    pub finished_at: String,
    pub duration_used_seconds: i32,
    pub thresholds_applicable: bool,
    pub need_category: String,
    pub sections: Vec<SectionScoreDto>,
    pub total_score: i32,
    pub max_total: i32,
    pub passed_all: Option<bool>,
    pub topics: Vec<TopicScoreDto>,
    pub review: Vec<ReviewItemDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BookmarkItemDto {
    pub question_id: String,
    pub package_id: String,
    pub section: String,
    pub topic: String,
    pub stem: String,
    pub note: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StartAttemptInput {
    pub package_id: String,
    pub mode: String,
    #[serde(default)]
    pub section: Option<String>,
    #[serde(default)]
    pub topic: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SaveAnswerInput {
    pub selected_key: Option<String>,
    pub flagged: bool,
    pub client_seq: i32,
}

/* ============================================================
   3. SERVER-AUTHORITATIVE ATTEMPT LIFECYCLE
   ============================================================ */

pub async fn list_packages(db: &DatabaseConnection) -> Result<Vec<PackageSummaryDto>, ApiError> {
    let pkg_rows = db
        .query_all_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT p.package_id, p.title, p.exam_kind, p.content_label, p.linked_roles_json, p.ruleset_code,
                    COALESCE(r.duration_minutes, 100) AS duration_minutes,
                    COALESCE(r.accessibility_duration_minutes, 130) AS accessibility_duration_minutes
             FROM question_packages p
             LEFT JOIN rulesets r ON r.code = p.ruleset_code
             WHERE p.status = 'published'
             ORDER BY p.exam_kind DESC, p.package_id ASC"
                .to_string(),
        ))
        .await?;

    let mut out = Vec::new();
    for pr in pkg_rows {
        let package_id: String = pr.try_get("", "package_id")?;
        let title: String = pr.try_get("", "title")?;
        let exam_kind: String = pr.try_get("", "exam_kind").unwrap_or_else(|_| "skd_cat".into());
        let content_label: String = pr
            .try_get("", "content_label")
            .unwrap_or_else(|_| "Resmi 674/2026".into());
        let linked_raw: String = pr
            .try_get("", "linked_roles_json")
            .unwrap_or_else(|_| "[]".into());
        let linked_roles: Vec<String> = serde_json::from_str(&linked_raw).unwrap_or_default();
        let ruleset_code: String = pr.try_get("", "ruleset_code")?;
        let duration_minutes: i32 = pr.try_get("", "duration_minutes").unwrap_or(100);
        let accessibility_duration_minutes: i32 =
            pr.try_get("", "accessibility_duration_minutes").unwrap_or(130);

        let q_rows = db
            .query_all_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "SELECT section, topic, is_diagnostic
                 FROM questions
                 WHERE package_id = ? AND status = 'published'
                 ORDER BY sort_order ASC",
                vec![Value::from(package_id.clone())],
            ))
            .await?;

        let mut section_counts: BTreeMap<String, i32> = BTreeMap::new();
        let mut topic_counts: BTreeMap<(usize, String, String), i32> = BTreeMap::new();
        let mut diagnostic_count = 0;

        for qr in &q_rows {
            let sec: String = qr.try_get("", "section")?;
            let topic: String = qr.try_get("", "topic")?;
            let is_diag: i32 = qr.try_get("", "is_diagnostic").unwrap_or(0);
            *section_counts.entry(sec.clone()).or_insert(0) += 1;
            if is_diag != 0 {
                diagnostic_count += 1;
            }
            let ord = match sec.as_str() {
                "TWK" => 0,
                "TIU" => 1,
                "TKP" => 2,
                _ => 9,
            };
            *topic_counts.entry((ord, sec, topic)).or_insert(0) += 1;
        }

        let topics = topic_counts
            .into_iter()
            .map(|((_, section, topic), count)| PackageTopicDto {
                section,
                topic,
                count,
            })
            .collect();

        out.push(PackageSummaryDto {
            package_id,
            title,
            exam_kind,
            content_label,
            linked_roles,
            ruleset_code,
            question_count: q_rows.len() as i32,
            section_counts,
            diagnostic_count,
            duration_minutes,
            accessibility_duration_minutes,
            topics,
        });
    }

    Ok(out)
}

async fn load_ruleset_for_code(
    db: &DatabaseConnection,
    ruleset_code: &str,
) -> Result<(String, String, i32, i32, String), ApiError> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT id, code, duration_minutes, accessibility_duration_minutes, config_json
             FROM rulesets WHERE code = ?",
            vec![Value::from(ruleset_code.to_string())],
        ))
        .await?
        .ok_or_else(|| {
            ApiError::internal(format!("Ruleset {ruleset_code} belum tersedia di basis data."))
        })?;

    Ok((
        row.try_get("", "id")?,
        row.try_get("", "code")?,
        row.try_get("", "duration_minutes")?,
        row.try_get("", "accessibility_duration_minutes")?,
        row.try_get("", "config_json")?,
    ))
}

fn parse_rfc3339(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

pub async fn start_attempt(
    db: &DatabaseConnection,
    user: &UserProfile,
    input: StartAttemptInput,
) -> Result<AttemptStateDto, ApiError> {
    let mode = input.mode.trim().to_lowercase();
    if !matches!(mode.as_str(), "simulasi" | "diagnosis" | "latihan" | "skb") {
        return Err(ApiError::bad_request(
            "Mode ujian harus 'simulasi', 'diagnosis', 'latihan', atau 'skb'.",
        ));
    }

    // Check if user already has an active attempt; auto-finalize if past deadline
    let existing_active = db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT id, deadline_at FROM attempts WHERE user_id = ? AND status = 'active'",
            vec![Value::from(user.id.clone())],
        ))
        .await?;

    let now = Utc::now();
    for row in existing_active {
        let aid: String = row.try_get("", "id")?;
        let dl_str: String = row.try_get("", "deadline_at")?;
        if now >= parse_rfc3339(&dl_str) {
            let _ = finalize_attempt_internal(db, &aid, &user.id, "timeout").await?;
        } else {
            return Err(ApiError::conflict(
                "ATTEMPT_ACTIVE",
                format!("Anda masih memiliki sesi ujian aktif ({aid}). Lanjutkan atau selesaikan sesi tersebut terlebih dahulu."),
            ));
        }
    }

    // Verify package exists
    let pkg_row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT package_id, ruleset_code FROM question_packages WHERE package_id = ? AND status = 'published'",
            vec![Value::from(input.package_id.clone())],
        ))
        .await?
        .ok_or_else(|| ApiError::not_found("Paket soal tidak ditemukan."))?;
    let ruleset_code: String = pkg_row.try_get("", "ruleset_code")?;
    let (ruleset_id, _, dur_min, acc_dur_min, ruleset_config_json) =
        load_ruleset_for_code(db, &ruleset_code).await?;

    // Select questions for mode
    let section_filter = input
        .section
        .as_deref()
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty());
    let topic_filter = input
        .topic
        .as_deref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let question_ids: Vec<String> = match mode.as_str() {
        "simulasi" => {
            let rows = db
                .query_all_raw(Statement::from_sql_and_values(
                    DatabaseBackend::Sqlite,
                    "SELECT id FROM questions
                     WHERE package_id = ? AND status = 'published'
                     ORDER BY CASE section WHEN 'TWK' THEN 0 WHEN 'TIU' THEN 1 WHEN 'TKP' THEN 2 ELSE 9 END, sort_order ASC",
                    vec![Value::from(input.package_id.clone())],
                ))
                .await?;
            rows.into_iter()
                .filter_map(|r| r.try_get::<String>("", "id").ok())
                .collect()
        }
        "diagnosis" => {
            let rows = db
                .query_all_raw(Statement::from_sql_and_values(
                    DatabaseBackend::Sqlite,
                    "SELECT id FROM questions
                     WHERE package_id = ? AND status = 'published' AND is_diagnostic = 1
                     ORDER BY CASE section WHEN 'TWK' THEN 0 WHEN 'TIU' THEN 1 WHEN 'TKP' THEN 2 ELSE 9 END, sort_order ASC",
                    vec![Value::from(input.package_id.clone())],
                ))
                .await?;
            rows.into_iter()
                .filter_map(|r| r.try_get::<String>("", "id").ok())
                .collect()
        }
        "skb" => {
            let rows = if let Some(ref tp) = topic_filter {
                db.query_all_raw(Statement::from_sql_and_values(
                    DatabaseBackend::Sqlite,
                    "SELECT id FROM questions
                     WHERE package_id = ? AND status = 'published' AND section = 'SKB' AND topic = ?
                     ORDER BY sort_order ASC",
                    vec![
                        Value::from(input.package_id.clone()),
                        Value::from(tp.clone()),
                    ],
                ))
                .await?
            } else {
                db.query_all_raw(Statement::from_sql_and_values(
                    DatabaseBackend::Sqlite,
                    "SELECT id FROM questions
                     WHERE package_id = ? AND status = 'published' AND section = 'SKB'
                     ORDER BY sort_order ASC",
                    vec![Value::from(input.package_id.clone())],
                ))
                .await?
            };
            rows.into_iter()
                .filter_map(|r| r.try_get::<String>("", "id").ok())
                .collect()
        }
        "latihan" => {
            let sec = section_filter.clone().ok_or_else(|| {
                ApiError::bad_request("Mode latihan membutuhkan parameter section (TWK/TIU/TKP/SKB).")
            })?;
            if !matches!(sec.as_str(), "TWK" | "TIU" | "TKP" | "SKB") {
                return Err(ApiError::bad_request("Section harus TWK, TIU, TKP, atau SKB."));
            }
            let rows = if let Some(ref tp) = topic_filter {
                db.query_all_raw(Statement::from_sql_and_values(
                    DatabaseBackend::Sqlite,
                    "SELECT id FROM questions
                     WHERE package_id = ? AND status = 'published' AND section = ? AND topic = ?
                     ORDER BY sort_order ASC",
                    vec![
                        Value::from(input.package_id.clone()),
                        Value::from(sec),
                        Value::from(tp.clone()),
                    ],
                ))
                .await?
            } else {
                db.query_all_raw(Statement::from_sql_and_values(
                    DatabaseBackend::Sqlite,
                    "SELECT id FROM questions
                     WHERE package_id = ? AND status = 'published' AND section = ?
                     ORDER BY sort_order ASC",
                    vec![Value::from(input.package_id.clone()), Value::from(sec)],
                ))
                .await?
            };
            rows.into_iter()
                .filter_map(|r| r.try_get::<String>("", "id").ok())
                .collect()
        }
        _ => unreachable!(),
    };

    if question_ids.is_empty() {
        return Err(ApiError::bad_request(
            "Tidak ada soal yang tersedia untuk filter yang dipilih.",
        ));
    }

    let duration_seconds: i32 = match mode.as_str() {
        "simulasi" => {
            let mins = if user.accessibility_extra_time {
                acc_dur_min
            } else {
                dur_min
            };
            mins * 60
        }
        "diagnosis" => 15 * 60,
        "skb" | "latihan" => (question_ids.len() as i32) * 60,
        _ => 15 * 60,
    };

    let attempt_id = Uuid::new_v4().to_string();
    let started_at = now;
    let deadline_at = now + Duration::seconds(duration_seconds as i64);
    let need_cat = normalize_need_category(&user.need_category);

    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "INSERT INTO attempts (
            id, user_id, package_id, mode, section, topic, ruleset_id, ruleset_code,
            ruleset_config_json, need_category, status, duration_seconds, started_at, deadline_at
         ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'active', ?, ?, ?)",
        vec![
            Value::from(attempt_id.clone()),
            Value::from(user.id.clone()),
            Value::from(input.package_id.clone()),
            Value::from(mode.clone()),
            match section_filter {
                Some(s) => Value::from(s),
                None => Value::String(None),
            },
            match topic_filter {
                Some(t) => Value::from(t),
                None => Value::String(None),
            },
            Value::from(ruleset_id),
            Value::from(ruleset_code),
            Value::from(ruleset_config_json),
            Value::from(need_cat),
            Value::from(duration_seconds),
            Value::from(started_at.to_rfc3339()),
            Value::from(deadline_at.to_rfc3339()),
        ],
    ))
    .await?;

    for (idx, qid) in question_ids.iter().enumerate() {
        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO attempt_items (attempt_id, position, question_id) VALUES (?, ?, ?)",
            vec![
                Value::from(attempt_id.clone()),
                Value::from((idx + 1) as i32),
                Value::from(qid.clone()),
            ],
        ))
        .await?;
    }

    get_attempt_state(db, &attempt_id, &user.id).await
}

pub async fn get_attempt_state(
    db: &DatabaseConnection,
    attempt_id: &str,
    user_id: &str,
) -> Result<AttemptStateDto, ApiError> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT id, package_id, mode, section, topic, status, started_at, deadline_at, duration_seconds
             FROM attempts WHERE id = ? AND user_id = ?",
            vec![
                Value::from(attempt_id.to_string()),
                Value::from(user_id.to_string()),
            ],
        ))
        .await?
        .ok_or_else(|| ApiError::not_found("Sesi ujian tidak ditemukan."))?;

    let package_id: String = row.try_get("", "package_id")?;
    let mode: String = row.try_get("", "mode")?;
    let section: Option<String> = row.try_get("", "section").ok();
    let topic: Option<String> = row.try_get("", "topic").ok();
    let mut status: String = row.try_get("", "status")?;
    let started_at: String = row.try_get("", "started_at")?;
    let deadline_at: String = row.try_get("", "deadline_at")?;
    let duration_seconds: i32 = row.try_get("", "duration_seconds")?;

    let now = Utc::now();
    if status == "active" && now >= parse_rfc3339(&deadline_at) {
        let _ = finalize_attempt_internal(db, attempt_id, user_id, "timeout").await?;
        status = "finished".to_string();
    }

    if status != "active" {
        return Ok(AttemptStateDto {
            id: attempt_id.to_string(),
            package_id,
            mode,
            section,
            topic,
            status,
            started_at,
            deadline_at,
            server_now: now.to_rfc3339(),
            duration_seconds,
            items: Vec::new(),
        });
    }

    let item_rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT ai.position, q.id AS question_id, q.section, q.topic, q.stem, q.figure_svg,
                    aa.selected_key, COALESCE(aa.flagged, 0) AS flagged, COALESCE(aa.answer_version, 0) AS answer_version
             FROM attempt_items ai
             JOIN questions q ON q.id = ai.question_id
             LEFT JOIN attempt_answers aa ON aa.attempt_id = ai.attempt_id AND aa.position = ai.position
             WHERE ai.attempt_id = ?
             ORDER BY ai.position ASC",
            vec![Value::from(attempt_id.to_string())],
        ))
        .await?;

    let opt_rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT qo.question_id, qo.option_key, qo.option_text
             FROM attempt_items ai
             JOIN question_options qo ON qo.question_id = ai.question_id
             WHERE ai.attempt_id = ?
             ORDER BY qo.option_key ASC",
            vec![Value::from(attempt_id.to_string())],
        ))
        .await?;

    let mut opts_by_q: HashMap<String, Vec<ActiveOptionDto>> = HashMap::new();
    for or in opt_rows {
        let qid: String = or.try_get("", "question_id")?;
        let key: String = or.try_get("", "option_key")?;
        let text: String = or.try_get("", "option_text")?;
        opts_by_q
            .entry(qid)
            .or_default()
            .push(ActiveOptionDto { key, text });
    }

    let mut items = Vec::with_capacity(item_rows.len());
    for ir in item_rows {
        let qid: String = ir.try_get("", "question_id")?;
        let options = opts_by_q.remove(&qid).unwrap_or_default();
        items.push(ActiveAttemptItemDto {
            position: ir.try_get("", "position")?,
            question_id: qid,
            section: ir.try_get("", "section")?,
            topic: ir.try_get("", "topic")?,
            stem: ir.try_get("", "stem")?,
            figure_svg: ir.try_get("", "figure_svg").ok(),
            options,
            selected_key: ir.try_get("", "selected_key").ok(),
            flagged: ir.try_get::<i32>("", "flagged").unwrap_or(0) != 0,
            answer_version: ir.try_get("", "answer_version").unwrap_or(0),
        });
    }

    Ok(AttemptStateDto {
        id: attempt_id.to_string(),
        package_id,
        mode,
        section,
        topic,
        status,
        started_at,
        deadline_at,
        server_now: now.to_rfc3339(),
        duration_seconds,
        items,
    })
}

pub async fn save_answer(
    db: &DatabaseConnection,
    attempt_id: &str,
    user_id: &str,
    position: i32,
    input: SaveAnswerInput,
) -> Result<SaveAnswerResponseDto, ApiError> {
    if input.client_seq <= 0 {
        return Err(ApiError::bad_request("client_seq harus bilangan bulat positif."));
    }

    let normalized_key = match input.selected_key.as_deref() {
        Some(k) if !k.trim().is_empty() => {
            let up = k.trim().to_uppercase();
            if !matches!(up.as_str(), "A" | "B" | "C" | "D" | "E") {
                return Err(ApiError::bad_request("selected_key harus A, B, C, D, E, atau null."));
            }
            Some(up)
        }
        _ => None,
    };

    let attempt_row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT status, deadline_at FROM attempts WHERE id = ? AND user_id = ?",
            vec![
                Value::from(attempt_id.to_string()),
                Value::from(user_id.to_string()),
            ],
        ))
        .await?
        .ok_or_else(|| ApiError::not_found("Sesi ujian tidak ditemukan."))?;

    let status: String = attempt_row.try_get("", "status")?;
    let deadline_at: String = attempt_row.try_get("", "deadline_at")?;
    let now = Utc::now();

    if status != "active" {
        return Err(ApiError::conflict(
            "ATTEMPT_CLOSED",
            "Sesi ujian sudah selesai dan tidak dapat diubah lagi.",
        ));
    }
    if now >= parse_rfc3339(&deadline_at) {
        let _ = finalize_attempt_internal(db, attempt_id, user_id, "timeout").await?;
        return Err(ApiError::conflict(
            "ATTEMPT_CLOSED",
            "Waktu ujian telah habis; jawaban tidak lagi diterima.",
        ));
    }

    // Verify item exists in attempt
    let item_exists = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT position FROM attempt_items WHERE attempt_id = ? AND position = ?",
            vec![Value::from(attempt_id.to_string()), Value::from(position)],
        ))
        .await?;
    if item_exists.is_none() {
        return Err(ApiError::not_found("Nomor soal tidak ditemukan pada sesi ini."));
    }

    // Check current answer_version
    let existing = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT selected_key, flagged, answer_version, saved_at
             FROM attempt_answers WHERE attempt_id = ? AND position = ?",
            vec![Value::from(attempt_id.to_string()), Value::from(position)],
        ))
        .await?;

    if let Some(ex) = existing {
        let cur_key: Option<String> = ex.try_get("", "selected_key").ok();
        let cur_flagged: bool = ex.try_get::<i32>("", "flagged").unwrap_or(0) != 0;
        let cur_ver: i32 = ex.try_get("", "answer_version").unwrap_or(0);
        let cur_saved: String = ex.try_get("", "saved_at")?;

        if input.client_seq == cur_ver && cur_key == normalized_key && cur_flagged == input.flagged {
            return Ok(SaveAnswerResponseDto {
                position,
                selected_key: cur_key,
                flagged: cur_flagged,
                answer_version: cur_ver,
                saved_at: cur_saved,
            });
        }
        if input.client_seq <= cur_ver {
            return Err(ApiError::conflict(
                "STALE_ANSWER",
                "Jawaban yang lebih baru sudah tersimpan di server (kemungkinan dari tab lain).",
            ));
        }
    }

    let saved_at = now.to_rfc3339();
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "INSERT INTO attempt_answers (attempt_id, position, selected_key, flagged, answer_version, saved_at)
         VALUES (?, ?, ?, ?, ?, ?)
         ON CONFLICT(attempt_id, position) DO UPDATE SET
            selected_key = excluded.selected_key,
            flagged = excluded.flagged,
            answer_version = excluded.answer_version,
            saved_at = excluded.saved_at",
        vec![
            Value::from(attempt_id.to_string()),
            Value::from(position),
            match &normalized_key {
                Some(k) => Value::from(k.clone()),
                None => Value::String(None),
            },
            Value::from(if input.flagged { 1 } else { 0 }),
            Value::from(input.client_seq),
            Value::from(saved_at.clone()),
        ],
    ))
    .await?;

    Ok(SaveAnswerResponseDto {
        position,
        selected_key: normalized_key,
        flagged: input.flagged,
        answer_version: input.client_seq,
        saved_at,
    })
}

async fn finalize_attempt_internal(
    db: &DatabaseConnection,
    attempt_id: &str,
    user_id: &str,
    requested_reason: &str,
) -> Result<AttemptResultDto, ApiError> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT id, package_id, mode, section, topic, ruleset_code, ruleset_config_json,
                    need_category, status, started_at, deadline_at, duration_seconds, result_json
             FROM attempts WHERE id = ? AND user_id = ?",
            vec![
                Value::from(attempt_id.to_string()),
                Value::from(user_id.to_string()),
            ],
        ))
        .await?
        .ok_or_else(|| ApiError::not_found("Sesi ujian tidak ditemukan."))?;

    let status: String = row.try_get("", "status")?;
    if status == "finished" {
        if let Ok(Some(raw)) = row.try_get::<Option<String>>("", "result_json") {
            if let Ok(parsed) = serde_json::from_str::<AttemptResultDto>(&raw) {
                return Ok(parsed);
            }
        }
    }

    let package_id: String = row.try_get("", "package_id")?;
    let mode: String = row.try_get("", "mode")?;
    let section: Option<String> = row.try_get("", "section").ok();
    let topic: Option<String> = row.try_get("", "topic").ok();
    let ruleset_code: String = row.try_get("", "ruleset_code")?;
    let ruleset_config_json: String = row.try_get("", "ruleset_config_json")?;
    let need_category: String = row.try_get("", "need_category")?;
    let started_at_str: String = row.try_get("", "started_at")?;
    let deadline_at_str: String = row.try_get("", "deadline_at")?;
    let duration_seconds: i32 = row.try_get("", "duration_seconds")?;

    let ruleset: SkdRulesetConfig = serde_json::from_str(&ruleset_config_json)
        .map_err(|e| ApiError::internal(format!("Konfigurasi ruleset tidak valid: {e}")))?;

    let item_rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT ai.position, q.id AS question_id, q.section, q.topic, q.stem, q.figure_svg, q.explanation,
                    aa.selected_key, COALESCE(aa.flagged, 0) AS flagged
             FROM attempt_items ai
             JOIN questions q ON q.id = ai.question_id
             LEFT JOIN attempt_answers aa ON aa.attempt_id = ai.attempt_id AND aa.position = ai.position
             WHERE ai.attempt_id = ?
             ORDER BY ai.position ASC",
            vec![Value::from(attempt_id.to_string())],
        ))
        .await?;

    let opt_rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT qo.question_id, qo.option_key, qo.option_text, qo.weight
             FROM attempt_items ai
             JOIN question_options qo ON qo.question_id = ai.question_id
             WHERE ai.attempt_id = ?
             ORDER BY qo.option_key ASC",
            vec![Value::from(attempt_id.to_string())],
        ))
        .await?;

    let mut opts_by_q: HashMap<String, Vec<ScoringOptionInput>> = HashMap::new();
    for or in opt_rows {
        let qid: String = or.try_get("", "question_id")?;
        opts_by_q.entry(qid).or_default().push(ScoringOptionInput {
            key: or.try_get("", "option_key")?,
            text: or.try_get("", "option_text")?,
            weight: or.try_get("", "weight")?,
        });
    }

    let mut scoring_items = Vec::with_capacity(item_rows.len());
    for ir in item_rows {
        let qid: String = ir.try_get("", "question_id")?;
        let options = opts_by_q.remove(&qid).unwrap_or_default();
        scoring_items.push(ScoringItemInput {
            position: ir.try_get("", "position")?,
            question_id: qid,
            section: ir.try_get("", "section")?,
            topic: ir.try_get("", "topic")?,
            stem: ir.try_get("", "stem")?,
            figure_svg: ir.try_get("", "figure_svg").ok(),
            explanation: ir.try_get("", "explanation")?,
            options,
            selected_key: ir.try_get("", "selected_key").ok(),
            flagged: ir.try_get::<i32>("", "flagged").unwrap_or(0) != 0,
        });
    }

    let now = Utc::now();
    let started_dt = parse_rfc3339(&started_at_str);
    let deadline_dt = parse_rfc3339(&deadline_at_str);
    let finish_reason = if requested_reason == "timeout" || now >= deadline_dt {
        "timeout".to_string()
    } else {
        "submitted".to_string()
    };
    let finished_dt = if finish_reason == "timeout" && now > deadline_dt {
        deadline_dt
    } else {
        now
    };
    let used_secs = (finished_dt - started_dt)
        .num_seconds()
        .clamp(0, duration_seconds as i64) as i32;

    let thresholds_applicable = mode == "simulasi";
    let scored = score_skd_attempt(&ruleset, &need_category, thresholds_applicable, &scoring_items);

    let result = AttemptResultDto {
        attempt_id: attempt_id.to_string(),
        package_id,
        mode,
        section,
        topic,
        ruleset_code,
        finish_reason: finish_reason.clone(),
        started_at: started_at_str,
        finished_at: finished_dt.to_rfc3339(),
        duration_used_seconds: used_secs,
        thresholds_applicable: scored.thresholds_applicable,
        need_category: scored.need_category,
        sections: scored.sections,
        total_score: scored.total_score,
        max_total: scored.max_total,
        passed_all: scored.passed_all,
        topics: scored.topics,
        review: scored.review,
    };

    let result_json = serde_json::to_string(&result)
        .map_err(|e| ApiError::internal(format!("Gagal serialisasi hasil: {e}")))?;

    let passed_val = match result.passed_all {
        Some(true) => Value::from(1),
        Some(false) => Value::from(0),
        None => Value::Int(None),
    };

    // Atomic conditional update so concurrent finish calls are idempotent
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "UPDATE attempts
         SET status = 'finished',
             finish_reason = ?,
             finished_at = ?,
             total_score = ?,
             max_total = ?,
             passed_all = ?,
             result_json = ?
         WHERE id = ? AND user_id = ? AND status = 'active'",
        vec![
            Value::from(finish_reason),
            Value::from(result.finished_at.clone()),
            Value::from(result.total_score),
            Value::from(result.max_total),
            passed_val,
            Value::from(result_json),
            Value::from(attempt_id.to_string()),
            Value::from(user_id.to_string()),
        ],
    ))
    .await?;

    // Return canonical stored result
    let stored = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT result_json FROM attempts WHERE id = ? AND user_id = ?",
            vec![
                Value::from(attempt_id.to_string()),
                Value::from(user_id.to_string()),
            ],
        ))
        .await?;
    if let Some(srow) = stored {
        if let Ok(Some(raw)) = srow.try_get::<Option<String>>("", "result_json") {
            if let Ok(parsed) = serde_json::from_str::<AttemptResultDto>(&raw) {
                return Ok(parsed);
            }
        }
    }

    Ok(result)
}

pub async fn finish_attempt(
    db: &DatabaseConnection,
    attempt_id: &str,
    user_id: &str,
) -> Result<AttemptResultDto, ApiError> {
    finalize_attempt_internal(db, attempt_id, user_id, "submitted").await
}

pub async fn get_attempt_result(
    db: &DatabaseConnection,
    attempt_id: &str,
    user_id: &str,
) -> Result<AttemptResultDto, ApiError> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT status, deadline_at, result_json FROM attempts WHERE id = ? AND user_id = ?",
            vec![
                Value::from(attempt_id.to_string()),
                Value::from(user_id.to_string()),
            ],
        ))
        .await?
        .ok_or_else(|| ApiError::not_found("Sesi ujian tidak ditemukan."))?;

    let status: String = row.try_get("", "status")?;
    let deadline_at: String = row.try_get("", "deadline_at")?;

    if status == "active" {
        if Utc::now() >= parse_rfc3339(&deadline_at) {
            return finalize_attempt_internal(db, attempt_id, user_id, "timeout").await;
        }
        return Err(ApiError::conflict(
            "ATTEMPT_ACTIVE",
            "Hasil dan pembahasan baru tersedia setelah sesi ujian diselesaikan.",
        ));
    }

    if let Ok(Some(raw)) = row.try_get::<Option<String>>("", "result_json") {
        if let Ok(parsed) = serde_json::from_str::<AttemptResultDto>(&raw) {
            return Ok(parsed);
        }
    }

    finalize_attempt_internal(db, attempt_id, user_id, "submitted").await
}

pub async fn list_attempts(
    db: &DatabaseConnection,
    user_id: &str,
) -> Result<Vec<AttemptSummaryDto>, ApiError> {
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT a.id, a.package_id, a.mode, a.section, a.topic, a.status,
                    a.started_at, a.deadline_at, a.finished_at, a.total_score, a.max_total, a.passed_all,
                    (SELECT COUNT(*) FROM attempt_items ai WHERE ai.attempt_id = a.id) AS question_count,
                    (SELECT COUNT(*) FROM attempt_answers aa WHERE aa.attempt_id = a.id AND aa.selected_key IS NOT NULL) AS answered_count
             FROM attempts a
             WHERE a.user_id = ?
             ORDER BY a.started_at DESC
             LIMIT 40",
            vec![Value::from(user_id.to_string())],
        ))
        .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let passed_raw: Option<i32> = r.try_get("", "passed_all").ok();
        out.push(AttemptSummaryDto {
            id: r.try_get("", "id")?,
            package_id: r.try_get("", "package_id")?,
            mode: r.try_get("", "mode")?,
            section: r.try_get("", "section").ok(),
            topic: r.try_get("", "topic").ok(),
            status: r.try_get("", "status")?,
            started_at: r.try_get("", "started_at")?,
            deadline_at: r.try_get("", "deadline_at")?,
            finished_at: r.try_get("", "finished_at").ok(),
            question_count: r.try_get("", "question_count").unwrap_or(0),
            answered_count: r.try_get("", "answered_count").unwrap_or(0),
            total_score: r.try_get("", "total_score").ok(),
            max_total: r.try_get("", "max_total").ok(),
            passed_all: passed_raw.map(|v| v != 0),
        });
    }
    Ok(out)
}

/* ============================================================
   4. QUESTION BOOKMARKS (PER-USER ISOLATED)
   ============================================================ */

pub async fn list_bookmarks(
    db: &DatabaseConnection,
    user_id: &str,
) -> Result<Vec<BookmarkItemDto>, ApiError> {
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT b.question_id, q.package_id, q.section, q.topic, q.stem, b.note, b.created_at
             FROM question_bookmarks b
             JOIN questions q ON q.id = b.question_id
             WHERE b.user_id = ?
             ORDER BY b.created_at DESC",
            vec![Value::from(user_id.to_string())],
        ))
        .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        out.push(BookmarkItemDto {
            question_id: r.try_get("", "question_id")?,
            package_id: r.try_get("", "package_id")?,
            section: r.try_get("", "section")?,
            topic: r.try_get("", "topic")?,
            stem: r.try_get("", "stem")?,
            note: r.try_get("", "note").unwrap_or_default(),
            created_at: r.try_get("", "created_at")?,
        });
    }
    Ok(out)
}

pub async fn upsert_bookmark(
    db: &DatabaseConnection,
    user_id: &str,
    question_id: &str,
    note: &str,
) -> Result<(), ApiError> {
    let exists = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT id FROM questions WHERE id = ?",
            vec![Value::from(question_id.to_string())],
        ))
        .await?;
    if exists.is_none() {
        return Err(ApiError::not_found("Soal tidak ditemukan."));
    }

    let now = Utc::now().to_rfc3339();
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "INSERT INTO question_bookmarks (user_id, question_id, note, created_at)
         VALUES (?, ?, ?, ?)
         ON CONFLICT(user_id, question_id) DO UPDATE SET note = excluded.note",
        vec![
            Value::from(user_id.to_string()),
            Value::from(question_id.to_string()),
            Value::from(note.trim().to_string()),
            Value::from(now),
        ],
    ))
    .await?;
    Ok(())
}

pub async fn remove_bookmark(
    db: &DatabaseConnection,
    user_id: &str,
    question_id: &str,
) -> Result<(), ApiError> {
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "DELETE FROM question_bookmarks WHERE user_id = ? AND question_id = ?",
        vec![
            Value::from(user_id.to_string()),
            Value::from(question_id.to_string()),
        ],
    ))
    .await?;
    Ok(())
}
