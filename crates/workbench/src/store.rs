use sea_orm::{ConnectionTrait, DbErr, Schema, sea_query::Index};
use sea_orm_migration::prelude::*;

macro_rules! entity {
    ($module:ident, $table:literal, $($field:ident: $type:ty),+ $(,)?) => {
        pub mod $module {
            use sea_orm::entity::prelude::*;
            use serde::Serialize;
            #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize)]
            #[sea_orm(table_name = $table)]
            pub struct Model {
                #[sea_orm(primary_key)]
                pub id: i64,
                $(pub $field: $type,)+
            }
            #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
            pub enum Relation {}
            impl ActiveModelBehavior for ActiveModel {}
        }
    };
}

entity!(project, "projects", name: String, created_at: i64);
entity!(artifact, "artifacts", project_id: i64, name: String, sha256: String, bytes: i64);
entity!(run, "runs", project_id: i64, artifact_id: i64, state: String, created_at: i64,
        finished_at: Option<i64>, error: Option<String>, report_json: Option<String>);

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(InitialSchema)]
    }
}

struct InitialSchema;
impl MigrationName for InitialSchema {
    fn name(&self) -> &str {
        "m20261205_000001_workspace"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for InitialSchema {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        use sea_orm::TransactionTrait;
        let db = manager.get_connection().begin().await?;
        let backend = manager.get_database_backend();
        let schema = Schema::new(backend);
        db.execute(&schema.create_table_from_entity(project::Entity))
            .await?;
        db.execute_unprepared("CREATE TABLE artifacts (
            id INTEGER PRIMARY KEY AUTOINCREMENT, project_id INTEGER NOT NULL REFERENCES projects(id),
            name TEXT NOT NULL, sha256 TEXT NOT NULL, bytes INTEGER NOT NULL CHECK(bytes > 0),
            UNIQUE(project_id, sha256), UNIQUE(project_id, id)
        )").await?;
        db.execute_unprepared(
            "CREATE TABLE runs (
            id INTEGER PRIMARY KEY AUTOINCREMENT, project_id INTEGER NOT NULL,
            artifact_id INTEGER NOT NULL, state TEXT NOT NULL CHECK(state IN
                ('queued','running','completed','failed','cancelled','interrupted')),
            created_at INTEGER NOT NULL, finished_at INTEGER, error TEXT, report_json TEXT,
            FOREIGN KEY(project_id, artifact_id) REFERENCES artifacts(project_id, id)
        )",
        )
        .await?;
        db.execute(
            Index::create()
                .name("runs_project_id")
                .table(run::Entity)
                .col(run::Column::ProjectId),
        )
        .await?;
        db.commit().await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for statement in [
            "DROP TABLE runs",
            "DROP TABLE artifacts",
            "DROP TABLE projects",
        ] {
            manager
                .get_connection()
                .execute_unprepared(statement)
                .await?;
        }
        Ok(())
    }
}
