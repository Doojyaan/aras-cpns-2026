use std::collections::{HashMap, HashSet};
use std::path::Path;

use chrono::{FixedOffset, NaiveDate, Utc};
use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, DbErr, Statement, Value};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SourcesFile {
    pub schema_version: String,
    pub checked_at_wib: String,
    pub sources: Vec<SourceRecord>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SourceRecord {
    pub source_id: String,
    pub url: String,
    pub portal_url: Option<String>,
    pub issuer: String,
    pub doc_number: String,
    pub title: String,
    pub published_date: Option<String>,
    pub checked_at: String,
    pub scope: String,
    #[serde(default)]
    pub reference_pages: String,
    pub status: String,
    #[serde(default = "default_version")]
    pub version: String,
    pub supersedes: Option<String>,
    pub notes: Option<String>,
}

fn default_version() -> String {
    "1.0".to_string()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FormationCsvRow {
    pub formation_id: String,
    pub fiscal_year: i32,
    pub agency_code: String,
    pub agency_name: String,
    pub job_title: String,
    #[serde(default)]
    pub formation_code: String,
    pub education_level: String,
    pub raw_qualifications: String,
    pub match_s1_informatika: String,
    pub match_s1_teknik_informatika: String,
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
    #[serde(default)]
    pub registration_close_time_wib: String,
    pub min_gpa: Option<f64>,
    #[serde(default)]
    pub accreditation_req: String,
    #[serde(default)]
    pub english_req: String,
    #[serde(default)]
    pub skb_format: String,
    #[serde(default)]
    pub special_requirements: String,
    pub source_id: String,
    pub source_url: String,
    pub source_ref: String,
    pub verification_status: String,
    pub checked_at_wib: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SchedulesFile {
    pub schema_version: String,
    pub checked_at_wib: String,
    pub events: Vec<ScheduleEventRecord>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ScheduleEventRecord {
    pub event_id: String,
    pub fiscal_year: i32,
    pub calendar_year_label: String,
    pub agency_code: Option<String>,
    pub stage_name: String,
    pub start_date: String,
    pub end_date: String,
    pub close_time_wib: Option<String>,
    pub time_precision: String,
    pub source_id: String,
    pub status: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone)]
pub struct ValidatedDataset {
    pub sources: SourcesFile,
    pub formations: Vec<FormationCsvRow>,
    pub schedules: SchedulesFile,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportReport {
    pub sources_upserted: usize,
    pub agencies_upserted: usize,
    pub formations_upserted: usize,
    pub qualifications_upserted: usize,
    pub schedules_upserted: usize,
    pub rulesets_upserted: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualificationEntry {
    pub raw_label: String,
    pub normalized_label: String,
    pub education_level: String,
    pub match_type: String,
    pub scope_agency_code: Option<String>,
    pub evidence_source_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MajorMatchEvaluation {
    pub status: String,
    pub reason: String,
    pub evidence_source_id: Option<String>,
}

/// Normalizes Indonesian study program labels ignoring case, hyphens, and punctuation.
pub fn normalize_major(input: &str) -> String {
    let cleaned: String = input
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let collapsed: Vec<&str> = cleaned.split_whitespace().collect();
    // Normalize common degree prefixes like "s 1" -> "s1", "d iv" -> "div", "d iii" -> "diii"
    let joined = collapsed.join(" ");
    joined
        .replace("s 1 ", "s1 ")
        .replace("d iv ", "div ")
        .replace("d 4 ", "div ")
        .replace("d iii ", "diii ")
        .replace("d 3 ", "diii ")
        .replace("s 2 ", "s2 ")
}

/// Evaluates whether a user's exact diploma major matches a formation using evidence-scoped rules.
/// Official equivalence (e.g., Kemlu FAQ S-1 Informatika <-> S-1 Teknik Informatika) NEVER leaks
/// across agencies because `scope_agency_code` must match `agency_code`.
pub fn evaluate_major_match(
    user_major: &str,
    user_level: &str,
    agency_code: &str,
    formation_level: &str,
    qualifications: &[QualificationEntry],
) -> MajorMatchEvaluation {
    let trimmed_major = user_major.trim();
    if trimmed_major.is_empty() {
        return MajorMatchEvaluation {
            status: "Perlu konfirmasi".to_string(),
            reason: "Nama program studi persis ijazah belum diisi pada Pengaturan.".to_string(),
            evidence_source_id: None,
        };
    }

    let user_norm = normalize_major(trimmed_major);
    let user_level_norm = normalize_major(user_level);

    // 1. Check strict Tercantum first
    for q in qualifications {
        if q.match_type == "tercantum" && q.normalized_label == user_norm {
            return MajorMatchEvaluation {
                status: "Tercantum".to_string(),
                reason: format!(
                    "Program studi '{}' tercantum persis pada kualifikasi resmi formasi ini.",
                    q.raw_label
                ),
                evidence_source_id: Some(q.evidence_source_id.clone()),
            };
        }
    }

    // 2. Check agency-scoped official equivalence (Padanan resmi)
    for q in qualifications {
        if q.match_type == "padanan_resmi"
            && q.normalized_label == user_norm
            && q.scope_agency_code.as_deref() == Some(agency_code)
        {
            return MajorMatchEvaluation {
                status: "Padanan resmi".to_string(),
                reason: format!(
                    "Diterima sebagai padanan resmi berdasarkan kebijakan khusus instansi {} ({}).",
                    agency_code, q.evidence_source_id
                ),
                evidence_source_id: Some(q.evidence_source_id.clone()),
            };
        }
    }

    // 3. Check education level incompatibility (e.g., S-1 user viewing D-III-only formation)
    let level_matches = formation_level
        .split('/')
        .any(|lvl| normalize_major(lvl) == user_level_norm);
    if !level_matches {
        return MajorMatchEvaluation {
            status: "Tidak tercantum".to_string(),
            reason: format!(
                "Jenjang formasi ({}) tidak sesuai dengan jenjang profil ({}); ijazah lebih tinggi tidak menggantikan jenjang yang dipersyaratkan.",
                formation_level, user_level
            ),
            evidence_source_id: None,
        };
    }

    // 4. Check closely related informatics nomenclature requiring explicit confirmation (e.g. "Ilmu Informatika")
    let has_related_informatics = qualifications.iter().any(|q| {
        q.match_type == "tercantum"
            && ((user_norm.contains("informatika") && q.normalized_label.contains("ilmu informatika"))
                || (user_norm.contains("teknik informatika")
                    && q.normalized_label.contains("teknik informasi")))
    });

    if has_related_informatics {
        return MajorMatchEvaluation {
            status: "Perlu konfirmasi".to_string(),
            reason: "Terdapat nomenklatur serumpun (mis. Ilmu Informatika / Teknik Informasi), namun nama prodi persis Anda tidak tercantum. Wajib konfirmasi ke helpdesk instansi atau SSCASN.".to_string(),
            evidence_source_id: None,
        };
    }

    MajorMatchEvaluation {
        status: "Tidak tercantum".to_string(),
        reason: format!(
            "Program studi '{}' tidak tercantum pada kualifikasi resmi formasi ini dan tidak ada padanan resmi yang berlaku pada instansi {}.",
            trimmed_major, agency_code
        ),
        evidence_source_id: None,
    }
}

/// Formats closing date and optional WIB time, explicitly marking missing times as "Jam perlu dicek".
pub fn format_close_label_wib(close_date: &str, close_time_wib: Option<&str>) -> String {
    let date_id = format_indonesian_date(close_date);
    match close_time_wib.map(str::trim).filter(|t| {
        !t.is_empty() && !t.eq_ignore_ascii_case("jam perlu dicek")
    }) {
        Some(time) => format!("{date_id}, pukul {time} WIB"),
        None => format!("{date_id} · Jam perlu dicek"),
    }
}

pub fn format_indonesian_date(iso_date: &str) -> String {
    let Ok(d) = NaiveDate::parse_from_str(iso_date, "%Y-%m-%d") else {
        return iso_date.to_string();
    };
    let month = match d.format("%m").to_string().as_str() {
        "01" => "Januari",
        "02" => "Februari",
        "03" => "Maret",
        "04" => "April",
        "05" => "Mei",
        "06" => "Juni",
        "07" => "Juli",
        "08" => "Agustus",
        "09" => "September",
        "10" => "Oktober",
        "11" => "November",
        "12" => "Desember",
        _ => "",
    };
    format!("{} {} {}", d.format("%-d"), month, d.format("%Y"))
}

pub fn current_date_wib() -> NaiveDate {
    let wib = FixedOffset::east_opt(7 * 3600).expect("valid +07:00 offset");
    Utc::now().with_timezone(&wib).date_naive()
}

pub fn validate_data_dir(data_dir: &Path) -> Result<ValidatedDataset, String> {
    let sources_raw = std::fs::read_to_string(data_dir.join("sources.json"))
        .map_err(|e| format!("Gagal membaca sources.json: {e}"))?;
    let sources: SourcesFile = serde_json::from_str(&sources_raw)
        .map_err(|e| format!("Format JSON sources.json tidak valid: {e}"))?;

    let mut source_ids = HashSet::new();
    for s in &sources.sources {
        if s.source_id.trim().is_empty() || !s.url.starts_with("http") {
            return Err(format!("Sumber '{}' tidak memiliki ID/URL valid", s.source_id));
        }
        if !source_ids.insert(s.source_id.clone()) {
            return Err(format!("Duplikat source_id pada sources.json: {}", s.source_id));
        }
    }

    let mut rdr = csv::Reader::from_path(data_dir.join("formations.csv"))
        .map_err(|e| format!("Gagal membaca formations.csv: {e}"))?;
    let mut formations = Vec::new();
    let mut formation_ids = HashSet::new();
    for (idx, rec) in rdr.deserialize::<FormationCsvRow>().enumerate() {
        let row = rec.map_err(|e| format!("Baris {} formations.csv tidak valid: {e}", idx + 2))?;
        if !formation_ids.insert(row.formation_id.clone()) {
            return Err(format!("Duplikat formation_id: {}", row.formation_id));
        }
        if !source_ids.contains(&row.source_id) {
            return Err(format!(
                "formation {} merujuk source_id tak dikenal: {}",
                row.formation_id, row.source_id
            ));
        }
        NaiveDate::parse_from_str(&row.registration_open_date, "%Y-%m-%d").map_err(|_| {
            format!(
                "Tanggal buka tidak valid pada {}: {}",
                row.formation_id, row.registration_open_date
            )
        })?;
        NaiveDate::parse_from_str(&row.registration_close_date, "%Y-%m-%d").map_err(|_| {
            format!(
                "Tanggal tutup tidak valid pada {}: {}",
                row.formation_id, row.registration_close_date
            )
        })?;
        if row.quota_total <= 0 {
            return Err(format!("Kuota tidak valid pada {}", row.formation_id));
        }
        formations.push(row);
    }

    let schedules_raw = std::fs::read_to_string(data_dir.join("schedules.json"))
        .map_err(|e| format!("Gagal membaca schedules.json: {e}"))?;
    let schedules: SchedulesFile = serde_json::from_str(&schedules_raw)
        .map_err(|e| format!("Format JSON schedules.json tidak valid: {e}"))?;

    let mut event_ids = HashSet::new();
    for ev in &schedules.events {
        if !event_ids.insert(ev.event_id.clone()) {
            return Err(format!("Duplikat event_id: {}", ev.event_id));
        }
        if !source_ids.contains(&ev.source_id) {
            return Err(format!(
                "Jadwal {} merujuk source_id tak dikenal: {}",
                ev.event_id, ev.source_id
            ));
        }
        NaiveDate::parse_from_str(&ev.start_date, "%Y-%m-%d")
            .map_err(|_| format!("start_date tidak valid pada {}", ev.event_id))?;
        NaiveDate::parse_from_str(&ev.end_date, "%Y-%m-%d")
            .map_err(|_| format!("end_date tidak valid pada {}", ev.event_id))?;
    }

    Ok(ValidatedDataset {
        sources,
        formations,
        schedules,
    })
}

pub async fn import_data_dir(
    db: &DatabaseConnection,
    data_dir: &Path,
) -> Result<ImportReport, String> {
    let dataset = validate_data_dir(data_dir)?;
    let mut report = ImportReport {
        sources_upserted: 0,
        agencies_upserted: 0,
        formations_upserted: 0,
        qualifications_upserted: 0,
        schedules_upserted: 0,
        rulesets_upserted: 0,
    };

    // 1. Upsert sources
    for s in &dataset.sources.sources {
        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO sources (source_id, url, portal_url, issuer, doc_number, title, published_date, checked_at, scope, reference_pages, status, version, supersedes_source_id, notes)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(source_id) DO UPDATE SET
                url = excluded.url,
                portal_url = excluded.portal_url,
                issuer = excluded.issuer,
                doc_number = excluded.doc_number,
                title = excluded.title,
                published_date = excluded.published_date,
                checked_at = excluded.checked_at,
                scope = excluded.scope,
                reference_pages = excluded.reference_pages,
                status = excluded.status,
                version = excluded.version,
                supersedes_source_id = excluded.supersedes_source_id,
                notes = excluded.notes",
            vec![
                Value::from(s.source_id.clone()),
                Value::from(s.url.clone()),
                opt_str(&s.portal_url),
                Value::from(s.issuer.clone()),
                Value::from(s.doc_number.clone()),
                Value::from(s.title.clone()),
                opt_str(&s.published_date),
                Value::from(s.checked_at.clone()),
                Value::from(s.scope.clone()),
                Value::from(s.reference_pages.clone()),
                Value::from(s.status.clone()),
                Value::from(s.version.clone()),
                opt_str(&s.supersedes),
                opt_str(&s.notes),
            ],
        ))
        .await
        .map_err(|e| format!("Gagal upsert source {}: {e}", s.source_id))?;
        report.sources_upserted += 1;
    }

    // 2. Upsert agencies
    let mut seen_agencies: HashMap<String, (String, String)> = HashMap::new();
    for f in &dataset.formations {
        seen_agencies
            .entry(f.agency_code.clone())
            .or_insert_with(|| (f.agency_name.clone(), f.source_url.clone()));
    }
    for (code, (name, portal_url)) in seen_agencies {
        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO agencies (code, name, portal_url, sscasn_registered)
             VALUES (?, ?, ?, 1)
             ON CONFLICT(code) DO UPDATE SET
                name = excluded.name,
                portal_url = excluded.portal_url",
            vec![Value::from(code), Value::from(name), Value::from(portal_url)],
        ))
        .await
        .map_err(|e| format!("Gagal upsert agency: {e}"))?;
        report.agencies_upserted += 1;
    }

    // 3. Upsert formations and their normalized qualifications (idempotent!)
    for f in &dataset.formations {
        let close_time = {
            let t = f.registration_close_time_wib.trim();
            if t.is_empty() || t.eq_ignore_ascii_case("jam perlu dicek") {
                None
            } else {
                Some(t.to_string())
            }
        };

        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO formations (
                id, fiscal_year, agency_code, job_title, formation_code, education_level,
                raw_qualifications, match_s1_informatika, match_s1_teknik_informatika,
                need_category, quota_total, quota_umum, quota_cumlaude, quota_disabilitas, quota_papua,
                placement_unit, placement_location, registration_open_date, registration_close_date,
                registration_close_time_wib, min_gpa, accreditation_req, english_req, skb_format,
                special_requirements, source_id, source_url, source_ref, lifecycle_status,
                verification_status, checked_at
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'published', ?, ?)
             ON CONFLICT(id) DO UPDATE SET
                fiscal_year = excluded.fiscal_year,
                agency_code = excluded.agency_code,
                job_title = excluded.job_title,
                formation_code = excluded.formation_code,
                education_level = excluded.education_level,
                raw_qualifications = excluded.raw_qualifications,
                match_s1_informatika = excluded.match_s1_informatika,
                match_s1_teknik_informatika = excluded.match_s1_teknik_informatika,
                need_category = excluded.need_category,
                quota_total = excluded.quota_total,
                quota_umum = excluded.quota_umum,
                quota_cumlaude = excluded.quota_cumlaude,
                quota_disabilitas = excluded.quota_disabilitas,
                quota_papua = excluded.quota_papua,
                placement_unit = excluded.placement_unit,
                placement_location = excluded.placement_location,
                registration_open_date = excluded.registration_open_date,
                registration_close_date = excluded.registration_close_date,
                registration_close_time_wib = excluded.registration_close_time_wib,
                min_gpa = excluded.min_gpa,
                accreditation_req = excluded.accreditation_req,
                english_req = excluded.english_req,
                skb_format = excluded.skb_format,
                special_requirements = excluded.special_requirements,
                source_id = excluded.source_id,
                source_url = excluded.source_url,
                source_ref = excluded.source_ref,
                verification_status = excluded.verification_status,
                checked_at = excluded.checked_at",
            vec![
                Value::from(f.formation_id.clone()),
                Value::from(f.fiscal_year),
                Value::from(f.agency_code.clone()),
                Value::from(f.job_title.clone()),
                Value::from(f.formation_code.clone()),
                Value::from(f.education_level.clone()),
                Value::from(f.raw_qualifications.clone()),
                Value::from(f.match_s1_informatika.clone()),
                Value::from(f.match_s1_teknik_informatika.clone()),
                Value::from(f.need_category.clone()),
                Value::from(f.quota_total),
                opt_i32(f.quota_umum),
                opt_i32(f.quota_cumlaude),
                opt_i32(f.quota_disabilitas),
                opt_i32(f.quota_papua),
                Value::from(f.placement_unit.clone()),
                Value::from(f.placement_location.clone()),
                Value::from(f.registration_open_date.clone()),
                Value::from(f.registration_close_date.clone()),
                opt_str(&close_time),
                opt_f64(f.min_gpa),
                Value::from(f.accreditation_req.clone()),
                Value::from(f.english_req.clone()),
                Value::from(f.skb_format.clone()),
                Value::from(f.special_requirements.clone()),
                Value::from(f.source_id.clone()),
                Value::from(f.source_url.clone()),
                Value::from(f.source_ref.clone()),
                Value::from(f.verification_status.clone()),
                Value::from(f.checked_at_wib.clone()),
            ],
        ))
        .await
        .map_err(|e| format!("Gagal upsert formation {}: {e}", f.formation_id))?;
        report.formations_upserted += 1;

        // Replace qualifications deterministically for this formation (idempotent)
        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "DELETE FROM qualifications WHERE formation_id = ?",
            vec![Value::from(f.formation_id.clone())],
        ))
        .await
        .map_err(|e| format!("Gagal reset qualifications {}: {e}", f.formation_id))?;

        let mut seen_norm = HashSet::new();
        for (q_idx, raw) in f.raw_qualifications.split(';').enumerate() {
            let label = raw.trim();
            if label.is_empty() || label.starts_with('(') {
                continue;
            }
            let norm = normalize_major(label);
            if !seen_norm.insert(norm.clone()) {
                continue;
            }
            let level = infer_level_from_label(label, &f.education_level);
            db.execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "INSERT INTO qualifications (id, formation_id, raw_label, normalized_label, education_level, match_type, scope_agency_code, evidence_source_id)
                 VALUES (?, ?, ?, ?, ?, 'tercantum', NULL, ?)",
                vec![
                    Value::from(format!("qual-{}-{q_idx}", f.formation_id)),
                    Value::from(f.formation_id.clone()),
                    Value::from(label.to_string()),
                    Value::from(norm),
                    Value::from(level),
                    Value::from(f.source_id.clone()),
                ],
            ))
            .await
            .map_err(|e| format!("Gagal insert qualification {}: {e}", f.formation_id))?;
            report.qualifications_upserted += 1;
        }

        // Insert Kemlu agency-scoped official equivalence if match_s1_informatika == "Padanan resmi"
        if f.agency_code == "KEMLU" && f.match_s1_informatika.eq_ignore_ascii_case("Padanan resmi") {
            let norm_inf = normalize_major("S-1 Informatika");
            if seen_norm.insert(norm_inf.clone()) {
                db.execute_raw(Statement::from_sql_and_values(
                    DatabaseBackend::Sqlite,
                    "INSERT INTO qualifications (id, formation_id, raw_label, normalized_label, education_level, match_type, scope_agency_code, evidence_source_id)
                     VALUES (?, ?, 'S-1 Informatika', ?, 'S-1', 'padanan_resmi', 'KEMLU', 'SRC-KEMLU-FAQ-2026')",
                    vec![
                        Value::from(format!("qual-{}-padanan-s1inf", f.formation_id)),
                        Value::from(f.formation_id.clone()),
                        Value::from(norm_inf),
                    ],
                ))
                .await
                .map_err(|e| format!("Gagal insert padanan Kemlu: {e}"))?;
                report.qualifications_upserted += 1;
            }
        }
    }

    // 4. Upsert schedule events
    for ev in &dataset.schedules.events {
        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO schedule_events (event_id, fiscal_year, calendar_year_label, agency_code, stage_name, start_date, end_date, close_time_wib, time_precision, source_id, status, notes, checked_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(event_id) DO UPDATE SET
                fiscal_year = excluded.fiscal_year,
                calendar_year_label = excluded.calendar_year_label,
                agency_code = excluded.agency_code,
                stage_name = excluded.stage_name,
                start_date = excluded.start_date,
                end_date = excluded.end_date,
                close_time_wib = excluded.close_time_wib,
                time_precision = excluded.time_precision,
                source_id = excluded.source_id,
                status = excluded.status,
                notes = excluded.notes,
                checked_at = excluded.checked_at",
            vec![
                Value::from(ev.event_id.clone()),
                Value::from(ev.fiscal_year),
                Value::from(ev.calendar_year_label.clone()),
                opt_str(&ev.agency_code),
                Value::from(ev.stage_name.clone()),
                Value::from(ev.start_date.clone()),
                Value::from(ev.end_date.clone()),
                opt_str(&ev.close_time_wib),
                Value::from(ev.time_precision.clone()),
                Value::from(ev.source_id.clone()),
                Value::from(ev.status.clone()),
                Value::from(ev.notes.clone()),
                Value::from(dataset.schedules.checked_at_wib.clone()),
            ],
        ))
        .await
        .map_err(|e| format!("Gagal upsert schedule {}: {e}", ev.event_id))?;
        report.schedules_upserted += 1;
    }

    // 5. Upsert versioned official rulesets (KepmenPANRB 674/2026)
    let rulesets = [
        (
            "rs-skd-2026-v1",
            "SKD-2026-KEPMEN674-V1",
            "SKD CPNS TA 2026 (KepmenPANRB 674/2026)",
            "skd_cat",
            2026,
            "1.0",
            100,
            130,
            r#"{"sections":{"TWK":{"count":30,"correct":5,"wrong":0,"empty":0,"max":150},"TIU":{"count":35,"correct":5,"wrong":0,"empty":0,"max":175},"TKP":{"count":45,"min":1,"max_option":5,"empty":0,"max":225}},"max_total":550,"thresholds":{"umum":{"TWK":65,"TIU":80,"TKP":166},"cumlaude":{"total":311,"TIU":85},"diaspora":{"total":311,"TIU":85},"disabilitas":{"total":286,"TIU":60},"papua":{"total":286,"TIU":60}}}"#,
            "SRC-PANRB-KEPMEN-674-2026",
            1,
        ),
        (
            "rs-skb-2026-100-v1",
            "SKB-2026-KEPMEN674-100-V1",
            "SKB CAT TA 2026 — 100 Soal (KepmenPANRB 674/2026)",
            "skb_cat",
            2026,
            "1.0",
            90,
            120,
            r#"{"count":100,"correct":5,"wrong":0,"empty":0,"max":500}"#,
            "SRC-PANRB-KEPMEN-674-2026",
            1,
        ),
        (
            "rs-skb-2026-80-v1",
            "SKB-2026-KEPMEN674-80-V1",
            "SKB CAT TA 2026 — 80 Soal Dominan Hitungan (KepmenPANRB 674/2026)",
            "skb_cat",
            2026,
            "1.0",
            90,
            120,
            r#"{"count":80,"correct":5,"wrong":0,"empty":0,"max":400}"#,
            "SRC-PANRB-KEPMEN-674-2026",
            1,
        ),
    ];

    for r in rulesets {
        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO rulesets (id, code, name, exam_kind, fiscal_year, version, duration_minutes, accessibility_duration_minutes, config_json, source_id, is_active)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                duration_minutes = excluded.duration_minutes,
                accessibility_duration_minutes = excluded.accessibility_duration_minutes,
                config_json = excluded.config_json,
                is_active = excluded.is_active",
            vec![
                Value::from(r.0.to_string()),
                Value::from(r.1.to_string()),
                Value::from(r.2.to_string()),
                Value::from(r.3.to_string()),
                Value::from(r.4),
                Value::from(r.5.to_string()),
                Value::from(r.6),
                Value::from(r.7),
                Value::from(r.8.to_string()),
                Value::from(r.9.to_string()),
                Value::from(r.10),
            ],
        ))
        .await
        .map_err(|e| format!("Gagal upsert ruleset {}: {e}", r.1))?;
        report.rulesets_upserted += 1;
    }

    Ok(report)
}

