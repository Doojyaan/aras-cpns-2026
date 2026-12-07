use std::path::{Path, PathBuf};

use async_trait::async_trait;
use axum::Router as AxumRouter;
use loco_rs::{
    Result,
    app::{AppContext, Hooks},
    bgworker::Queue,
    boot::{BootResult, StartMode, create_app},
    config::Config,
    controller::AppRoutes,
    environment::Environment,
    task::Tasks,
};
use sea_orm::{ConnectionTrait, DatabaseBackend, Statement};
use tower_http::services::{ServeDir, ServeFile};

use crate::{
    controllers,
    migration::Migrator,
    services::{
        assessment::import_questions_dir,
        auth::seed_private_users,
        catalog::import_data_dir,
    },
    tasks,
};

pub struct App;

#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        "ruang-siap-cpns-2026"
    }

    fn app_version() -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self, Migrator>(mode, environment, config).await
    }

    async fn after_context(ctx: AppContext) -> Result<AppContext> {
        let _ = ctx
            .db
            .execute_unprepared("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")
            .await;
        Ok(ctx)
    }

    async fn before_run(ctx: &AppContext) -> Result<()> {
        // Ensure 2 private users and official dataset are ready on first local boot (idempotent)
        let user_cnt = ctx
            .db
            .query_one_raw(Statement::from_string(
                DatabaseBackend::Sqlite,
                "SELECT COUNT(*) AS cnt FROM users".to_string(),
            ))
            .await?
            .and_then(|r| r.try_get::<i64>("", "cnt").ok())
            .unwrap_or(0);
        if user_cnt == 0 {
            let _ = seed_private_users(&ctx.db).await?;
        }

        let data_dir = if PathBuf::from("../data").exists() {
            PathBuf::from("../data")
        } else {
            PathBuf::from("data")
        };

        let form_cnt = ctx
            .db
            .query_one_raw(Statement::from_string(
                DatabaseBackend::Sqlite,
                "SELECT COUNT(*) AS cnt FROM formations".to_string(),
            ))
            .await?
            .and_then(|r| r.try_get::<i64>("", "cnt").ok())
            .unwrap_or(0);
        if form_cnt == 0 && data_dir.join("sources.json").exists() {
            import_data_dir(&ctx.db, &data_dir)
                .await
                .map_err(loco_rs::Error::Message)?;
        }

        let q_cnt = ctx
            .db
            .query_one_raw(Statement::from_string(
                DatabaseBackend::Sqlite,
                "SELECT COUNT(*) AS cnt FROM questions".to_string(),
            ))
            .await?
            .and_then(|r| r.try_get::<i64>("", "cnt").ok())
            .unwrap_or(0);
        if q_cnt == 0 && data_dir.join("questions").exists() {
            let _ = import_questions_dir(&ctx.db, &data_dir.join("questions")).await;
        }
        Ok(())
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::empty()
            .add_route(controllers::auth::routes())
            .add_route(controllers::catalog::routes())
            .add_route(controllers::assessment::routes())
            .add_route(controllers::planning::routes())
    }

    async fn after_routes(router: AxumRouter, _ctx: &AppContext) -> Result<AxumRouter> {
        let dist_dir = if PathBuf::from("../frontend/dist").exists() {
            PathBuf::from("../frontend/dist")
        } else {
            PathBuf::from("frontend/dist")
        };
        if dist_dir.exists() {
            let index_file = dist_dir.join("index.html");
            let serve_spa = ServeDir::new(&dist_dir).not_found_service(ServeFile::new(index_file));
            return Ok(router.fallback_service(serve_spa));
        }
        Ok(router)
    }

    async fn connect_workers(_ctx: &AppContext, _queue: &Queue) -> Result<()> {
        Ok(())
    }

    fn register_tasks(tasks: &mut Tasks) {
        tasks.register(tasks::SeedUsers);
        tasks.register(tasks::ValidateData);
        tasks.register(tasks::ImportData);
        tasks.register(tasks::ImportQuestions);
    }

    async fn truncate(_ctx: &AppContext) -> Result<()> {
        Ok(())
    }

    async fn seed(ctx: &AppContext, _base: &Path) -> Result<()> {
        seed_private_users(&ctx.db).await?;
        Ok(())
    }
}
