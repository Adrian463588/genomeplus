use genomeplus_workbench::{
    assistant::{AssistantContext, Ollama},
    breeding, cohort_query, comparative, dataset_hub, deepvariant, hgvs, pb, qc, quantgen,
    report::{Input, Report},
    sc_sparse, seq_engine, serde_json, variants,
};
use std::{fs::File, io::BufReader, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let command = args.next();
    let path = args.next().map(PathBuf::from);
    match (command.as_deref().and_then(|value| value.to_str()), path) {
        (Some("qc"), Some(path)) if args.next().is_none() => {
            let metrics = qc::calculate(BufReader::new(File::open(path)?))?;
            println!("{}", serde_json::to_string_pretty(&metrics)?);
            Ok(())
        }
        (Some("variants"), Some(path)) => {
            let index = PathBuf::from(args.next().ok_or("Missing .tbi file")?);
            let region = args
                .next()
                .and_then(|value| value.into_string().ok())
                .ok_or("Missing or invalid region")?;
            if args.next().is_some() {
                return Err("Unexpected argument".into());
            }
            let page = variants::query(
                &path.canonicalize()?,
                &index.canonicalize()?,
                &region,
                0,
                false,
            )?;
            println!("{}", serde_json::to_string_pretty(&page)?);
            Ok(())
        }
        (Some("ask"), Some(url)) => {
            let url = url.to_string_lossy().into_owned();
            let model = args
                .next()
                .and_then(|v| v.into_string().ok())
                .ok_or("Missing model name")?;
            let question = args
                .next()
                .and_then(|v| v.into_string().ok())
                .ok_or("Missing question")?;
            let qc_metrics_path = args.next().map(PathBuf::from);
            let mut ctx = AssistantContext::default();
            if let Some(mpath) = qc_metrics_path {
                let raw = std::fs::read_to_string(mpath)?;
                let metrics: qc::Metrics = serde_json::from_str(raw.trim_start_matches('\u{feff}'))?;
                ctx.title = Some("QC Run 1".into());
                ctx.report = Some(Report {
                    schema_version: 1,
                    software_version: env!("CARGO_PKG_VERSION").into(),
                    method: "fastq-qc-phred33-v1".into(),
                    run_id: 1,
                    project: "Eval".into(),
                    finished_at_unix: 0,
                    input: Input {
                        name: "eval.fastq".into(),
                        sha256: String::new(),
                        bytes: 0,
                    },
                    metrics,
                    limitations: vec![],
                });
            }
            let rt = tokio::runtime::Runtime::new()?;
            let client = Ollama::client(&url)?;
            let answer = rt.block_on(client.answer_with_context(&question, &model, &ctx, None))?;
            println!("{}", serde_json::to_string(&answer)?);
            Ok(())
        }
        (Some("breeding-check"), Some(subcmd)) => {
            let sub = subcmd.to_string_lossy();
            let next_str = |iter: &mut std::iter::Skip<std::env::ArgsOs>, msg: &str| {
                iter.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| msg.to_owned())
            };
            match sub.as_ref() {
                "grm" => {
                    let gpath = PathBuf::from(next_str(&mut args, "Missing genotype CSV")?);
                    let ploidy: i64 = next_str(&mut args, "Missing ploidy")?.parse()?;
                    let maf: f64 = next_str(&mut args, "Missing maf_min")?.parse()?;
                    let mat = quantgen::load_dosage_csv(&gpath, ploidy)?;
                    let res = quantgen::compute_vanraden_grm(&mat, maf)?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                "pca" => {
                    let gpath = PathBuf::from(next_str(&mut args, "Missing genotype CSV")?);
                    let ploidy: i64 = next_str(&mut args, "Missing ploidy")?.parse()?;
                    let maf: f64 = next_str(&mut args, "Missing maf_min")?.parse()?;
                    let comps: usize = next_str(&mut args, "Missing components")?.parse()?;
                    let mat = quantgen::load_dosage_csv(&gpath, ploidy)?;
                    let res = quantgen::compute_population_pca(&mat, maf, comps)?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                "ld" => {
                    let gpath = PathBuf::from(next_str(&mut args, "Missing genotype CSV")?);
                    let ploidy: i64 = next_str(&mut args, "Missing ploidy")?.parse()?;
                    let max_m: usize = next_str(&mut args, "Missing max_markers")?.parse()?;
                    let maf: f64 = next_str(&mut args, "Missing maf_min")?.parse()?;
                    let mat = quantgen::load_dosage_csv(&gpath, ploidy)?;
                    let res = quantgen::compute_ld_r2(&mat, max_m, maf)?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                "gwas" => {
                    let gpath = PathBuf::from(next_str(&mut args, "Missing genotype CSV")?);
                    let ploidy: i64 = next_str(&mut args, "Missing ploidy")?.parse()?;
                    let ppath = PathBuf::from(next_str(&mut args, "Missing phenotype CSV")?);
                    let trait_name = next_str(&mut args, "Missing trait")?;
                    let pcs: usize = next_str(&mut args, "Missing include_pcs")?.parse()?;
                    let maf: f64 = next_str(&mut args, "Missing maf_min")?.parse()?;
                    let mat = quantgen::load_dosage_csv(&gpath, ploidy)?;
                    let (phenos, _) = breeding::parse_phenotype_csv(&ppath)?;
                    let res = quantgen::run_gwas_ols(&mat, &phenos, &trait_name, None, pcs, maf)?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                "gblup" => {
                    let gpath = PathBuf::from(next_str(&mut args, "Missing genotype CSV")?);
                    let ploidy: i64 = next_str(&mut args, "Missing ploidy")?.parse()?;
                    let ppath = PathBuf::from(next_str(&mut args, "Missing phenotype CSV")?);
                    let trait_name = next_str(&mut args, "Missing trait")?;
                    let mode_str = next_str(&mut args, "Missing mode (kfold|loeo)")?;
                    let k: usize = next_str(&mut args, "Missing k_folds")?.parse()?;
                    let lambda: f64 = next_str(&mut args, "Missing lambda")?.parse()?;
                    let maf: f64 = next_str(&mut args, "Missing maf_min")?.parse()?;
                    let mode = match mode_str.as_str() {
                        "loeo" => quantgen::CvMode::LeaveOneEnvironmentOut,
                        "kfold" => quantgen::CvMode::GroupedKFold,
                        _ => return Err("Mode must be kfold or loeo".into()),
                    };
                    let mat = quantgen::load_dosage_csv(&gpath, ploidy)?;
                    let (phenos, _) = breeding::parse_phenotype_csv(&ppath)?;
                    let res = quantgen::evaluate_gblup_cv(
                        &mat,
                        &phenos,
                        &trait_name,
                        mode,
                        k,
                        lambda,
                        maf,
                    )?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                "pedigree" => {
                    let ppath = PathBuf::from(next_str(&mut args, "Missing pedigree CSV")?);
                    let (edges, _) = breeding::parse_pedigree_csv(&ppath)?;
                    let res = quantgen::compute_pedigree_a_matrix(&edges)?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                "env-stability" => {
                    let ppath = PathBuf::from(next_str(&mut args, "Missing phenotype CSV")?);
                    let trait_name = next_str(&mut args, "Missing trait")?;
                    let (phenos, _) = breeding::parse_phenotype_csv(&ppath)?;
                    let res = breeding::compare_trial_environments(&phenos, &trait_name)?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                _ => Err("Unknown breeding-check subcommand".into()),
            }
        }
        (Some("pb-check"), Some(subcmd)) => {
            let sub = subcmd.to_string_lossy();
            let next_str = |iter: &mut std::iter::Skip<std::env::ArgsOs>, msg: &str| {
                iter.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| msg.to_owned())
            };
            match sub.as_ref() {
                "sandbox" => {
                    let seed: u64 = next_str(&mut args, "Missing seed")?.parse()?;
                    let n_progeny: usize = next_str(&mut args, "Missing n_progeny")?.parse()?;
                    let env_sd: f64 = next_str(&mut args, "Missing env_sd")?.parse()?;
                    let req = pb::SandboxRequest {
                        seed,
                        parent_a_dosages: vec![1, 2, 1],
                        parent_b_dosages: vec![1, 0, 1],
                        additive_effects: vec![2.0, 1.5, 0.5],
                        dominance_effects: vec![0.5, 0.0, -0.5],
                        env_sd,
                        n_progeny,
                    };
                    let res = pb::run_neutral_inheritance_sandbox(&req)?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                "model-card" => {
                    let gpath = PathBuf::from(next_str(&mut args, "Missing genotype CSV")?);
                    let ppath = PathBuf::from(next_str(&mut args, "Missing phenotype CSV")?);
                    let trait_name = next_str(&mut args, "Missing trait")?;
                    let mode_str = next_str(&mut args, "Missing mode")?;
                    let mode = match mode_str.as_str() {
                        "loeo" => quantgen::CvMode::LeaveOneEnvironmentOut,
                        "kfold" => quantgen::CvMode::GroupedKFold,
                        _ => return Err("Mode must be kfold or loeo".into()),
                    };
                    let mat = quantgen::load_dosage_csv(&gpath, 2)?;
                    let (phenos, _) = breeding::parse_phenotype_csv(&ppath)?;
                    let card = pb::evaluate_model_card(&mat, &phenos, &trait_name, mode, 3, 1.0, 0.05)?;
                    println!("{}", serde_json::to_string(&card)?);
                    Ok(())
                }
                "timeline" => {
                    let ppath = PathBuf::from(next_str(&mut args, "Missing pedigree CSV")?);
                    let (edges, _) = breeding::parse_pedigree_csv(&ppath)?;
                    let tl = pb::compute_pedigree_timeline(&edges)?;
                    println!("{}", serde_json::to_string(&tl)?);
                    Ok(())
                }
                "coffee-origin" => {
                    let cpath = PathBuf::from(next_str(&mut args, "Missing coffee CQI CSV")?);
                    let res = pb::summarize_coffee_origin_vs_cultivar(&cpath)?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                _ => Err("Unknown pb-check subcommand".into()),
            }
        }
        (Some("dataset-check"), Some(subcmd)) => {
            let sub = subcmd.to_string_lossy();
            let next_str = |iter: &mut std::iter::Skip<std::env::ArgsOs>, msg: &str| {
                iter.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| msg.to_owned())
            };
            match sub.as_ref() {
                "verify-manifest" => {
                    let mpath = PathBuf::from(next_str(&mut args, "Missing manifest path")?);
                    let raw = std::fs::read_to_string(mpath)?;
                    let parsed = dataset_hub::parse_manifest(&raw)?;
                    println!("{}", serde_json::to_string(&parsed)?);
                    Ok(())
                }
                "sanitize-uri" => {
                    let raw = next_str(&mut args, "Missing URI")?;
                    let clean = dataset_hub::sanitize_source_uri(&raw)?;
                    println!("{}", serde_json::to_string(&clean)?);
                    Ok(())
                }
                "offline-install" => {
                    let lock_path = PathBuf::from(next_str(&mut args, "Missing lockfile JSON")?);
                    let cache_dir = PathBuf::from(next_str(&mut args, "Missing cache directory")?);
                    let raw = std::fs::read_to_string(lock_path)?;
                    let lock: dataset_hub::GenomeLock = serde_json::from_str(&raw)?;
                    let blobs = dataset_hub::install_from_lock_cache(&lock, &cache_dir, None)?;
                    println!("{}", serde_json::to_string(&blobs)?);
                    Ok(())
                }
                _ => Err("Unknown dataset-check subcommand".into()),
            }
        }
        (Some("seq-engine"), Some(subcmd)) => {
            let sub = subcmd.to_string_lossy();
            let next_str = |iter: &mut std::iter::Skip<std::env::ArgsOs>, msg: &str| {
                iter.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| msg.to_owned())
            };
            let abs_in = |raw: String| -> Result<PathBuf, Box<dyn std::error::Error>> {
                Ok(std::fs::canonicalize(PathBuf::from(raw))?)
            };
            match sub.as_ref() {
                "fasta-metrics" => {
                    let fpath = abs_in(next_str(&mut args, "Missing FASTA path")?)?;
                    let thresh: u64 = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(500);
                    let metrics = seq_engine::analyze_fasta(&fpath, thresh, None)?;
                    println!("{}", serde_json::to_string(&metrics)?);
                    Ok(())
                }
                "kmer-freq" => {
                    let fpath = abs_in(next_str(&mut args, "Missing sequence path")?)?;
                    let k: usize = next_str(&mut args, "Missing k")?.parse()?;
                    let canonical = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .map(|s| s == "canonical" || s == "true")
                        .unwrap_or(true);
                    let summary = seq_engine::compute_kmer_frequency(&fpath, k, canonical, 50, None)?;
                    println!("{}", serde_json::to_string(&summary)?);
                    Ok(())
                }
                "trim-fastq" => {
                    let in_path = abs_in(next_str(&mut args, "Missing FASTQ path")?)?;
                    let out_raw = PathBuf::from(next_str(&mut args, "Missing output path")?);
                    let out_path = if out_raw.is_absolute() {
                        out_raw
                    } else {
                        std::env::current_dir()?.join(out_raw)
                    };
                    let min_phred: u8 = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(20);
                    let min_len: usize = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(20);
                    let res = seq_engine::trim_fastq_to_file(
                        &in_path,
                        &out_path,
                        min_phred,
                        min_len,
                        seq_engine::TrimMode::FirstLowQualityBase,
                        None,
                    )?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                "sam-stats" => {
                    let spath = abs_in(next_str(&mut args, "Missing SAM path")?)?;
                    let summary = seq_engine::summarize_sam(&spath)?;
                    println!("{}", serde_json::to_string(&summary)?);
                    Ok(())
                }
                "bwa-probe" => {
                    let cap = seq_engine::detect_bwa_mem3(&PathBuf::from("."));
                    println!("{}", serde_json::to_string(&cap)?);
                    Ok(())
                }
                _ => Err("Unknown seq-engine subcommand".into()),
            }
        }
        (Some("hgvs-check"), Some(subcmd)) => {
            let sub = subcmd.to_string_lossy();
            let next_str = |iter: &mut std::iter::Skip<std::env::ArgsOs>, msg: &str| {
                iter.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| msg.to_owned())
            };
            match sub.as_ref() {
                "inspect" => {
                    let expr = next_str(&mut args, "Missing HGVS expression")?;
                    let seq_win = args.next().and_then(|v| v.into_string().ok());
                    let start_1 = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .and_then(|s| s.parse::<u64>().ok())
                        .unwrap_or(1);
                    let res = hgvs::inspect_and_normalize_hgvs(
                        &expr,
                        seq_win.as_ref().map(|s| s.as_bytes()),
                        start_1,
                    );
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                "dv-probe" => {
                    println!(
                        "{}",
                        serde_json::to_string(&deepvariant::detect_deepvariant())?
                    );
                    Ok(())
                }
                "gvcf-stats" => {
                    let path = std::fs::canonicalize(PathBuf::from(next_str(
                        &mut args,
                        "Missing gVCF path",
                    )?))?;
                    println!(
                        "{}",
                        serde_json::to_string(&deepvariant::inspect_gvcf(&path)?)?
                    );
                    Ok(())
                }
                _ => Err("Unknown hgvs-check subcommand".into()),
            }
        }
        (Some("cohort-check"), Some(subcmd)) => {
            let sub = subcmd.to_string_lossy();
            let next_str = |iter: &mut std::iter::Skip<std::env::ArgsOs>, msg: &str| {
                iter.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| msg.to_owned())
            };
            match sub.as_ref() {
                "trio-vcf" => {
                    let vpath = std::fs::canonicalize(PathBuf::from(next_str(
                        &mut args,
                        "Missing VCF path",
                    )?))?;
                    let ppath = PathBuf::from(next_str(&mut args, "Missing pedigree CSV")?);
                    let (ped_inputs, _) = breeding::parse_pedigree_csv(&ppath)?;
                    let edges: Vec<genomeplus_workbench::PedigreeEdge> = ped_inputs
                        .into_iter()
                        .enumerate()
                        .map(|(i, p)| genomeplus_workbench::PedigreeEdge {
                            id: i as i64 + 1,
                            project_id: 1,
                            child_code: p.child_code,
                            sire_code: p.sire_code,
                            dam_code: p.dam_code,
                            species: p.species,
                            sex: p.sex,
                            notes: p.notes,
                            created_at: 0,
                        })
                        .collect();
                    let rep = cohort_query::query_cohort_trio_genotypes(&vpath, &edges, None, 200)?;
                    println!("{}", serde_json::to_string(&rep)?);
                    Ok(())
                }
                _ => Err("Unknown cohort-check subcommand".into()),
            }
        }
        (Some("sc-check"), Some(subcmd)) => {
            let sub = subcmd.to_string_lossy();
            let next_str = |iter: &mut std::iter::Skip<std::env::ArgsOs>, msg: &str| {
                iter.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| msg.to_owned())
            };
            match sub.as_ref() {
                "probe" => {
                    println!(
                        "{}",
                        serde_json::to_string(&sc_sparse::detect_h5ad_runtime(PathBuf::from(".").as_path()))?
                    );
                    Ok(())
                }
                "sparse-mtx" => {
                    let mpath = std::fs::canonicalize(PathBuf::from(next_str(
                        &mut args,
                        "Missing MTX path",
                    )?))?;
                    let k: usize = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(3);
                    let csr = sc_sparse::load_mtx_csr(&mpath, None, None, true)?;
                    let cfg = sc_sparse::SparseScConfig {
                        k_clusters: k,
                        ..Default::default()
                    };
                    let res = sc_sparse::run_sparse_sc_pipeline(&csr, &cfg, "mtx")?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                _ => Err("Unknown sc-check subcommand".into()),
            }
        }
        (Some("comparative-check"), Some(subcmd)) => {
            let sub = subcmd.to_string_lossy();
            let next_str = |iter: &mut std::iter::Skip<std::env::ArgsOs>, msg: &str| {
                iter.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| msg.to_owned())
            };
            match sub.as_ref() {
                "hmmer-probe" => {
                    println!("{}", serde_json::to_string(&comparative::detect_hmmer())?);
                    Ok(())
                }
                "orthosnap" => {
                    let tpath = std::fs::canonicalize(PathBuf::from(next_str(
                        &mut args,
                        "Missing tree path",
                    )?))?;
                    let fpath = std::fs::canonicalize(PathBuf::from(next_str(
                        &mut args,
                        "Missing FASTA path",
                    )?))?;
                    let delim = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .unwrap_or_else(|| "|".into());
                    let res =
                        comparative::extract_ortholog_subgroups(&tpath, &fpath, &delim, 3, 70.0)?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                _ => Err("Unknown comparative-check subcommand".into()),
            }
        }
        (Some("evo-check"), Some(subcmd)) => {
            let sub = subcmd.to_string_lossy();
            let next_str = |iter: &mut std::iter::Skip<std::env::ArgsOs>, msg: &str| {
                iter.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| msg.to_owned())
            };
            match sub.as_ref() {
                "tree" => {
                    let tpath = std::fs::canonicalize(PathBuf::from(next_str(
                        &mut args,
                        "Missing Newick/PhyloXML tree path",
                    )?))?;
                    let res = genomeplus_workbench::phylo::inspect_tree_file(&tpath)?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                "network" => {
                    let npath = std::fs::canonicalize(PathBuf::from(next_str(
                        &mut args,
                        "Missing network CSV/TSV path",
                    )?))?;
                    let dist: f64 = args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(10.0);
                    let res = genomeplus_workbench::network::build_evidence_network(
                        &npath,
                        dist,
                        "cli-network",
                    )?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                _ => Err("Unknown evo-check subcommand".into()),
            }
        }
        (Some("sci-ai-check"), Some(subcmd)) => {
            let sub = subcmd.to_string_lossy();
            let next_str = |iter: &mut std::iter::Skip<std::env::ArgsOs>, msg: &str| {
                iter.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| msg.to_owned())
            };
            match sub.as_ref() {
                "regulatory" => {
                    let rpath = std::fs::canonicalize(PathBuf::from(next_str(
                        &mut args,
                        "Missing regulatory TSV path",
                    )?))?;
                    let res =
                        genomeplus_workbench::regulatory::evaluate_regulatory_split(&rpath, 42)?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                "mcp-offline" => {
                    println!(
                        "{}",
                        serde_json::to_string(&genomeplus_workbench::mcp_cache::mcp_status())?
                    );
                    Ok(())
                }
                _ => Err("Unknown sci-ai-check subcommand".into()),
            }
        }
        (Some("dag-check"), Some(subcmd)) => {
            let sub = subcmd.to_string_lossy();
            let next_str = |iter: &mut std::iter::Skip<std::env::ArgsOs>, msg: &str| {
                iter.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| msg.to_owned())
            };
            match sub.as_ref() {
                "validate" => {
                    let jpath = std::fs::canonicalize(PathBuf::from(next_str(
                        &mut args,
                        "Missing DAG spec JSON path",
                    )?))?;
                    let txt = std::fs::read_to_string(&jpath)?;
                    let spec: genomeplus_workbench::dag_workflow::DagSpec =
                        serde_json::from_str(&txt)?;
                    let rep = genomeplus_workbench::dag_workflow::validate_dag(&spec)?;
                    println!("{}", serde_json::to_string(&rep)?);
                    Ok(())
                }
                "run-demo" => {
                    let spec = genomeplus_workbench::dag_workflow::DagSpec {
                        dag_run_id: "demo-ag9".into(),
                        title: "Demo Genomics DAG".into(),
                        nodes: vec![
                            genomeplus_workbench::dag_workflow::DagNodeSpec {
                                id: "qc".into(),
                                kind: "fastq_qc".into(),
                                depends_on: vec![],
                                params: std::collections::BTreeMap::from([(
                                    "min_q".into(),
                                    "20".into(),
                                )]),
                                simulate_cancel: false,
                            },
                            genomeplus_workbench::dag_workflow::DagNodeSpec {
                                id: "multiqc".into(),
                                kind: "aggregate_report".into(),
                                depends_on: vec!["qc".into()],
                                params: std::collections::BTreeMap::new(),
                                simulate_cancel: false,
                            },
                        ],
                    };
                    let res = genomeplus_workbench::dag_workflow::execute_dag_with_checkpoints(
                        &spec,
                        &std::collections::HashMap::new(),
                    )?;
                    println!("{}", serde_json::to_string(&res)?);
                    Ok(())
                }
                _ => Err("Unknown dag-check subcommand".into()),
            }
        }
        _ => Err(
            "Usage: genomeplus-workbench qc <FASTQ> | variants <VCF.gz> <TBI> <region> | ask <loopback_url> <model> <question> [qc_metrics.json] | breeding-check <...> | pb-check <...> | dataset-check <...> | seq-engine <...> | hgvs-check <...> | cohort-check <...> | sc-check <...> | comparative-check <...> | evo-check <...> | sci-ai-check <...> | dag-check <...>"
                .into(),
        ),
    }
}