/// Marks a previous formation version as `superseded` when an official addendum revises it.
pub async fn mark_formation_superseded(
    db: &DatabaseConnection,
    formation_id: &str,
) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "UPDATE formations SET lifecycle_status = 'superseded' WHERE id = ?",
        vec![Value::from(formation_id.to_string())],
    ))
    .await?;
    Ok(())
}

fn infer_level_from_label(label: &str, fallback: &str) -> String {
    let up = label.to_uppercase();
    if up.starts_with("S-1") || up.starts_with("S1") {
        "S-1".to_string()
    } else if up.starts_with("D-IV") || up.starts_with("D4") {
        "D-IV".to_string()
    } else if up.starts_with("D-III") || up.starts_with("D3") {
        "D-III".to_string()
    } else if up.starts_with("S-2") || up.starts_with("S2") {
        "S-2".to_string()
    } else {
        fallback.to_string()
    }
}

fn opt_str(v: &Option<String>) -> Value {
    match v {
        Some(s) => Value::from(s.clone()),
        None => Value::String(None),
    }
}

fn opt_i32(v: Option<i32>) -> Value {
    match v {
        Some(n) => Value::from(n),
        None => Value::Int(None),
    }
}

fn opt_f64(v: Option<f64>) -> Value {
    match v {
        Some(n) => Value::from(n),
        None => Value::Double(None),
    }
}
