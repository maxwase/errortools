//! A CLI that cannot read its config file. It prints the error chain with `Chain<Auto>` and exits with code 78.

use std::{fs, io, path::Path};

use errortools::{
    Auto, Chain, ResultExt, WithPath,
    exit::{Exit, ExitResult},
};

#[derive(Debug, thiserror::Error)]
enum CliError {
    #[error("cannot load config")]
    Config(#[from] WithPath<&'static Path, io::Error>),
}

impl Exit for CliError {
    fn exit_code(&self) -> u8 {
        match self {
            Self::Config(_) => sysexits::ExitCode::Config.into(),
        }
    }
}

fn main() -> ExitResult<(), CliError, Chain<Auto>> {
    let path = Path::new("config/server.toml");
    let config = fs::read_to_string(path).with_path(path)?;
    println!("{config}");
    Ok(())
}
