//! Returns a missing-file error from `main` through `MainResult`.

use std::{fs, io};

use errortools::{MainResult, ResultExt, WithPath};

#[derive(Debug, thiserror::Error)]
enum AppError {
    #[error("cannot load config")]
    Config(#[from] WithPath<&'static str, io::Error>),
}

fn main() -> MainResult<(), AppError> {
    let path = "app.toml";
    fs::read_to_string(path).with_path(path)?;
    Ok(())
}
