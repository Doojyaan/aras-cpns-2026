use loco_rs::cli;
use ruang_siap_backend::{app::App, migration::Migrator};

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    let _ = dotenvy::from_path("../.env");
    let _ = dotenvy::dotenv();
    cli::main::<App, Migrator>().await
}
