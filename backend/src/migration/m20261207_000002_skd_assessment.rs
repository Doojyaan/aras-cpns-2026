use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const SCHEMA_STATEMENTS: &[&str] = &[
    r#"
    CREATE TABLE IF NOT EXISTS question_packages (
        package_id TEXT PRIMARY KEY NOT NULL,
        title TEXT NOT NULL,
        ruleset_code TEXT NOT NULL,
        version TEXT NOT NULL DEFAULT '1.0.0',
        status TEXT NOT NULL DEFAULT 'published',
        review_json TEXT NOT NULL DEFAULT '{}',
        imported_at TEXT NOT NULL
    );
    "#,
    r#"
    CREATE TABLE IF NOT EXISTS content_reviews (
        id TEXT PRIMARY KEY NOT NULL,
        package_id TEXT NOT NULL REFERENCES question_packages(package_id) ON DELETE CASCADE,
        reviewed_by TEXT NOT NULL,
        reviewed_at TEXT NOT NULL,
        notes TEXT NOT NULL DEFAULT '',
        status TEXT NOT NULL DEFAULT 'approved'
    );
    "#,
    r#"
    CREATE TABLE IF NOT EXISTS questions (
        id TEXT PRIMARY KEY NOT NULL,
        package_id TEXT NOT NULL REFERENCES question_packages(package_id) ON DELETE CASCADE,
        section TEXT NOT NULL,
        topic TEXT NOT NULL,
        subtopic TEXT NOT NULL DEFAULT '',
        difficulty TEXT NOT NULL DEFAULT 'sedang',
        is_diagnostic INTEGER NOT NULL DEFAULT 0,
        stem TEXT NOT NULL,
        figure_svg TEXT NULL,
        explanation TEXT NOT NULL,
        status TEXT NOT NULL DEFAULT 'published',
        sort_order INTEGER NOT NULL DEFAULT 0
    );
    "#,
    r#"CREATE INDEX IF NOT EXISTS idx_questions_pkg_sec ON questions(package_id, section, sort_order);"#,
    r#"
    CREATE TABLE IF NOT EXISTS question_options (
        question_id TEXT NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
        option_key TEXT NOT NULL,
        option_text TEXT NOT NULL,
        weight INTEGER NOT NULL,
        PRIMARY KEY (question_id, option_key)
    );
    "#,
    r#"
    CREATE TABLE IF NOT EXISTS attempts (
        id TEXT PRIMARY KEY NOT NULL,
        user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        package_id TEXT NOT NULL REFERENCES question_packages(package_id),
        mode TEXT NOT NULL,
        section TEXT NULL,
        topic TEXT NULL,
        ruleset_id TEXT NOT NULL,
        ruleset_code TEXT NOT NULL,
        ruleset_config_json TEXT NOT NULL,
        need_category TEXT NOT NULL DEFAULT 'umum',
        status TEXT NOT NULL DEFAULT 'active',
        finish_reason TEXT NULL,
        duration_seconds INTEGER NOT NULL,
        started_at TEXT NOT NULL,
        deadline_at TEXT NOT NULL,
        finished_at TEXT NULL,
        total_score INTEGER NULL,
        max_total INTEGER NULL,
        passed_all INTEGER NULL,
        result_json TEXT NULL
    );
    "#,
    r#"CREATE INDEX IF NOT EXISTS idx_attempts_user_status ON attempts(user_id, status, started_at);"#,
    r#"
    CREATE TABLE IF NOT EXISTS attempt_items (
        attempt_id TEXT NOT NULL REFERENCES attempts(id) ON DELETE CASCADE,
        position INTEGER NOT NULL,
        question_id TEXT NOT NULL REFERENCES questions(id),
        PRIMARY KEY (attempt_id, position)
    );
    "#,
    r#"
    CREATE TABLE IF NOT EXISTS attempt_answers (
        attempt_id TEXT NOT NULL REFERENCES attempts(id) ON DELETE CASCADE,
        position INTEGER NOT NULL,
        selected_key TEXT NULL,
        flagged INTEGER NOT NULL DEFAULT 0,
        answer_version INTEGER NOT NULL DEFAULT 0,
        saved_at TEXT NOT NULL,
        PRIMARY KEY (attempt_id, position)
    );
    "#,
    r#"
    CREATE TABLE IF NOT EXISTS question_bookmarks (
        user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        question_id TEXT NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
        note TEXT NOT NULL DEFAULT '',
        created_at TEXT NOT NULL,
        PRIMARY KEY (user_id, question_id)
    );
    "#,
    r#"CREATE INDEX IF NOT EXISTS idx_bookmarks_user ON question_bookmarks(user_id, created_at);"#,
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
            "question_bookmarks",
            "attempt_answers",
            "attempt_items",
            "attempts",
            "question_options",
            "questions",
            "content_reviews",
            "question_packages",
        ] {
            db.execute_unprepared(&format!("DROP TABLE IF EXISTS {tbl};"))
                .await?;
        }
        Ok(())
    }
}
