//! Returns an error whose type has an empty `Exit` impl.

use errortools::exit::{Exit, ExitResult};

#[derive(Debug, thiserror::Error)]
#[error("something failed")]
struct Failed;

impl Exit for Failed {}

fn main() -> ExitResult<(), Failed> {
    Err(Failed)?;
    Ok(())
}
