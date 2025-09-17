use std::os::unix::fs::MetadataExt;
use std::fs::{self, File};
use std::io::{self, BufRead};

pub fn is_root() -> bool {
    let meta = fs::metadata("/proc/self").unwrap();
    if meta.uid() == 0 { true } else { false }
}

pub fn read_lines(filename : &str) -> io::Result<io::Lines<io::BufReader<File>>>{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
} 