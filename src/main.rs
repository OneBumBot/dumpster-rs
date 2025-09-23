#![allow(dead_code)]

use std::error::Error;

use crate::target::get_target_pids;

mod scanner;
mod target;
mod user;
mod utils;

fn main() -> Result<(), Box<dyn Error>> {
    
    if !utils::is_root() {
        panic!("App should be runned as root");
    }
    let mut targets = target::init_deafult_targets();
    get_target_pids(&mut targets);
    scanner::process_targets(&targets);

    Ok(())
}

