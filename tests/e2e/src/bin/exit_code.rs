//! Returns a config error from `main` through `ExitResult` with exit code 78.

use std::io;

use errortools::exit::{Exit, ExitResult};

#[derive(Debug, thiserror::Error)]
enum AppError {
    #[error("failed to read config")]
    Config(#[from] io::Error),
}

impl Exit for AppError {
    fn exit_code(&self) -> u8 {
        sysexits::ExitCode::Config.into()
    }
}

fn read_config() -> io::Result<String> {
    Err(io::Error::other("file missing"))
}

fn main() -> ExitResult<(), AppError> {
    read_config()?;
    Ok(())
}
