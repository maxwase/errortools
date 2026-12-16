//! A library error enum. Each variant wraps a `WithPath` through `#[from]`, so `?` after `with_path` builds it.

use std::{
    fs, io,
    num::ParseIntError,
    path::{Path, PathBuf},
};

use errortools::{ErrorExt, ResultExt, WithPath};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read config")]
    Read(#[from] WithPath<PathBuf, io::Error>),
    #[error("invalid port")]
    Port(#[from] WithPath<PathBuf, ParseIntError>),
}

pub fn read_port(path: &Path) -> Result<u16, ConfigError> {
    let text = fs::read_to_string(path).with_path(path.to_owned())?;
    parse_port(path, &text)
}

pub fn parse_port(path: &Path, text: &str) -> Result<u16, ConfigError> {
    let port = text.trim().parse().with_path(path.to_owned())?;
    Ok(port)
}

fn main() {
    let path = Path::new("config/port");

    if let Err(error) = read_port(path) {
        println!("{}", error.one_line());
        if let Some(io_error) = error.find_source::<io::Error>() {
            println!("io error kind: {:?}", io_error.kind());
        }
    }

    if let Err(error) = parse_port(path, "80800") {
        println!("{}", error.chain());
    }
}
