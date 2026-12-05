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
entity!(sample, "samples", project_id: i64, label: String, organism: String, notes: String, created_at: i64);
entity!(reference, "references", project_id: i64, assembly: String, accession: String, name: String,
        path: String, index_path: Option<String>, sha256: String, bytes: i64, contig_manifest_json: String, created_at: i64);
entity!(project_file, "project_files", project_id: i64, sample_id: Option<i64>, kind: String, name: String,
        path: String, index_path: Option<String>, sha256: String, bytes: i64, reference_id: Option<i64>,
        assembly_declared: Option<String>, metadata_json: String, created_at: i64);
entity!(workflow_run, "workflow_runs", project_id: i64, workflow_kind: String, workflow_version: String,
        state: String, params_json: String, progress_current: i64, progress_total: i64, stage_label: String,
        created_at: i64, finished_at: Option<i64>, error: Option<String>, result_json: Option<String>,
        logs_json: String);
entity!(chat_message, "chat_messages", project_id: i64, run_id: Option<i64>, role: String, content: String,
        evidence_json: String, model: String, digest: String, status: String, created_at: i64);
entity!(audit_event, "audit_events", project_id: Option<i64>, event_type: String, occurred_at: i64,
        details_redacted: String);
entity!(germplasm_accession, "germplasm_accessions", project_id: i64, accession_code: String,
        name: String, species: String, ploidy: i64, origin: String, breeding_program: String,
        catalog_source: String, metadata_json: String, created_at: i64);
entity!(breeding_trial, "breeding_trials", project_id: i64, trial_code: String, name: String,
        species: String, location: String, season: String, environment_label: String,
        altitude_m: Option<String>, temp_c: Option<String>, rainfall_mm: Option<String>,
        soil_type: String, design_type: String, miappe_json: String, created_at: i64);
entity!(phenotype_observation, "phenotype_observations", project_id: i64, trial_id: Option<i64>,
        accession_code: String, trial_code: String, environment_label: String, trait_name: String,
        value: Option<String>, unit: String, replicate: String, observation_type: String,
        provenance_note: String, created_at: i64);
entity!(pedigree_edge, "pedigree_edges", project_id: i64, child_code: String, sire_code: String,
        dam_code: String, species: String, sex: String, notes: String, created_at: i64);
entity!(trait_evidence, "trait_evidence", project_id: i64, species: String, assembly: String,
        locus: String, gene_or_qtl: String, trait_name: String, effect_summary: String,
        method: String, population: String, citation_url: String, limitations: String,
        created_at: i64);
entity!(pb_synthetic_scenario, "pb_synthetic_scenarios", project_id: i64, scenario_code: String,
        seed: i64, loci_count: i64, offspring_count: i64, expected_mean: String, expected_std: String,
        simulated_mean: String, simulated_std: String, summary_json: String, created_at: i64);
entity!(pb_model_card, "pb_model_cards", project_id: i64, trait_name: String, species: String,
        cv_mode: String, sample_count: i64, baseline_rmse: String, model_rmse: String,
        skill_score: String, bias: String, coverage_90: String, card_json: String, created_at: i64);
entity!(domain_event, "domain_events", project_id: i64, correlation_id: String,
        event_type: String, aggregate_id: String, payload_json: String, occurred_at: i64);
entity!(dataset_release, "dataset_releases", project_id: i64, name: String, version: String,
        accession: String, source_uri: String, license: String, sha256: String, size_bytes: i64,
        state: String, lock_json: String, created_at: i64);
entity!(dataset_file, "dataset_files", release_id: i64, project_id: i64,
        artifact_id: Option<i64>, relative_path: String, sha256: String, size_bytes: i64,
        cached_path: String, status: String, created_at: i64);
entity!(ortholog_group, "ortholog_groups", project_id: i64, group_code: String,
        source_tree_sha256: String, source_fasta_sha256: String, min_occupancy: i64,
        support_threshold: String, status: String, paralog_ambiguity_count: i64, created_at: i64);
