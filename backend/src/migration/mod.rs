pub use sea_orm_migration::prelude::*;

mod m20261207_000001_init_schema;
mod m20261207_000002_skd_assessment;
mod m20261207_000003_skb_and_study_plan;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261207_000001_init_schema::Migration),
            Box::new(m20261207_000002_skd_assessment::Migration),
            Box::new(m20261207_000003_skb_and_study_plan::Migration),
        ]
    }
}
