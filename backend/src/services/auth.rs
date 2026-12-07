use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::CookieJar;
use chrono::{Duration, Utc};
use cookie::{Cookie, SameSite};
use loco_rs::{app::AppContext, hash};
use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, DbErr, Statement, Value};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::error::ApiError;

pub const SESSION_COOKIE_NAME: &str = "ruang_siap_session";
const SESSION_TTL_DAYS: i64 = 14;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: String,
    pub email: String,
    pub nickname: String,
    pub education_level: String,
    pub exact_major_name: String,
    pub need_category: String,
    pub target_agency_codes: Vec<String>,
    pub preferred_locations: Vec<String>,
    pub target_exam_date: Option<String>,
    pub accessibility_extra_time: bool,
}

#[derive(Debug, Clone)]
pub struct AuthUser(pub UserProfile);

pub fn hash_session_token(raw_token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw_token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn build_session_cookie(raw_token: String) -> Cookie<'static> {
    let is_prod = std::env::var("LOCO_ENV")
        .map(|v| v.eq_ignore_ascii_case("production"))
        .unwrap_or(false);
    Cookie::build((SESSION_COOKIE_NAME, raw_token))
        .path("/")
        .http_only(true)
        .secure(is_prod)
        .same_site(if is_prod {
            SameSite::None
        } else {
            SameSite::Lax
        })
        .max_age(cookie::time::Duration::days(SESSION_TTL_DAYS))
        .build()
}

pub fn build_clear_session_cookie() -> Cookie<'static> {
    let is_prod = std::env::var("LOCO_ENV")
        .map(|v| v.eq_ignore_ascii_case("production"))
        .unwrap_or(false);
    Cookie::build((SESSION_COOKIE_NAME, ""))
        .path("/")
        .http_only(true)
        .secure(is_prod)
        .same_site(if is_prod {
            SameSite::None
        } else {
            SameSite::Lax
        })
        .max_age(cookie::time::Duration::seconds(0))
        .build()
}

pub async fn authenticate_user(
    db: &DatabaseConnection,
    email: &str,
    password: &str,
) -> Result<Option<(UserProfile, String)>, DbErr> {
    let normalized_email = email.trim().to_lowercase();
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT id, email, password_hash, nickname, education_level, exact_major_name, need_category, target_agency_codes, preferred_locations, target_exam_date, accessibility_extra_time FROM users WHERE lower(email) = ?",
            vec![Value::from(normalized_email)],
        ))
        .await?;

    let Some(row) = row else {
        return Ok(None);
    };

    let password_hash: String = row.try_get("", "password_hash")?;
    if !hash::verify_password(password, &password_hash) {
        return Ok(None);
    }

    let profile = parse_user_row(&row)?;
    let raw_token = format!("{}-{}", Uuid::new_v4(), hash::random_string(32));
    let token_hash = hash_session_token(&raw_token);
    let now = Utc::now();
    let expires = now + Duration::days(SESSION_TTL_DAYS);

    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "INSERT INTO sessions (token_hash, user_id, expires_at, created_at) VALUES (?, ?, ?, ?)",
        vec![
            Value::from(token_hash),
            Value::from(profile.id.clone()),
            Value::from(expires.to_rfc3339()),
            Value::from(now.to_rfc3339()),
        ],
    ))
    .await?;

    Ok(Some((profile, raw_token)))
}

pub async fn load_user_by_token(
    db: &DatabaseConnection,
    raw_token: &str,
) -> Result<Option<UserProfile>, DbErr> {
    let token_hash = hash_session_token(raw_token);
    let now = Utc::now().to_rfc3339();
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT u.id, u.email, u.nickname, u.education_level, u.exact_major_name, u.need_category, u.target_agency_codes, u.preferred_locations, u.target_exam_date, u.accessibility_extra_time
             FROM sessions s
             JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = ? AND s.expires_at > ?",
            vec![Value::from(token_hash), Value::from(now)],
        ))
        .await?;

    match row {
        Some(r) => Ok(Some(parse_user_row(&r)?)),
        None => Ok(None),
    }
}

