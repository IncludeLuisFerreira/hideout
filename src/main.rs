use std::{env, process};


mod file_handler;

use file_handler::{Config};

use crate::file_handler::{run_config};

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::new(&args).unwrap();
    

    if let Err(e) = run_config(config) {
        println!("{e}");
        process::exit(1);
    }

   

}