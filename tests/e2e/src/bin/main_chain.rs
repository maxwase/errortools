//! Returns a two-level error from `main` rendered with `Chain`.

use std::io;

use errortools::{Chain, MainResult, ResultExt, WithContext};

#[derive(Debug, thiserror::Error)]
enum AppError {
    #[error("cannot start server")]
    Start(#[from] WithContext<&'static str, io::Error>),
}

fn bind() -> io::Result<()> {
    Err(io::Error::other("address in use"))
}

fn main() -> MainResult<(), AppError, Chain> {
    bind().with_context("bind 0.0.0.0:8080")?;
    Ok(())
}
