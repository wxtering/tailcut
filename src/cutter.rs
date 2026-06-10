use crate::cli::CutParams;
use std::{path::PathBuf, process::Command};

pub fn cut(params: CutParams) -> anyhow::Result<PathBuf> {
    eprintln!("cutting video...");
    let mut command = Command::new("ffmpeg");
    command
        .arg("-sseof")
        .arg(format!("-{}", params.tail_offset));
    if params.duration > 0 {
        command.arg("-t").arg(format!("{}", params.duration));
    }
    let exec = command
        .arg("-i")
        .arg(params.input_file)
        .arg("-c")
        .arg("copy")
        .arg(&params.output_file)
        .output();
    let output = match exec {
        Ok(o) => o,
        Err(e) => anyhow::bail!("command exec failed with error {e}"),
    };
    if !output.status.success() {
        let error_message = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("ffmpeg runtime error: {error_message}");
    } else {
        //path
        Ok(params.output_file)
    }
}