entity!(ortholog_member, "ortholog_members", group_id: i64, project_id: i64,
        taxon: String, gene_id: String, sequence_sha256: String, bitscore: Option<String>,
        evalue: Option<String>, status: String, created_at: i64);
entity!(graph_edge, "graph_edges", project_id: i64, graph_name: String, source_node: String,
        target_node: String, distance: String, evidence_id: String, relation: String,
        source_sha256: String, created_at: i64);
entity!(evidence_snapshot, "evidence_snapshots", project_id: i64, source: String,
        query_key: String, content_json: String, content_hash: String, license: String,
        retrieved_at: i64);
entity!(workflow_checkpoint, "workflow_checkpoints", project_id: i64, dag_run_id: String,
        node_id: String, status: String, input_digest: String, output_json: String,
        output_digest: String, created_at: i64);

pub mod knowledge_entry {
    use sea_orm::entity::prelude::*;
    use serde::Serialize;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize)]
    #[sea_orm(table_name = "knowledge_entries")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub topic: String,
        pub title: String,
        pub text: String,
        pub source_url: String,
        pub review_status: String,
        pub source_checked_on: Option<String>,
        pub content_hash: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(InitialSchema),
            Box::new(FullWorkbenchSchema),
            Box::new(BreedingExpansionSchema),
            Box::new(PredictiveBreedingSchema),
            Box::new(DatasetHubSchema),
            Box::new(ComparativeSchema),
            Box::new(NetworksSchema),
            Box::new(McpEvidenceSchema),
            Box::new(WorkflowCheckpointSchema),
        ]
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

struct FullWorkbenchSchema;
impl MigrationName for FullWorkbenchSchema {
    fn name(&self) -> &str {
        "m20261205_000002_full_workbench"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for FullWorkbenchSchema {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        use sea_orm::TransactionTrait;
        let db = manager.get_connection().begin().await?;
        for statement in [
            "CREATE TABLE IF NOT EXISTS samples (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                label TEXT NOT NULL,
                organism TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL
            )",
            "CREATE INDEX IF NOT EXISTS samples_project_id ON samples(project_id)",
            "CREATE TABLE IF NOT EXISTS \"references\" (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                assembly TEXT NOT NULL,
                accession TEXT NOT NULL DEFAULT '',
                name TEXT NOT NULL,
                path TEXT NOT NULL,
                index_path TEXT,
                sha256 TEXT NOT NULL,
                bytes INTEGER NOT NULL CHECK(bytes > 0),
                contig_manifest_json TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                UNIQUE(project_id, sha256)
            )",
            "CREATE INDEX IF NOT EXISTS references_project_id ON \"references\"(project_id)",
            "CREATE TABLE IF NOT EXISTS project_files (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                sample_id INTEGER REFERENCES samples(id) ON DELETE SET NULL,
                kind TEXT NOT NULL,
                name TEXT NOT NULL,
                path TEXT NOT NULL,
                index_path TEXT,
                sha256 TEXT NOT NULL,
                bytes INTEGER NOT NULL CHECK(bytes > 0),
                reference_id INTEGER REFERENCES \"references\"(id) ON DELETE SET NULL,
                assembly_declared TEXT,
                metadata_json TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                UNIQUE(project_id, kind, sha256)
            )",
            "CREATE INDEX IF NOT EXISTS project_files_project_id ON project_files(project_id)",
            "CREATE TABLE IF NOT EXISTS workflow_runs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                workflow_kind TEXT NOT NULL,
                workflow_version TEXT NOT NULL,
                state TEXT NOT NULL CHECK(state IN ('queued','running','completed','failed','cancelled','interrupted')),
                params_json TEXT NOT NULL,
                progress_current INTEGER NOT NULL DEFAULT 0,
                progress_total INTEGER NOT NULL DEFAULT 0,
                stage_label TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL,
                finished_at INTEGER,
                error TEXT,
                result_json TEXT,
                logs_json TEXT NOT NULL DEFAULT '[]'
            )",
            "CREATE INDEX IF NOT EXISTS workflow_runs_project_state ON workflow_runs(project_id, state)",
            "CREATE TABLE IF NOT EXISTS chat_messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                run_id INTEGER,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                evidence_json TEXT NOT NULL DEFAULT '[]',
                model TEXT NOT NULL DEFAULT '',
                digest TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL
            )",
            "CREATE INDEX IF NOT EXISTS chat_messages_project_id ON chat_messages(project_id)",
            "CREATE TABLE IF NOT EXISTS audit_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER REFERENCES projects(id) ON DELETE SET NULL,
                event_type TEXT NOT NULL,
                occurred_at INTEGER NOT NULL,
                details_redacted TEXT NOT NULL
            )",
            "CREATE INDEX IF NOT EXISTS audit_events_occurred ON audit_events(occurred_at)",
            "CREATE TABLE IF NOT EXISTS knowledge_entries (
                id TEXT PRIMARY KEY,
                topic TEXT NOT NULL,
                title TEXT NOT NULL,
                text TEXT NOT NULL,
                source_url TEXT NOT NULL,
                review_status TEXT NOT NULL,
                source_checked_on TEXT,
                content_hash TEXT NOT NULL
            )",
        ] {
            db.execute_unprepared(statement).await?;
        }
        // Probe SQLite FTS5 support cleanly without failing migration if compiled without FTS5.
        let _ = db
            .execute_unprepared(
                "CREATE VIRTUAL TABLE IF NOT EXISTS knowledge_fts USING fts5(id UNINDEXED, topic, title, text)",
            )
            .await;
        db.commit().await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for statement in [
            "DROP TABLE IF EXISTS knowledge_fts",
            "DROP TABLE IF EXISTS knowledge_entries",
            "DROP TABLE IF EXISTS audit_events",
            "DROP TABLE IF EXISTS chat_messages",
            "DROP TABLE IF EXISTS workflow_runs",
            "DROP TABLE IF EXISTS project_files",
            "DROP TABLE IF EXISTS \"references\"",
            "DROP TABLE IF EXISTS samples",
        ] {
            manager
                .get_connection()
                .execute_unprepared(statement)
                .await?;
        }
        Ok(())
    }
}

