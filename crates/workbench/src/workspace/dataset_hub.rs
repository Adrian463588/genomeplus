use super::{Workspace, timestamp};
use crate::{
    Error,
    dataset_hub::{
        self, CachedFileCheck, DatasetEntrySpec, DatasetLockEntry, DatasetVerificationReport,
        GenomeLock, GenomeManifest,
    },
    local_file,
    store::{artifact, dataset_file, dataset_release},
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
    TransactionTrait,
};
use serde::Serialize;
use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Clone, Debug, Serialize)]
pub struct DatasetReleaseView {
    pub release: dataset_release::Model,
    pub files: Vec<dataset_file::Model>,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct RegisterDatasetRequest {
    pub name: String,
    pub version: String,
    pub accession: String,
    pub source_uri: String,
    pub license: String,
    pub source_paths: Vec<PathBuf>,
    pub expected_sha256: Option<String>,
}

impl Workspace {
    fn hub_cache_dir(&self) -> PathBuf {
        self.0.objects.join("hub")
    }

    pub async fn dataset_hub_list(
        &self,
        project_id: i64,
    ) -> Result<Vec<DatasetReleaseView>, Error> {
        self.project(project_id).await?;
        let releases = dataset_release::Entity::find()
            .filter(dataset_release::Column::ProjectId.eq(project_id))
            .order_by_desc(dataset_release::Column::Id)
            .all(&self.0.db)
            .await?;
        let all_files = dataset_file::Entity::find()
            .filter(dataset_file::Column::ProjectId.eq(project_id))
            .order_by_asc(dataset_file::Column::Id)
            .all(&self.0.db)
            .await?;
        Ok(releases
            .into_iter()
            .map(|release| {
                let files = all_files
                    .iter()
                    .filter(|f| f.release_id == release.id)
                    .cloned()
                    .collect();
                DatasetReleaseView { release, files }
            })
            .collect())
    }

    pub async fn dataset_hub_register_local(
        &self,
        project_id: i64,
        req: RegisterDatasetRequest,
        cancel: Option<Arc<AtomicBool>>,
    ) -> Result<DatasetReleaseView, Error> {
        self.project(project_id).await?;
        if req.name.trim().is_empty() || req.version.trim().is_empty() {
            return Err(Error::Invalid("Dataset name and version are required."));
        }
        if req.source_paths.is_empty() {
            return Err(Error::Invalid("Select at least one dataset file."));
        }
        let clean_uri = dataset_hub::sanitize_source_uri(&req.source_uri)?;
        let mut specs = Vec::with_capacity(req.source_paths.len());
        let mut resolved_sources = Vec::with_capacity(req.source_paths.len());

        for (i, sp) in req.source_paths.iter().enumerate() {
            let fname = sp
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or(Error::Invalid("Invalid dataset filename."))?;
            let rel = dataset_hub::validate_safe_relative_path(fname)?;
            let exp_sha = if req.source_paths.len() == 1 {
                req.expected_sha256.clone()
            } else {
                None
            };
            specs.push(DatasetEntrySpec {
                key: format!("file_{i}"),
                kind: "local".to_owned(),
                relative_path: rel,
                source_uri: clean_uri.clone(),
                accession: req.accession.trim().to_owned(),
                license: req.license.trim().to_owned(),
                expected_sha256: exp_sha,
                expected_bytes: None,
            });
            resolved_sources.push(sp.clone());
        }

        let manifest = GenomeManifest {
            schema_version: dataset_hub::SCHEMA_VERSION,
            name: req.name.trim().to_owned(),
            version: req.version.trim().to_owned(),
            accession: req.accession.trim().to_owned(),
            source_uri: clean_uri,
            license: req.license.trim().to_owned(),
            entries: specs,
        };
        let manifest_bytes = serde_json::to_vec(&manifest)?;
        self.commit_dataset_entries(
            project_id,
            &manifest,
            &resolved_sources,
            &manifest_bytes,
            cancel,
        )
        .await
    }

