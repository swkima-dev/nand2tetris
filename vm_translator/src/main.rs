use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(value_parser = filename_parser)]
    path: PathBuf,
}

fn main() {
    let args = Args::parse();
    println!("Path: {}", args.path.into_string().unwrap());
}

fn filename_parser(arg: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(arg);
    if path.exists() {
        Ok(path)
    } else {
        Err("target file does not exist.".to_string())
    }
}