pub async fn revoke_session(db: &DatabaseConnection, raw_token: &str) -> Result<(), DbErr> {
    let token_hash = hash_session_token(raw_token);
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "DELETE FROM sessions WHERE token_hash = ?",
        vec![Value::from(token_hash)],
    ))
    .await?;
    Ok(())
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegisterPrivateInput {
    pub slot: String, // "adit" | "debby"
    pub invite_code: String,
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub nickname: Option<String>,
    #[serde(default)]
    pub exact_major_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegistrationStatusDto {
    pub open_slots: Vec<String>,
    pub registration_open: bool,
}

pub fn expected_invite_code() -> String {
    std::env::var("ARAS_INVITE_CODE").unwrap_or_else(|_| "ARAS-ADIT-DEBBY-2026".to_string())
}

pub async fn get_registration_status(
    db: &DatabaseConnection,
) -> Result<RegistrationStatusDto, ApiError> {
    let rows = db
        .query_all_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT id, email FROM users WHERE id IN ('usr-adit-0001', 'usr-partner-0002')"
                .to_string(),
        ))
        .await?;

    let mut open_slots = Vec::new();
    let mut has_adit_row = false;
    let mut has_debby_row = false;

    for r in rows {
        let id: String = r.try_get("", "id")?;
        let email: String = r.try_get("", "email")?;
        let is_placeholder = email.ends_with("@ruangsiap.local");
        if id == "usr-adit-0001" {
            has_adit_row = true;
            if is_placeholder {
                open_slots.push("adit".to_string());
            }
        } else if id == "usr-partner-0002" {
            has_debby_row = true;
            if is_placeholder {
                open_slots.push("debby".to_string());
            }
        }
    }
    if !has_adit_row {
        open_slots.push("adit".to_string());
    }
    if !has_debby_row {
        open_slots.push("debby".to_string());
    }

    Ok(RegistrationStatusDto {
        registration_open: !open_slots.is_empty(),
        open_slots,
    })
}

/// Invite-only registration strictly limited to 2 private slots (Adit & Debby).
pub async fn register_private_user(
    db: &DatabaseConnection,
    input: RegisterPrivateInput,
) -> Result<(UserProfile, String), ApiError> {
    if input.invite_code.trim() != expected_invite_code().trim() {
        return Err(ApiError::forbidden(
            "Kode undangan tidak valid. ARAS hanya dapat diakses oleh Adit dan Debby.",
        ));
    }

    let slot = input.slot.trim().to_lowercase();
    let (target_id, default_nick, default_major) = match slot.as_str() {
        "adit" => ("usr-adit-0001", "Adit", "S-1 Teknik Informatika"),
        "debby" => ("usr-partner-0002", "Debby", "S-1 Informatika"),
        _ => {
            return Err(ApiError::bad_request(
                "Slot pendaftaran hanya tersedia untuk 'adit' atau 'debby'.",
            ));
        }
    };

    let email = input.email.trim().to_lowercase();
    if !email.contains('@') || email.len() < 5 || email.ends_with("@ruangsiap.local") {
        return Err(ApiError::bad_request(
            "Masukkan alamat email pribadi yang valid (bukan email placeholder lokal).",
        ));
    }
    if input.password.len() < 8 {
        return Err(ApiError::bad_request(
            "Kata sandi minimal 8 karakter agar akun aman di akses publik.",
        ));
    }

    // Check slot is still unclaimed (placeholder email or not yet created)
    let existing_slot = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT email FROM users WHERE id = ?",
            vec![Value::from(target_id.to_string())],
        ))
        .await?;

    if let Some(row) = &existing_slot {
        let cur_email: String = row.try_get("", "email")?;
        if !cur_email.ends_with("@ruangsiap.local") {
            return Err(ApiError::forbidden(
                "Slot akun ini sudah didaftarkan. Gunakan halaman Masuk atau hubungi pemilik.",
            ));
        }
    }

    // Ensure email not already used by the other slot
    let dup = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT id FROM users WHERE lower(email) = ? AND id != ?",
            vec![Value::from(email.clone()), Value::from(target_id.to_string())],
        ))
        .await?;
    if dup.is_some() {
        return Err(ApiError::bad_request(
            "Email tersebut sudah digunakan oleh akun lain.",
        ));
    }

    let pw_hash = loco_rs::hash::hash_password(&input.password)
        .map_err(|e| ApiError::internal(format!("Gagal mengamankan kata sandi: {e}")))?;
    let nickname = input
        .nickname
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(default_nick)
        .to_string();
    let major = input
        .exact_major_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(default_major)
        .to_string();
    let now = Utc::now().to_rfc3339();

    if existing_slot.is_some() {
        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "UPDATE users SET email = ?, password_hash = ?, nickname = ?, exact_major_name = ?, updated_at = ? WHERE id = ?",
            vec![
                Value::from(email),
                Value::from(pw_hash),
                Value::from(nickname),
                Value::from(major),
                Value::from(now.clone()),
                Value::from(target_id.to_string()),
            ],
        ))
        .await?;
    } else {
        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO users (id, email, password_hash, nickname, education_level, exact_major_name, need_category, target_exam_date, created_at, updated_at)
             VALUES (?, ?, ?, ?, 'S-1', ?, 'umum', '2027-02-02', ?, ?)",
            vec![
                Value::from(target_id.to_string()),
                Value::from(email),
                Value::from(pw_hash),
                Value::from(nickname),
                Value::from(major),
                Value::from(now.clone()),
                Value::from(now.clone()),
            ],
        ))
        .await?;
    }

    // Create fresh session token
    let raw_token = format!("{}-{}", Uuid::new_v4(), Uuid::new_v4());
    let token_hash = hash_session_token(&raw_token);
    let expires_at = (Utc::now() + Duration::days(SESSION_TTL_DAYS)).to_rfc3339();
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "INSERT INTO sessions (token_hash, user_id, expires_at, created_at) VALUES (?, ?, ?, ?)",
        vec![
            Value::from(token_hash),
            Value::from(target_id.to_string()),
            Value::from(expires_at),
            Value::from(now),
        ],
    ))
    .await?;

    let profile = load_user_by_token(db, &raw_token)
        .await?
        .ok_or_else(|| ApiError::internal("Gagal memuat profil setelah pendaftaran."))?;

    Ok((profile, raw_token))
}