    pub async fn dataset_hub_import_manifest(
        &self,
        project_id: i64,
        manifest_path: &Path,
        offline_cache_only: bool,
        cancel: Option<Arc<AtomicBool>>,
    ) -> Result<DatasetReleaseView, Error> {
        self.project(project_id).await?;
        let mut f = local_file::open_regular(manifest_path)?;
        let mut raw = String::new();
        f.by_ref().take(2 * 1024 * 1024).read_to_string(&mut raw)?;
        let raw_bytes = raw.as_bytes().to_vec();

        if offline_cache_only && let Ok(lock) = serde_json::from_str::<GenomeLock>(&raw) {
            return self
                .install_from_lock_in_project(project_id, lock, cancel)
                .await;
        }

        let manifest = dataset_hub::parse_manifest(&raw)?;
        let parent_dir = manifest_path
            .parent()
            .ok_or(Error::Invalid("Manifest must reside inside a directory."))?;
        let canon_dir = parent_dir.canonicalize()?;

        let mut sources = Vec::with_capacity(manifest.entries.len());
        for entry in &manifest.entries {
            if offline_cache_only {
                let sha = entry.expected_sha256.as_deref().ok_or(Error::Invalid(
                    "Offline cache resolve requires expected_sha256 on every manifest entry.",
                ))?;
                let blob = dataset_hub::cas_blob_path(&self.hub_cache_dir(), sha);
                if !blob.is_file() {
                    return Err(Error::Invalid(
                        "Offline cache resolve failed: blob absent from local cache.",
                    ));
                }
                sources.push(blob);
            } else {
                let joined = parent_dir.join(&entry.relative_path);
                let canon_file = joined.canonicalize()?;
                if !canon_file.starts_with(&canon_dir) {
                    return Err(Error::Invalid(
                        "Manifest entry escapes the manifest root directory.",
                    ));
                }
                sources.push(canon_file);
            }
        }

        self.commit_dataset_entries(project_id, &manifest, &sources, &raw_bytes, cancel)
            .await
    }

    pub async fn install_from_lock_in_project(
        &self,
        project_id: i64,
        lock: GenomeLock,
        cancel: Option<Arc<AtomicBool>>,
    ) -> Result<DatasetReleaseView, Error> {
        self.project(project_id).await?;
        let cache_dir = self.hub_cache_dir();
        let blobs = tokio::task::spawn_blocking(move || {
            dataset_hub::install_from_lock_cache(&lock, &cache_dir, cancel.as_deref())
                .map(|b| (lock, b))
        })
        .await
        .map_err(|_| Error::Invalid("Dataset Hub cache worker stopped."))??;

        let (lock, blobs) = blobs;
        let source_paths: Vec<PathBuf> = blobs.iter().map(|b| b.cache_path.clone()).collect();
        let manifest = GenomeManifest {
            schema_version: dataset_hub::SCHEMA_VERSION,
            name: lock.name.clone(),
            version: lock.version.clone(),
            accession: lock.accession.clone(),
            source_uri: String::new(),
            license: lock.license.clone(),
            entries: lock
                .entries
                .iter()
                .map(|e| DatasetEntrySpec {
                    key: e.key.clone(),
                    kind: "local".to_owned(),
                    relative_path: e.relative_path.clone(),
                    source_uri: e.source_uri.clone(),
                    accession: e.accession.clone(),
                    license: e.license.clone(),
                    expected_sha256: Some(e.sha256.clone()),
                    expected_bytes: Some(e.size_bytes),
                })
                .collect(),
        };
        let lock_bytes = serde_json::to_vec(&lock)?;
        self.commit_dataset_entries(project_id, &manifest, &source_paths, &lock_bytes, None)
            .await
    }

