mod hack;
mod parser;
mod translator;

use crate::{parser::Parser, translator::translate_all};
use anyhow::Result;
use std::{fs::File, io::BufReader, path::Path};

pub fn translate(path: &Path) -> Result<()> {
    let file = File::open(path)?;
    let file_neme = path.file_name().unwrap();

    let parsed = Parser::from_reader(BufReader::new(file)).unwrap();

    let translated = translate_all(&file_neme.to_string_lossy(), &parsed);

    for command in translated {
        println!("{}", command);
    }
    Ok(())
}
