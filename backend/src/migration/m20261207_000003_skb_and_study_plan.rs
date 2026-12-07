use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const SCHEMA_STATEMENTS: &[&str] = &[
    r#"ALTER TABLE question_packages ADD COLUMN exam_kind TEXT NOT NULL DEFAULT 'skd_cat';"#,
    r#"ALTER TABLE question_packages ADD COLUMN content_label TEXT NOT NULL DEFAULT 'Resmi 674/2026';"#,
    r#"ALTER TABLE question_packages ADD COLUMN linked_roles_json TEXT NOT NULL DEFAULT '[]';"#,
    r#"
    CREATE TABLE IF NOT EXISTS study_plans (
        user_id TEXT PRIMARY KEY NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        weekly_target_sessions INTEGER NOT NULL DEFAULT 4,
        weekly_target_questions INTEGER NOT NULL DEFAULT 150,
        focus_topics_json TEXT NOT NULL DEFAULT '["Penalaran Induktif","Penalaran Matriks","Adaptasi terhadap Perkembangan TIK"]',
        notes TEXT NOT NULL DEFAULT '',
        updated_at TEXT NOT NULL
    );
    "#,
    r#"
    CREATE TABLE IF NOT EXISTS partner_consents (
        user_id TEXT PRIMARY KEY NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        share_progress INTEGER NOT NULL DEFAULT 0,
        updated_at TEXT NOT NULL
    );
    "#,
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        for stmt in SCHEMA_STATEMENTS {
            // Ignore duplicate column error if re-run on already altered table
            if let Err(err) = db.execute_unprepared(stmt).await {
                let msg = err.to_string().to_lowercase();
                if !msg.contains("duplicate column") && !msg.contains("already exists") {
                    return Err(err);
                }
            }
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        for tbl in ["partner_consents", "study_plans"] {
            db.execute_unprepared(&format!("DROP TABLE IF EXISTS {tbl};"))
                .await?;
        }
        Ok(())
    }
}
