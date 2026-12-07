use std::path::PathBuf;

use async_trait::async_trait;
use loco_rs::{
    Error, Result,
    app::AppContext,
    task::{Task, TaskInfo, Vars},
};

use crate::services::{
    assessment::import_questions_dir,
    auth::seed_private_users,
    catalog::{import_data_dir, validate_data_dir},
};

pub fn resolve_data_dir(vars: &Vars) -> PathBuf {
    if let Ok(custom) = vars.cli_arg("dir") {
        return PathBuf::from(custom);
    }
    let parent_data = PathBuf::from("../data");
    if parent_data.exists() {
        parent_data
    } else {
        PathBuf::from("data")
    }
}

pub struct SeedUsers;

#[async_trait]
impl Task for SeedUsers {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "seed_users".to_string(),
            detail: "Buat atau pastikan 2 akun privat (Adit & Pasangan) beserta checklist awal SSCASN".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &Vars) -> Result<()> {
        let count = seed_private_users(&ctx.db).await?;
        println!("seed_users selesai: {count} akun privat siap digunakan.");
        Ok(())
    }
}

pub struct ValidateData;

#[async_trait]
impl Task for ValidateData {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "validate_data".to_string(),
            detail: "Validasi skema dan integritas data/sources.json, data/formations.csv, dan data/schedules.json".to_string(),
        }
    }

    async fn run(&self, _ctx: &AppContext, vars: &Vars) -> Result<()> {
        let dir = resolve_data_dir(vars);
        let ds = validate_data_dir(&dir).map_err(Error::Message)?;
        println!(
            "validate_data LULUS ({}): {} sumber, {} formasi, {} jadwal.",
            dir.display(),
            ds.sources.sources.len(),
            ds.formations.len(),
            ds.schedules.events.len()
        );
        Ok(())
    }
}

pub struct ImportData;

#[async_trait]
impl Task for ImportData {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "import_data".to_string(),
            detail: "Impor idempoten sumber resmi, formasi terverifikasi, jadwal, dan ruleset ke basis data".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &Vars) -> Result<()> {
        let dir = resolve_data_dir(vars);
        let report = import_data_dir(&ctx.db, &dir)
            .await
            .map_err(Error::Message)?;
        println!(
            "import_data SELESAI: {} sumber, {} instansi, {} formasi, {} kualifikasi, {} jadwal, {} ruleset.",
            report.sources_upserted,
            report.agencies_upserted,
            report.formations_upserted,
            report.qualifications_upserted,
            report.schedules_upserted,
            report.rulesets_upserted
        );
        Ok(())
    }
}

pub struct ImportQuestions;

#[async_trait]
impl Task for ImportQuestions {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "import_questions".to_string(),
            detail: "Validasi skema ketat dan impor idempoten bank soal SKD dari data/questions".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &Vars) -> Result<()> {
        let dir = resolve_data_dir(vars).join("questions");
        let report = import_questions_dir(&ctx.db, &dir)
            .await
            .map_err(Error::Message)?;
        println!(
            "import_questions SELESAI: {} paket, {} soal, {} opsi.",
            report.packages_upserted, report.questions_upserted, report.options_upserted
        );
        Ok(())
    }
}