struct BreedingExpansionSchema;
impl MigrationName for BreedingExpansionSchema {
    fn name(&self) -> &str {
        "m20261205_000003_breeding_expansion"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for BreedingExpansionSchema {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        use sea_orm::TransactionTrait;
        let db = manager.get_connection().begin().await?;
        for statement in [
            "CREATE TABLE IF NOT EXISTS germplasm_accessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                accession_code TEXT NOT NULL,
                name TEXT NOT NULL,
                species TEXT NOT NULL,
                ploidy INTEGER NOT NULL CHECK(ploidy >= 1),
                origin TEXT NOT NULL DEFAULT '',
                breeding_program TEXT NOT NULL DEFAULT '',
                catalog_source TEXT NOT NULL DEFAULT '',
                metadata_json TEXT NOT NULL DEFAULT '{}',
                created_at INTEGER NOT NULL,
                UNIQUE(project_id, accession_code)
            )",
            "CREATE INDEX IF NOT EXISTS germplasm_project_id ON germplasm_accessions(project_id)",
            "CREATE TABLE IF NOT EXISTS breeding_trials (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                trial_code TEXT NOT NULL,
                name TEXT NOT NULL,
                species TEXT NOT NULL,
                location TEXT NOT NULL DEFAULT '',
                season TEXT NOT NULL DEFAULT '',
                environment_label TEXT NOT NULL DEFAULT '',
                altitude_m TEXT,
                temp_c TEXT,
                rainfall_mm TEXT,
                soil_type TEXT NOT NULL DEFAULT '',
                design_type TEXT NOT NULL DEFAULT '',
                miappe_json TEXT NOT NULL DEFAULT '{}',
                created_at INTEGER NOT NULL,
                UNIQUE(project_id, trial_code)
            )",
            "CREATE INDEX IF NOT EXISTS trials_project_id ON breeding_trials(project_id)",
            "CREATE TABLE IF NOT EXISTS phenotype_observations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                trial_id INTEGER REFERENCES breeding_trials(id) ON DELETE SET NULL,
                accession_code TEXT NOT NULL,
                trial_code TEXT NOT NULL DEFAULT '',
                environment_label TEXT NOT NULL DEFAULT '',
                trait_name TEXT NOT NULL,
                value TEXT,
                unit TEXT NOT NULL DEFAULT '',
                replicate TEXT NOT NULL DEFAULT '1',
                observation_type TEXT NOT NULL CHECK(observation_type IN ('observed','inferred','simulated')),
                provenance_note TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL
            )",
            "CREATE INDEX IF NOT EXISTS pheno_project_trait ON phenotype_observations(project_id, trait_name)",
            "CREATE TABLE IF NOT EXISTS pedigree_edges (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                child_code TEXT NOT NULL,
                sire_code TEXT NOT NULL DEFAULT '',
                dam_code TEXT NOT NULL DEFAULT '',
                species TEXT NOT NULL DEFAULT '',
                sex TEXT NOT NULL DEFAULT 'unknown',
                notes TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL,
                UNIQUE(project_id, child_code)
            )",
            "CREATE INDEX IF NOT EXISTS pedigree_project_id ON pedigree_edges(project_id)",
            "CREATE TABLE IF NOT EXISTS trait_evidence (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                species TEXT NOT NULL,
                assembly TEXT NOT NULL DEFAULT '',
                locus TEXT NOT NULL DEFAULT '',
                gene_or_qtl TEXT NOT NULL,
                trait_name TEXT NOT NULL,
                effect_summary TEXT NOT NULL,
                method TEXT NOT NULL,
                population TEXT NOT NULL DEFAULT '',
                citation_url TEXT NOT NULL DEFAULT '',
                limitations TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL
            )",
            "CREATE INDEX IF NOT EXISTS trait_evidence_project_id ON trait_evidence(project_id)",
        ] {
            db.execute_unprepared(statement).await?;
        }
        db.commit().await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for statement in [
            "DROP TABLE IF EXISTS trait_evidence",
            "DROP TABLE IF EXISTS pedigree_edges",
            "DROP TABLE IF EXISTS phenotype_observations",
            "DROP TABLE IF EXISTS breeding_trials",
            "DROP TABLE IF EXISTS germplasm_accessions",
        ] {
            manager
                .get_connection()
                .execute_unprepared(statement)
                .await?;
        }
        Ok(())
    }
}

