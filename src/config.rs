use dirs::{config_dir, home_dir};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)] //
pub struct Config {
    //paths
    pub input: PathBuf,
    pub output: PathBuf,
}
impl Config {
    fn new() -> Self {
        let base_dir = home_dir().expect("base dir problem");
        Config {
            // base path
            input: base_dir.clone(),
            output: base_dir,
        }
    }
}
fn get_config_folder() -> PathBuf {
    let config_base = config_dir();
    match config_base {
        Some(path) => {
            std::fs::create_dir_all(&path.join("tailcut")).expect("Cant create folder");
            path.join("tailcut")
        }
        None => panic!("cant access to folder"),
    }
}

pub fn get_config() -> Config {
    let cfg_file_path = get_config_folder().join("config.json");
    if cfg_file_path.exists() {
        // if exists -> deserial and return
        let file = std::fs::read_to_string(&cfg_file_path).expect("failed to get config file");
        let cfg: Config = serde_json::from_str(&file).expect("failed to read config file");
        cfg
    } else {
        // if no -> serial, create, and return
        let cfg = Config::new();
        let json = serde_json::to_string_pretty(&cfg).expect("failed to create config file");
        std::fs::write(&cfg_file_path, json).expect("failed to write cfg file");
        cfg
    }
}