    async fn commit_dataset_entries(
        &self,
        project_id: i64,
        manifest: &GenomeManifest,
        source_paths: &[PathBuf],
        manifest_bytes: &[u8],
        cancel: Option<Arc<AtomicBool>>,
    ) -> Result<DatasetReleaseView, Error> {
        let cache_dir = self.hub_cache_dir();
        let entries = manifest.entries.clone();
        let srcs = source_paths.to_vec();
        let cancel_bg = cancel.clone();

        let staged = tokio::task::spawn_blocking(
            move || -> Result<Vec<(DatasetEntrySpec, dataset_hub::StagedBlob)>, Error> {
                let mut out = Vec::with_capacity(entries.len());
                for (spec, src) in entries.into_iter().zip(srcs) {
                    if cancel_bg
                        .as_ref()
                        .is_some_and(|c| c.load(Ordering::Relaxed))
                    {
                        return Err(Error::Cancelled);
                    }
                    let blob = dataset_hub::stage_and_verify_to_cache(
                        &src,
                        &cache_dir,
                        spec.expected_sha256.as_deref(),
                        spec.expected_bytes,
                        cancel_bg.as_deref(),
                    )?;
                    out.push((spec, blob));
                }
                Ok(out)
            },
        )
        .await
        .map_err(|_| Error::Invalid("Dataset staging worker stopped."))??;

        let lock_entries: Vec<DatasetLockEntry> = staged
            .iter()
            .map(|(spec, blob)| DatasetLockEntry {
                key: spec.key.clone(),
                relative_path: spec.relative_path.clone(),
                source_uri: spec.source_uri.clone(),
                sha256: blob.sha256.clone(),
                size_bytes: blob.size_bytes,
                accession: if spec.accession.is_empty() {
                    manifest.accession.clone()
                } else {
                    spec.accession.clone()
                },
                license: if spec.license.is_empty() {
                    manifest.license.clone()
                } else {
                    spec.license.clone()
                },
                verified: true,
            })
            .collect();

        let lock = dataset_hub::build_lock(
            &manifest.name,
            &manifest.version,
            &manifest.accession,
            &manifest.license,
            manifest_bytes,
            lock_entries,
        );
        let lock_json = serde_json::to_string_pretty(&lock)?;
        let (rel_sha, rel_bytes) = dataset_hub::release_digest(&lock.entries);
        let now = timestamp();

        if let Some(existing) = dataset_release::Entity::find()
            .filter(dataset_release::Column::ProjectId.eq(project_id))
            .filter(dataset_release::Column::Name.eq(&manifest.name))
            .filter(dataset_release::Column::Version.eq(&manifest.version))
            .filter(dataset_release::Column::Sha256.eq(&rel_sha))
            .one(&self.0.db)
            .await?
        {
            let files = dataset_file::Entity::find()
                .filter(dataset_file::Column::ReleaseId.eq(existing.id))
                .order_by_asc(dataset_file::Column::Id)
                .all(&self.0.db)
                .await?;
            return Ok(DatasetReleaseView {
                release: existing,
                files,
            });
        }

        let tx = self.0.db.begin().await?;
        let release = dataset_release::ActiveModel {
            project_id: Set(project_id),
            name: Set(manifest.name.clone()),
            version: Set(manifest.version.clone()),
            accession: Set(manifest.accession.clone()),
            source_uri: Set(manifest.source_uri.clone()),
            license: Set(manifest.license.clone()),
            sha256: Set(rel_sha.clone()),
            size_bytes: Set(rel_bytes as i64),
            state: Set("verified".to_owned()),
            lock_json: Set(lock_json),
            created_at: Set(now),
            ..Default::default()
        }
        .insert(&tx)
        .await?;

        let mut files = Vec::with_capacity(staged.len());
        for (spec, blob) in staged {
            let art_id = if let Some(existing_art) = artifact::Entity::find()
                .filter(artifact::Column::ProjectId.eq(project_id))
                .filter(artifact::Column::Sha256.eq(&blob.sha256))
                .one(&tx)
                .await?
            {
                Some(existing_art.id)
            } else {
                let inserted = artifact::ActiveModel {
                    project_id: Set(project_id),
                    name: Set(spec.relative_path.clone()),
                    sha256: Set(blob.sha256.clone()),
                    bytes: Set(blob.size_bytes as i64),
                    ..Default::default()
                }
                .insert(&tx)
                .await?;
                Some(inserted.id)
            };

            let fmodel = dataset_file::ActiveModel {
                release_id: Set(release.id),
                project_id: Set(project_id),
                artifact_id: Set(art_id),
                relative_path: Set(spec.relative_path),
                sha256: Set(blob.sha256),
                size_bytes: Set(blob.size_bytes as i64),
                cached_path: Set(blob.cache_path.to_string_lossy().into_owned()),
                status: Set("verified".to_owned()),
                created_at: Set(now),
                ..Default::default()
            }
            .insert(&tx)
            .await?;
            files.push(fmodel);
        }
        tx.commit().await?;

        self.record_audit(
            Some(project_id),
            "dataset_release_registered",
            &format!(
                "{} {} ({} files)",
                release.name,
                release.version,
                files.len()
            ),
        )
        .await;
        self.emit_domain_event(
            project_id,
            "DatasetReleaseRegistered",
            &format!("dataset-release-{}", release.id),
            serde_json::json!({
                "name": release.name,
                "version": release.version,
                "sha256": release.sha256,
                "file_count": files.len(),
                "license": release.license,
            })
            .to_string(),
        )
        .await;

        Ok(DatasetReleaseView { release, files })
    }