#[derive(Debug, Deserialize)]
pub struct UpdateProfileInput {
    pub nickname: Option<String>,
    pub education_level: Option<String>,
    pub exact_major_name: Option<String>,
    pub need_category: Option<String>,
    pub target_agency_codes: Option<Vec<String>>,
    pub preferred_locations: Option<Vec<String>>,
    pub target_exam_date: Option<String>,
    pub accessibility_extra_time: Option<bool>,
}

pub async fn update_user_profile(
    db: &DatabaseConnection,
    user_id: &str,
    input: UpdateProfileInput,
) -> Result<UserProfile, ApiError> {
    let existing = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT id, email, nickname, education_level, exact_major_name, need_category, target_agency_codes, preferred_locations, target_exam_date, accessibility_extra_time FROM users WHERE id = ?",
            vec![Value::from(user_id.to_string())],
        ))
        .await?
        .ok_or_else(|| ApiError::not_found("Profil pengguna tidak ditemukan."))?;

    let mut current = parse_user_row(&existing)?;

    if let Some(nick) = input.nickname {
        let trimmed = nick.trim();
        if trimmed.is_empty() || trimmed.len() > 60 {
            return Err(ApiError::bad_request(
                "Nama panggilan wajib 1 sampai 60 karakter.",
            ));
        }
        current.nickname = trimmed.to_string();
    }
    if let Some(level) = input.education_level {
        if !matches!(level.as_str(), "D-III" | "D-IV" | "S-1" | "S-2") {
            return Err(ApiError::bad_request(
                "Jenjang pendidikan harus salah satu dari D-III, D-IV, S-1, atau S-2.",
            ));
        }
        current.education_level = level;
    }
    if let Some(major) = input.exact_major_name {
        current.exact_major_name = major.trim().to_string();
    }
    if let Some(cat) = input.need_category {
        if !matches!(
            cat.as_str(),
            "umum" | "cumlaude" | "disabilitas" | "papua" | "diaspora"
        ) {
            return Err(ApiError::bad_request("Kategori kebutuhan tidak valid."));
        }
        current.need_category = cat;
    }
    if let Some(agencies) = input.target_agency_codes {
        current.target_agency_codes = agencies;
    }
    if let Some(locs) = input.preferred_locations {
        current.preferred_locations = locs;
    }
    if let Some(dt) = input.target_exam_date {
        let trimmed = dt.trim();
        current.target_exam_date = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        };
    }
    if let Some(extra) = input.accessibility_extra_time {
        current.accessibility_extra_time = extra;
    }

    let now = Utc::now().to_rfc3339();
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "UPDATE users SET nickname = ?, education_level = ?, exact_major_name = ?, need_category = ?, target_agency_codes = ?, preferred_locations = ?, target_exam_date = ?, accessibility_extra_time = ?, updated_at = ? WHERE id = ?",
        vec![
            Value::from(current.nickname.clone()),
            Value::from(current.education_level.clone()),
            Value::from(current.exact_major_name.clone()),
            Value::from(current.need_category.clone()),
            Value::from(serde_json::to_string(&current.target_agency_codes).unwrap_or_else(|_| "[]".into())),
            Value::from(serde_json::to_string(&current.preferred_locations).unwrap_or_else(|_| "[]".into())),
            match &current.target_exam_date {
                Some(v) => Value::from(v.clone()),
                None => Value::String(None),
            },
            Value::from(if current.accessibility_extra_time { 1i32 } else { 0i32 }),
            Value::from(now),
            Value::from(current.id.clone()),
        ],
    ))
    .await?;

    Ok(current)
}

