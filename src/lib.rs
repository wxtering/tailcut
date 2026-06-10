pub mod cli;
pub mod config;
pub mod cutter;
pub mod finder;
use std::path::PathBuf;

use cli::get_cut_params;
use config::get_config;
use cutter::cut;

pub fn run() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let cfg = get_config();
    let params = get_cut_params(cfg)?;
    let output_path = cut(params)?;
    Ok(output_path)
}