struct PredictiveBreedingSchema;
impl MigrationName for PredictiveBreedingSchema {
    fn name(&self) -> &str {
        "m20261205_000004_predictive_breeding"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for PredictiveBreedingSchema {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        use sea_orm::TransactionTrait;
        let db = manager.get_connection().begin().await?;
        for statement in [
            "CREATE TABLE IF NOT EXISTS pb_synthetic_scenarios (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                scenario_code TEXT NOT NULL,
                seed INTEGER NOT NULL,
                loci_count INTEGER NOT NULL CHECK(loci_count >= 1),
                offspring_count INTEGER NOT NULL CHECK(offspring_count >= 1),
                expected_mean TEXT NOT NULL,
                expected_std TEXT NOT NULL,
                simulated_mean TEXT NOT NULL,
                simulated_std TEXT NOT NULL,
                summary_json TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                UNIQUE(project_id, scenario_code)
            )",
            "CREATE INDEX IF NOT EXISTS pb_scenarios_project ON pb_synthetic_scenarios(project_id)",
            "CREATE TABLE IF NOT EXISTS pb_model_cards (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                trait_name TEXT NOT NULL,
                species TEXT NOT NULL,
                cv_mode TEXT NOT NULL,
                sample_count INTEGER NOT NULL CHECK(sample_count >= 1),
                baseline_rmse TEXT NOT NULL,
                model_rmse TEXT NOT NULL,
                skill_score TEXT NOT NULL,
                bias TEXT NOT NULL,
                coverage_90 TEXT NOT NULL,
                card_json TEXT NOT NULL,
                created_at INTEGER NOT NULL
            )",
            "CREATE INDEX IF NOT EXISTS pb_cards_project ON pb_model_cards(project_id)",
            "CREATE TABLE IF NOT EXISTS domain_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                correlation_id TEXT NOT NULL,
                event_type TEXT NOT NULL,
                aggregate_id TEXT NOT NULL,
                payload_json TEXT NOT NULL,
                occurred_at INTEGER NOT NULL
            )",
            "CREATE INDEX IF NOT EXISTS domain_events_project_time ON domain_events(project_id, occurred_at)",
        ] {
            db.execute_unprepared(statement).await?;
        }
        db.commit().await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for statement in [
            "DROP TABLE IF EXISTS domain_events",
            "DROP TABLE IF EXISTS pb_model_cards",
            "DROP TABLE IF EXISTS pb_synthetic_scenarios",
        ] {
            manager
                .get_connection()
                .execute_unprepared(statement)
                .await?;
        }
        Ok(())
    }
}

