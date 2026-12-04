use genomeplus_workbench::{qc, variants};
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
        _ => {
            Err("Usage: genomeplus-workbench qc <FASTQ> | variants <VCF.gz> <TBI> <region>".into())
        }
    }
}
