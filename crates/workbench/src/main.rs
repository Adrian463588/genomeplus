use genomeplus_workbench::{
    assistant::{AssistantContext, Ollama},
    qc,
    report::{Input, Report},
    serde_json, variants,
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
        _ => Err(
            "Usage: genomeplus-workbench qc <FASTQ> | variants <VCF.gz> <TBI> <region> | ask <loopback_url> <model> <question> [qc_metrics.json]"
                .into(),
        ),
    }
}