struct DatasetHubSchema;
impl MigrationName for DatasetHubSchema {
    fn name(&self) -> &str {
        "m20261205_000005_ag1_dataset_hub"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for DatasetHubSchema {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        use sea_orm::TransactionTrait;
        let db = manager.get_connection().begin().await?;
        for statement in [
            "CREATE TABLE IF NOT EXISTS dataset_releases (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                name TEXT NOT NULL,
                version TEXT NOT NULL,
                accession TEXT NOT NULL DEFAULT '',
                source_uri TEXT NOT NULL DEFAULT '',
                license TEXT NOT NULL DEFAULT '',
                sha256 TEXT NOT NULL,
                size_bytes INTEGER NOT NULL CHECK(size_bytes >= 0),
                state TEXT NOT NULL CHECK(state IN ('staged','verified','tampered','cancelled')),
                lock_json TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                UNIQUE(project_id, name, version, sha256)
            )",
            "CREATE INDEX IF NOT EXISTS dataset_releases_project_id ON dataset_releases(project_id)",
            "CREATE TABLE IF NOT EXISTS dataset_files (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                release_id INTEGER NOT NULL REFERENCES dataset_releases(id) ON DELETE CASCADE,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                artifact_id INTEGER REFERENCES artifacts(id) ON DELETE SET NULL,
                relative_path TEXT NOT NULL,
                sha256 TEXT NOT NULL,
                size_bytes INTEGER NOT NULL CHECK(size_bytes >= 0),
                cached_path TEXT NOT NULL,
                status TEXT NOT NULL CHECK(status IN ('verified','tampered','missing')),
                created_at INTEGER NOT NULL,
                UNIQUE(release_id, relative_path)
            )",
            "CREATE INDEX IF NOT EXISTS dataset_files_release_id ON dataset_files(release_id)",
            "CREATE INDEX IF NOT EXISTS dataset_files_project_id ON dataset_files(project_id)",
        ] {
            db.execute_unprepared(statement).await?;
        }
        db.commit().await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for statement in [
            "DROP TABLE IF EXISTS dataset_files",
            "DROP TABLE IF EXISTS dataset_releases",
        ] {
            manager
                .get_connection()
                .execute_unprepared(statement)
                .await?;
        }
        Ok(())
    }
}

