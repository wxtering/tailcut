use crate::config::Config;
use crate::finder::find_newest;
use ::std::path::PathBuf;
use chrono::Local;
use clap::Parser;

#[derive(Parser, Debug)]
struct CommandArgs {
    //input path to file
    #[arg(short, long)]
    input: Option<PathBuf>,
    //output path to file
    #[arg(short, long)]
    output: Option<PathBuf>,
    // offset in seconds
    #[arg(short, long)]
    tail_offset: Option<i32>,
    // duration in secon ds
    #[arg(short, long)]
    duration: Option<i32>,
}

pub struct CutParams {
    pub input_file: PathBuf,
    pub output_file: PathBuf,
    pub tail_offset: i32,
    pub duration: i32,
}
fn parse_args() -> CommandArgs {
    let args = CommandArgs::parse();
    args
}

pub fn get_cut_params(cfg: Config) -> Result<CutParams, Box<dyn std::error::Error>> {
    let raw_args: CommandArgs = parse_args();
    let input_dir = raw_args.input.unwrap_or(cfg.input);
    let output_dir = raw_args.output.unwrap_or(cfg.output);
    let input_file = find_newest(&input_dir)?;
    let filename = Local::now().format("cut_%Y-%m-%d_%H-%M-%S.mp4").to_string();
    let output_file = output_dir.join(filename);
    let params: CutParams = CutParams {
        input_file: input_file,
        output_file: output_file,
        tail_offset: raw_args.tail_offset.unwrap_or(10),
        duration: raw_args.duration.unwrap_or(0),
    };
    Ok(params)
}
