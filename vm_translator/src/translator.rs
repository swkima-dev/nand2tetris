use std::{fs::File, io::BufReader, path::Path};

use anyhow::Result;

use crate::parser::Parser;

pub fn translate(path: &Path) -> Result<()> {
    let file = File::open(path)?;
    let parsed = Parser::from_reader(BufReader::new(file)).unwrap();
    for line in parsed {
        println!("{:#?}", line);
    }
    Ok(())
}