struct ComparativeSchema;
impl MigrationName for ComparativeSchema {
    fn name(&self) -> &str {
        "m20261205_000006_ag6_comparative"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for ComparativeSchema {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        use sea_orm::TransactionTrait;
        let db = manager.get_connection().begin().await?;
        for statement in [
            "CREATE TABLE IF NOT EXISTS ortholog_groups (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                group_code TEXT NOT NULL,
                source_tree_sha256 TEXT NOT NULL,
                source_fasta_sha256 TEXT NOT NULL,
                min_occupancy INTEGER NOT NULL CHECK(min_occupancy >= 1),
                support_threshold TEXT NOT NULL,
                status TEXT NOT NULL,
                paralog_ambiguity_count INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL
            )",
            "CREATE INDEX IF NOT EXISTS ortholog_groups_project_id ON ortholog_groups(project_id)",
            "CREATE TABLE IF NOT EXISTS ortholog_members (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                group_id INTEGER NOT NULL REFERENCES ortholog_groups(id) ON DELETE CASCADE,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                taxon TEXT NOT NULL,
                gene_id TEXT NOT NULL,
                sequence_sha256 TEXT NOT NULL,
                bitscore TEXT,
                evalue TEXT,
                status TEXT NOT NULL CHECK(status IN ('single_copy','paralog_ambiguous','pruned')),
                created_at INTEGER NOT NULL
            )",
            "CREATE INDEX IF NOT EXISTS ortholog_members_group_id ON ortholog_members(group_id)",
            "CREATE INDEX IF NOT EXISTS ortholog_members_project_id ON ortholog_members(project_id)",
        ] {
            db.execute_unprepared(statement).await?;
        }
        db.commit().await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for statement in [
            "DROP TABLE IF EXISTS ortholog_members",
            "DROP TABLE IF EXISTS ortholog_groups",
        ] {
            manager
                .get_connection()
                .execute_unprepared(statement)
                .await?;
        }
        Ok(())
    }
}

struct NetworksSchema;
impl MigrationName for NetworksSchema {
    fn name(&self) -> &str {
        "m20261205_000007_ag7_networks"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for NetworksSchema {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        use sea_orm::TransactionTrait;
        let db = manager.get_connection().begin().await?;
        for statement in [
            "CREATE TABLE IF NOT EXISTS graph_edges (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                graph_name TEXT NOT NULL,
                source_node TEXT NOT NULL,
                target_node TEXT NOT NULL,
                distance TEXT NOT NULL,
                evidence_id TEXT NOT NULL DEFAULT '',
                relation TEXT NOT NULL DEFAULT 'genetic_distance',
                source_sha256 TEXT NOT NULL,
                created_at INTEGER NOT NULL
            )",
            "CREATE INDEX IF NOT EXISTS graph_edges_project_id ON graph_edges(project_id)",
        ] {
            db.execute_unprepared(statement).await?;
        }
        db.commit().await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS graph_edges")
            .await?;
        Ok(())
    }
}

struct McpEvidenceSchema;
impl MigrationName for McpEvidenceSchema {
    fn name(&self) -> &str {
        "m20261205_000008_ag8_mcp_evidence"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for McpEvidenceSchema {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        use sea_orm::TransactionTrait;
        let db = manager.get_connection().begin().await?;
        for statement in [
            "CREATE TABLE IF NOT EXISTS evidence_snapshots (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                source TEXT NOT NULL,
                query_key TEXT NOT NULL,
                content_json TEXT NOT NULL,
                content_hash TEXT NOT NULL,
                license TEXT NOT NULL DEFAULT '',
                retrieved_at INTEGER NOT NULL
            )",
            "CREATE INDEX IF NOT EXISTS evidence_snapshots_project_id ON evidence_snapshots(project_id)",
        ] {
            db.execute_unprepared(statement).await?;
        }
        db.commit().await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS evidence_snapshots")
            .await?;
        Ok(())
    }
}

struct WorkflowCheckpointSchema;
impl MigrationName for WorkflowCheckpointSchema {
    fn name(&self) -> &str {
        "m20261205_000009_ag9_workflow_checkpoints"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for WorkflowCheckpointSchema {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        use sea_orm::TransactionTrait;
        let db = manager.get_connection().begin().await?;
        for statement in [
            "CREATE TABLE IF NOT EXISTS workflow_checkpoints (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                dag_run_id TEXT NOT NULL,
                node_id TEXT NOT NULL,
                status TEXT NOT NULL CHECK(status IN ('completed','cancelled','failed')),
                input_digest TEXT NOT NULL,
                output_json TEXT NOT NULL DEFAULT '',
                output_digest TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL,
                UNIQUE(dag_run_id, node_id)
            )",
            "CREATE INDEX IF NOT EXISTS workflow_checkpoints_project_id ON workflow_checkpoints(project_id)",
        ] {
            db.execute_unprepared(statement).await?;
        }
        db.commit().await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS workflow_checkpoints")
            .await?;
        Ok(())
    }
}
