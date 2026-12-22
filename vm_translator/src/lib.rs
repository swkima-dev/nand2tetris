mod hack;
mod parser;
mod translator;

use crate::{parser::Parser, translator::Translator};
use anyhow::Result;
use std::{fs::File, io::BufReader, path::Path};

pub fn translate(path: &Path) -> Result<()> {
    let file = File::open(path)?;

    let parsed = Parser::from_reader(BufReader::new(file)).unwrap();

    let translated = Translator::from_parser(&parsed);

    for command in translated {
        println!("{}", command);
    }
    Ok(())
}