fn parse_user_row(row: &sea_orm::QueryResult) -> Result<UserProfile, DbErr> {
    let target_agencies_raw: String = row.try_get("", "target_agency_codes")?;
    let preferred_locs_raw: String = row.try_get("", "preferred_locations")?;
    let extra_int: i32 = row.try_get("", "accessibility_extra_time")?;

    Ok(UserProfile {
        id: row.try_get("", "id")?,
        email: row.try_get("", "email")?,
        nickname: row.try_get("", "nickname")?,
        education_level: row.try_get("", "education_level")?,
        exact_major_name: row.try_get("", "exact_major_name")?,
        need_category: row.try_get("", "need_category")?,
        target_agency_codes: serde_json::from_str(&target_agencies_raw).unwrap_or_default(),
        preferred_locations: serde_json::from_str(&preferred_locs_raw).unwrap_or_default(),
        target_exam_date: row.try_get("", "target_exam_date")?,
        accessibility_extra_time: extra_int != 0,
    })
}

impl FromRequestParts<AppContext> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppContext,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar
            .get(SESSION_COOKIE_NAME)
            .map(|c| c.value().to_string())
            .ok_or_else(|| {
                ApiError::unauthorized("Sesi masuk tidak ditemukan. Silakan masuk terlebih dahulu.")
            })?;

        let user = load_user_by_token(&state.db, &token)
            .await?
            .ok_or_else(|| {
                ApiError::unauthorized("Sesi masuk telah kedaluwarsa. Silakan masuk kembali.")
            })?;

        Ok(AuthUser(user))
    }
}

pub struct SeedAccountSpec {
    pub id: &'static str,
    pub email: String,
    pub password: String,
    pub nickname: String,
    pub education_level: String,
    pub exact_major_name: String,
}

pub const DEFAULT_CHECKLIST_ITEMS: &[(&str, &str, &str)] = &[
    (
        "sscasn-account",
        "Buat/verifikasi akun SSCASN BKN (mandiri di sscasn.bkn.go.id, tanpa simpan NIK di Ruang Siap)",
        "SSCASN",
    ),
    (
        "exact-major-check",
        "Cocokkan nama program studi persis pada ijazah & transkrip dengan lampiran resmi instansi tujuan",
        "Kualifikasi",
    ),
    (
        "surat-gabungan",
        "Siapkan 1 dokumen gabungan Surat Lamaran & Surat Pernyataan dari SSCASN + meterai tempel/e-meterai Rp10.000",
        "Administrasi",
    ),
    (
        "transkrip-akreditasi",
        "Siapkan pindai berwarna transkrip nilai asli + bukti akreditasi PT & prodi saat tanggal kelulusan",
        "Administrasi",
    ),
    (
        "ijazah-asli-check",
        "Pastikan ijazah asli sudah terbit (SKL/ijazah sementara tidak berlaku pada BGN dan instansi tertentu)",
        "Administrasi",
    ),
    (
        "syarat-khusus-eng",
        "Cek kebutuhan sertifikat Bahasa Inggris (wajib bila melamar Kejaksaan RI >=450 atau Kemlu >=475)",
        "Syarat Khusus",
    ),
    (
        "syarat-khusus-kesehatan",
        "Cek kebutuhan Surat Keterangan Dokter tinggi/berat/BMI (wajib bila melamar Kejaksaan RI)",
        "Syarat Khusus",
    ),
    (
        "final-submit-early",
        "Finalisasi pendaftaran di SSCASN sebelum H-2 (maksimal 19 Desember 2026) guna menghindari kepadatan server",
        "Tenggat",
    ),
];

