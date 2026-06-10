use anyhow::Context;
use std::fs::{metadata, read_dir};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub fn find_newest(working_dir: &Path) -> anyhow::Result<PathBuf> {
    let mut min_datetime = SystemTime::UNIX_EPOCH;
    let mut newest_file: Option<PathBuf> = None;
    for file in read_dir(working_dir).context("Cant read working dir")? {
        let file = file?;
        let file_path = file.path();
        if file_path.extension().map_or(true, |e| e != "mp4") {
            continue;
        }
        let file_md = metadata(&file_path).context("failed to get file metadata")?;
        if file_md.created().context("failed to read file metadata")? > min_datetime {
            min_datetime = file_md.created()?;
            newest_file = Some(file_path);
        }
    }
    let final_file = match newest_file {
        Some(f) => f,
        None => anyhow::bail!("no files found"),
    };
    Ok(final_file)
}
