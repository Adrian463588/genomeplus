use crate::Error;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

pub const MAX_IMPORT_BYTES: u64 = 2_000_000_000;

pub fn open_regular(path: &Path) -> Result<File, Error> {
    if !path.is_absolute()
        || path
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(Error::Invalid("Choose an absolute local file path."));
    }

    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let mut components = path.components();
        if !matches!(components.next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
            || components.any(
                |c| matches!(c, Component::Normal(name) if name.to_string_lossy().contains(':')),
            )
        {
            return Err(Error::Invalid("Choose a file on a local drive."));
        }
    }

    let prefix = path
        .components()
        .take_while(|c| !matches!(c, std::path::Component::Normal(_)))
        .count();
    for part in path
        .ancestors()
        .filter(|part| part.components().count() > prefix)
    {
        let metadata = fs::symlink_metadata(part)?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return Err(Error::Invalid(
                    "Linked files and folders are not supported.",
                ));
            }
        }
        if metadata.file_type().is_symlink() {
            return Err(Error::Invalid(
                "Linked files and folders are not supported.",
            ));
        }
    }
    if !fs::metadata(path)?.is_file() {
        return Err(Error::Invalid("Choose a regular file."));
    }
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(Error::Invalid("Choose a regular file."));
    }
    Ok(file)
}

pub fn copy_and_hash(input: impl Read, output: impl Write) -> Result<(String, u64), Error> {
    copy_and_hash_until(input, output, || false)
}

pub(crate) fn copy_and_hash_until(
    input: impl Read,
    mut output: impl Write,
    stop: impl Fn() -> bool,
) -> Result<(String, u64), Error> {
    let mut input = input.take(MAX_IMPORT_BYTES + 1);
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 64 * 1024];
    let mut bytes = 0;
    loop {
        if stop() {
            return Err(Error::Cancelled);
        }
        let used = input.read(&mut buffer)?;
        if used == 0 {
            break;
        }
        bytes += used as u64;
        if bytes > MAX_IMPORT_BYTES {
            return Err(Error::Invalid("The file exceeds the 2 GB import limit."));
        }
        hasher.update(&buffer[..used]);
        output.write_all(&buffer[..used])?;
    }
    if bytes == 0 {
        return Err(Error::Invalid("The file is empty."));
    }
    Ok((format!("{:x}", hasher.finalize()), bytes))
}
