use std::error::Error;
use std::fs;
use std::io::Write;
use std::fs::OpenOptions;

pub fn run_config(config: Config) -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string(&config.file_to_hide_path)?;    // ? returns the error value for the caller to handle
    println!("Content: {content}");

    let mut hideout_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&config.file_path)?;
    
    hideout_file.write_all(content.as_bytes())?;
    
    Ok(())
}

pub struct Config {
    pub file_to_hide_path: String,
    pub file_path: String,
}

impl Config {
    pub fn new(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let file_to_hide_path = args[1].clone();
        let file_path = args[2].clone();

        
        Ok(Config {file_path, file_to_hide_path })
    }
}


