use crate::cli::CutParams;
use std::{path::PathBuf, process::Command};
pub fn cut(params: CutParams) -> anyhow::Result<PathBuf> {
    let command_exec = Command::new("ffmpeg")
        .arg("-sseof")
        .arg(format!("-{}", params.tail_offset))
        .arg("-t")
        .arg(format!("{}", params.duration))
        .arg("-i")
        .arg(params.input_file)
        .arg("-c")
        .arg("copy")
        .arg(&params.output_file)
        .output();
    let output = match command_exec {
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
