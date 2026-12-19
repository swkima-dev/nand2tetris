use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
use vm_translator::translator::translate;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(value_parser = filename_parser)]
    path: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    translate(&args.path)
}

fn filename_parser(arg: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(arg);
    if path.exists() {
        Ok(path)
    } else {
        Err("target file does not exist.".to_string())
    }
}
