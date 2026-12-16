//! Logs an `ExitError` with `{:?}`, drops it, then prints `continued`.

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

fn run() -> ExitResult<(), AppError> {
    Err(io::Error::other("file missing"))?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error:?}");
        drop(error);
        println!("continued");
    }
}
