#![allow(dead_code)]

use std::error::Error;
use std::fs::read_to_string;

use crate::target::{Target, get_target_pids};

mod cli;
mod scanner;
mod target;
mod user;
mod utils;

fn main() -> Result<(), Box<dyn Error>> {
    if !utils::is_root() {
        panic!("App should be runned as root");
    }

    let mut targets: Vec<Target> = Vec::new();

    match cli::parse_args() {
        Ok(args) => {
            if args.init_default {
                targets.append(&mut target::init_deafult_targets());
            }
            match args.targets_path {
                Some(path) => match read_to_string(path) {
                    Ok(content) => {
                        let des_targets_res: Result<Vec<Target>, serde_json::Error> =
                            serde_json::from_str(&content);

                        match des_targets_res {
                            Err(e) => eprintln!("error deserealize file: {}", e),
                            Ok(mut des_targets) => {
                                targets.append(&mut des_targets);
                            }
                        }
                    }
                    Err(e) => eprintln!("Error reading file: {}", e),
                },
                None => (),
            }
        }
        Err(err) => {
            panic!("{}", err)
        }
    }

    println!("{:?}", targets);

    if targets.is_empty() {
        eprintln!("Nothing to search");
        return Ok(());
    }

    
    get_target_pids(&mut targets);
    scanner::process_targets(&targets);

    Ok(())
}