    pub async fn dataset_hub_verify_release(
        &self,
        project_id: i64,
        release_id: i64,
    ) -> Result<DatasetVerificationReport, Error> {
        self.project(project_id).await?;
        let release = dataset_release::Entity::find_by_id(release_id)
            .filter(dataset_release::Column::ProjectId.eq(project_id))
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid("Dataset release not found in this project."))?;

        let files = dataset_file::Entity::find()
            .filter(dataset_file::Column::ReleaseId.eq(release.id))
            .order_by_asc(dataset_file::Column::Id)
            .all(&self.0.db)
            .await?;

        let checks_in: Vec<(i64, String, String, u64, PathBuf)> = files
            .iter()
            .map(|f| {
                (
                    f.id,
                    f.relative_path.clone(),
                    f.sha256.clone(),
                    f.size_bytes as u64,
                    PathBuf::from(&f.cached_path),
                )
            })
            .collect();

        let checked = tokio::task::spawn_blocking(move || {
            let mut res = Vec::with_capacity(checks_in.len());
            for (fid, rel, exp_sha, exp_bytes, cpath) in checks_in {
                if !cpath.is_file() {
                    res.push((
                        fid,
                        CachedFileCheck {
                            relative_path: rel,
                            expected_sha256: exp_sha,
                            observed_sha256: None,
                            expected_bytes: exp_bytes,
                            observed_bytes: None,
                            status: "missing".to_owned(),
                        },
                    ));
                    continue;
                }
                match dataset_hub::hash_file_streaming(&cpath, None) {
                    Ok((obs_sha, obs_bytes)) => {
                        let ok = obs_sha.eq_ignore_ascii_case(&exp_sha) && obs_bytes == exp_bytes;
                        res.push((
                            fid,
                            CachedFileCheck {
                                relative_path: rel,
                                expected_sha256: exp_sha,
                                observed_sha256: Some(obs_sha),
                                expected_bytes: exp_bytes,
                                observed_bytes: Some(obs_bytes),
                                status: if ok { "verified" } else { "tampered" }.to_owned(),
                            },
                        ));
                    }
                    Err(_) => res.push((
                        fid,
                        CachedFileCheck {
                            relative_path: rel,
                            expected_sha256: exp_sha,
                            observed_sha256: None,
                            expected_bytes: exp_bytes,
                            observed_bytes: None,
                            status: "tampered".to_owned(),
                        },
                    )),
                }
            }
            res
        })
        .await
        .map_err(|_| Error::Invalid("Verification worker stopped."))?;