pub async fn seed_private_users(db: &DatabaseConnection) -> Result<usize, loco_rs::Error> {
    let specs = vec![
        SeedAccountSpec {
            id: "usr-adit-0001",
            email: std::env::var("SEED_ADIT_EMAIL")
                .unwrap_or_else(|_| "adit@ruangsiap.local".into()),
            password: std::env::var("SEED_ADIT_PASSWORD")
                .unwrap_or_else(|_| "ruangsiap-adit-2026".into()),
            nickname: std::env::var("SEED_ADIT_NICKNAME").unwrap_or_else(|_| "Adit".into()),
            education_level: std::env::var("SEED_ADIT_LEVEL").unwrap_or_else(|_| "S-1".into()),
            exact_major_name: std::env::var("SEED_ADIT_MAJOR")
                .unwrap_or_else(|_| "S-1 Teknik Informatika".into()),
        },
        SeedAccountSpec {
            id: "usr-partner-0002",
            email: std::env::var("SEED_PARTNER_EMAIL")
                .unwrap_or_else(|_| "pasangan@ruangsiap.local".into()),
            password: std::env::var("SEED_PARTNER_PASSWORD")
                .unwrap_or_else(|_| "ruangsiap-pasangan-2026".into()),
            nickname: std::env::var("SEED_PARTNER_NICKNAME").unwrap_or_else(|_| "Debby".into()),
            education_level: std::env::var("SEED_PARTNER_LEVEL").unwrap_or_else(|_| "S-1".into()),
            exact_major_name: std::env::var("SEED_PARTNER_MAJOR")
                .unwrap_or_else(|_| "S-1 Informatika".into()),
        },
    ];

    let now = Utc::now().to_rfc3339();
    let mut created_or_kept = 0usize;

    for spec in specs {
        let existing = db
            .query_one_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "SELECT id FROM users WHERE id = ? OR lower(email) = ?",
                vec![
                    Value::from(spec.id.to_string()),
                    Value::from(spec.email.to_lowercase()),
                ],
            ))
            .await?;

        let user_id = if let Some(row) = existing {
            row.try_get::<String>("", "id")?
        } else {
            let pw_hash = hash::hash_password(&spec.password)?;
            db.execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "INSERT INTO users (id, email, password_hash, nickname, education_level, exact_major_name, need_category, target_agency_codes, preferred_locations, target_exam_date, accessibility_extra_time, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, 'umum', '[]', '[]', '2027-02-02', 0, ?, ?)",
                vec![
                    Value::from(spec.id.to_string()),
                    Value::from(spec.email.to_lowercase()),
                    Value::from(pw_hash),
                    Value::from(spec.nickname),
                    Value::from(spec.education_level),
                    Value::from(spec.exact_major_name),
                    Value::from(now.clone()),
                    Value::from(now.clone()),
                ],
            ))
            .await?;
            spec.id.to_string()
        };

        // Ensure default checklist items exist for this user (idempotent)
        for (item_key, label, category) in DEFAULT_CHECKLIST_ITEMS {
            db.execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "INSERT OR IGNORE INTO checklist_items (id, user_id, item_key, label, category, is_checked, updated_at)
                 VALUES (?, ?, ?, ?, ?, 0, ?)",
                vec![
                    Value::from(format!("chk-{user_id}-{item_key}")),
                    Value::from(user_id.clone()),
                    Value::from((*item_key).to_string()),
                    Value::from((*label).to_string()),
                    Value::from((*category).to_string()),
                    Value::from(now.clone()),
                ],
            ))
            .await?;
        }

        created_or_kept += 1;
    }

    Ok(created_or_kept)
}
