use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const SCHEMA_STATEMENTS: &[&str] = &[
    r#"
    CREATE TABLE IF NOT EXISTS users (
        id TEXT PRIMARY KEY NOT NULL,
        email TEXT NOT NULL UNIQUE,
        password_hash TEXT NOT NULL,
        nickname TEXT NOT NULL,
        education_level TEXT NOT NULL DEFAULT 'S-1',
        exact_major_name TEXT NOT NULL DEFAULT '',
        need_category TEXT NOT NULL DEFAULT 'umum',
        target_agency_codes TEXT NOT NULL DEFAULT '[]',
        preferred_locations TEXT NOT NULL DEFAULT '[]',
        target_exam_date TEXT NULL,
        accessibility_extra_time INTEGER NOT NULL DEFAULT 0,
        created_at TEXT NOT NULL,
        updated_at TEXT NOT NULL
    );
    "#,
    r#"
    CREATE TABLE IF NOT EXISTS sessions (
        token_hash TEXT PRIMARY KEY NOT NULL,
        user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        expires_at TEXT NOT NULL,
        created_at TEXT NOT NULL
    );
    "#,
    r#"CREATE INDEX IF NOT EXISTS idx_sessions_user ON sessions(user_id, expires_at);"#,
    r#"
    CREATE TABLE IF NOT EXISTS sources (
        source_id TEXT PRIMARY KEY NOT NULL,
        url TEXT NOT NULL,
        portal_url TEXT NULL,
        issuer TEXT NOT NULL,
        doc_number TEXT NOT NULL,
        title TEXT NOT NULL,
        published_date TEXT NULL,
        checked_at TEXT NOT NULL,
        scope TEXT NOT NULL,
        reference_pages TEXT NOT NULL DEFAULT '',
        status TEXT NOT NULL,
        version TEXT NOT NULL DEFAULT '1.0',
        supersedes_source_id TEXT NULL,
        notes TEXT NULL
    );
    "#,
    r#"
    CREATE TABLE IF NOT EXISTS agencies (
        code TEXT PRIMARY KEY NOT NULL,
        name TEXT NOT NULL,
        portal_url TEXT NOT NULL DEFAULT '',
        sscasn_registered INTEGER NOT NULL DEFAULT 1
    );
    "#,
    r#"
    CREATE TABLE IF NOT EXISTS formations (
        id TEXT PRIMARY KEY NOT NULL,
        fiscal_year INTEGER NOT NULL,
        agency_code TEXT NOT NULL REFERENCES agencies(code),
        job_title TEXT NOT NULL,
        formation_code TEXT NOT NULL DEFAULT '',
        education_level TEXT NOT NULL,
        raw_qualifications TEXT NOT NULL,
        match_s1_informatika TEXT NOT NULL,
        match_s1_teknik_informatika TEXT NOT NULL,
        need_category TEXT NOT NULL,
        quota_total INTEGER NOT NULL,
        quota_umum INTEGER NULL,
        quota_cumlaude INTEGER NULL,
        quota_disabilitas INTEGER NULL,
        quota_papua INTEGER NULL,
        placement_unit TEXT NOT NULL,
        placement_location TEXT NOT NULL,
        registration_open_date TEXT NOT NULL,
        registration_close_date TEXT NOT NULL,
        registration_close_time_wib TEXT NULL,
        min_gpa REAL NULL,
        accreditation_req TEXT NOT NULL DEFAULT '',
        english_req TEXT NOT NULL DEFAULT '',
        skb_format TEXT NOT NULL DEFAULT '',
        special_requirements TEXT NOT NULL DEFAULT '',
        source_id TEXT NOT NULL REFERENCES sources(source_id),
        source_url TEXT NOT NULL,
        source_ref TEXT NOT NULL,
        lifecycle_status TEXT NOT NULL DEFAULT 'published',
        verification_status TEXT NOT NULL DEFAULT 'terverifikasi',
        checked_at TEXT NOT NULL
    );
    "#,
    r#"CREATE INDEX IF NOT EXISTS idx_formations_agency ON formations(agency_code, lifecycle_status);"#,
    r#"
    CREATE TABLE IF NOT EXISTS qualifications (
        id TEXT PRIMARY KEY NOT NULL,
        formation_id TEXT NOT NULL REFERENCES formations(id) ON DELETE CASCADE,
        raw_label TEXT NOT NULL,
        normalized_label TEXT NOT NULL,
        education_level TEXT NOT NULL,
        match_type TEXT NOT NULL,
        scope_agency_code TEXT NULL,
        evidence_source_id TEXT NOT NULL REFERENCES sources(source_id)
    );
    "#,
    r#"CREATE INDEX IF NOT EXISTS idx_qualifications_norm ON qualifications(normalized_label, education_level);"#,
    r#"CREATE INDEX IF NOT EXISTS idx_qualifications_form ON qualifications(formation_id);"#,
    r#"
    CREATE TABLE IF NOT EXISTS schedule_events (
        event_id TEXT PRIMARY KEY NOT NULL,
        fiscal_year INTEGER NOT NULL,
        calendar_year_label TEXT NOT NULL,
        agency_code TEXT NULL,
        stage_name TEXT NOT NULL,
        start_date TEXT NOT NULL,
        end_date TEXT NOT NULL,
        close_time_wib TEXT NULL,
        time_precision TEXT NOT NULL DEFAULT 'date_only',
        source_id TEXT NOT NULL REFERENCES sources(source_id),
        status TEXT NOT NULL DEFAULT 'terverifikasi',
        notes TEXT NOT NULL DEFAULT '',
        checked_at TEXT NOT NULL
    );
    "#,
    r#"
    CREATE TABLE IF NOT EXISTS rulesets (
        id TEXT PRIMARY KEY NOT NULL,
        code TEXT NOT NULL UNIQUE,
        name TEXT NOT NULL,
        exam_kind TEXT NOT NULL,
        fiscal_year INTEGER NOT NULL,
        version TEXT NOT NULL,
        duration_minutes INTEGER NOT NULL,
        accessibility_duration_minutes INTEGER NOT NULL,
        config_json TEXT NOT NULL,
        source_id TEXT NOT NULL REFERENCES sources(source_id),
        is_active INTEGER NOT NULL DEFAULT 1
    );
    "#,
    r#"
    CREATE TABLE IF NOT EXISTS shortlists (
        id TEXT PRIMARY KEY NOT NULL,
        user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        formation_id TEXT NOT NULL REFERENCES formations(id) ON DELETE CASCADE,
        personal_notes TEXT NOT NULL DEFAULT '',
        priority_rank INTEGER NULL,
        created_at TEXT NOT NULL,
        UNIQUE(user_id, formation_id)
    );
    "#,
    r#"CREATE INDEX IF NOT EXISTS idx_shortlists_user ON shortlists(user_id);"#,
    r#"
    CREATE TABLE IF NOT EXISTS checklist_items (
        id TEXT PRIMARY KEY NOT NULL,
        user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        item_key TEXT NOT NULL,
        label TEXT NOT NULL,
        category TEXT NOT NULL,
        is_checked INTEGER NOT NULL DEFAULT 0,
        updated_at TEXT NOT NULL,
        UNIQUE(user_id, item_key)
    );
    "#,
    r#"CREATE INDEX IF NOT EXISTS idx_checklist_user ON checklist_items(user_id);"#,
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        for stmt in SCHEMA_STATEMENTS {
            db.execute_unprepared(stmt).await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        for tbl in [
            "checklist_items",
            "shortlists",
            "rulesets",
            "schedule_events",
            "qualifications",
            "formations",
            "agencies",
            "sources",
            "sessions",
            "users",
        ] {
            db.execute_unprepared(&format!("DROP TABLE IF EXISTS {tbl};"))
                .await?;
        }
        Ok(())
    }
}