        let mut verified_count = 0usize;
        let mut tampered_count = 0usize;
        let mut missing_count = 0usize;
        let tx = self.0.db.begin().await?;
        let mut out_checks = Vec::with_capacity(checked.len());

        for (fid, chk) in checked {
            match chk.status.as_str() {
                "verified" => verified_count += 1,
                "missing" => missing_count += 1,
                _ => tampered_count += 1,
            }
            if let Some(model) = dataset_file::Entity::find_by_id(fid).one(&tx).await? {
                let mut am: dataset_file::ActiveModel = model.into();
                am.status = Set(chk.status.clone());
                am.update(&tx).await?;
            }
            out_checks.push(chk);
        }

        let overall_state = if tampered_count > 0 || missing_count > 0 {
            "tampered"
        } else {
            "verified"
        }
        .to_owned();
        let mut r_am: dataset_release::ActiveModel = release.clone().into();
        r_am.state = Set(overall_state.clone());
        r_am.update(&tx).await?;
        tx.commit().await?;

        self.emit_domain_event(
            project_id,
            if overall_state == "verified" {
                "DatasetCacheVerified"
            } else {
                "DatasetTamperDetected"
            },
            &format!("dataset-release-{}", release.id),
            serde_json::json!({
                "state": overall_state,
                "verified": verified_count,
                "tampered": tampered_count,
                "missing": missing_count,
            })
            .to_string(),
        )
        .await;

        Ok(DatasetVerificationReport {
            release_id: release.id,
            release_name: release.name,
            release_version: release.version,
            overall_state,
            verified_count,
            tampered_count,
            missing_count,
            files: out_checks,
        })
    }

    pub async fn dataset_hub_export_lock(
        &self,
        project_id: i64,
        release_id: i64,
    ) -> Result<GenomeLock, Error> {
        self.project(project_id).await?;
        let release = dataset_release::Entity::find_by_id(release_id)
            .filter(dataset_release::Column::ProjectId.eq(project_id))
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid("Dataset release not found in this project."))?;
        Ok(serde_json::from_str(&release.lock_json)?)
    }

    pub async fn dataset_hub_provision_demo(
        &self,
        project_id: i64,
        asset_root: &Path,
    ) -> Result<DatasetReleaseView, Error> {
        let candidates = [
            asset_root.join("fixtures/breeding/multi_species_germplasm.csv"),
            asset_root.join("fixtures/sprint08/pop_sample.vcf"),
            asset_root.join("fixtures/sprint08/hla_bubble.gfa"),
        ];
        let mut available = Vec::new();
        for c in candidates {
            if c.is_file() {
                available.push(c);
            }
        }
        if available.is_empty() {
            return Err(Error::Invalid(
                "Bundled offline Dataset Hub fixtures not found under asset root.",
            ));
        }
        let source_paths = available;
        let specs = source_paths
            .iter()
            .enumerate()
            .map(|(i, p)| DatasetEntrySpec {
                key: format!("fixture_{i}"),
                kind: "local".to_owned(),
                relative_path: p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("fixture.dat")
                    .to_owned(),
                source_uri: "local://fixtures".to_owned(),
                accession: "GP-DEMO-FIXTURES".to_owned(),
                license: "CC0-1.0 / Research Fixture".to_owned(),
                expected_sha256: None,
                expected_bytes: None,
            })
            .collect();
        let manifest = GenomeManifest {
            schema_version: dataset_hub::SCHEMA_VERSION,
            name: "genomeplus-offline-fixtures".to_owned(),
            version: "2026.12.0".to_owned(),
            accession: "GP-DEMO-FIXTURES".to_owned(),
            source_uri: "local://fixtures".to_owned(),
            license: "CC0-1.0 / Research Fixture".to_owned(),
            entries: specs,
        };
        let bytes = serde_json::to_vec(&manifest)?;
        self.commit_dataset_entries(project_id, &manifest, &source_paths, &bytes, None)
            .await
    }
}
