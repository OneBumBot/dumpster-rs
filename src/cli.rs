const HELP: &str = "\
dumpster

USAGE:
  dumpster [OPTIONS]
FLAGS:
  -h, --help                     Prints help information

OPTIONS:
  -i, --init                     Use default targets
  -t, --targets <TARGETS_PATH>   Sets an optional number

";

#[derive(Debug)]
pub struct Args {
    pub init_default: bool,
    pub targets_path: Option<std::path::PathBuf>,
}

pub fn parse_args() -> Result<crate::cli::Args, pico_args::Error> {
    let mut pargs = pico_args::Arguments::from_env();

    if pargs.contains(["-h", "--help"]) {
        println!("{}", HELP);
        std::process::exit(0);
    }

    let args = Args {
        init_default: pargs.contains(["-i", "--init"]),
        targets_path: pargs.opt_value_from_os_str(["-t", "--targets"], parse_path)?,
    };

    let remaining = pargs.finish();
    if !remaining.is_empty() {
        eprintln!("Unrecognized options: {:?}", remaining);
        std::process::exit(0);
    }
    Ok(args)
}

fn parse_path(s: &std::ffi::OsStr) -> Result<std::path::PathBuf, &'static str> {
    Ok(s.into())
}
