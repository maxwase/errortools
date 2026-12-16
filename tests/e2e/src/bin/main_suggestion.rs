//! Returns an error with a hint from `main` rendered with `WithSuggestion`.

use std::fmt;

use errortools::{MainResult, Suggest, WithSuggestion};

#[derive(Debug, thiserror::Error)]
#[error("port 8080 is in use")]
struct PortInUse;

impl Suggest for PortInUse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("help: pass --port to pick another port")
    }
}

fn main() -> MainResult<(), PortInUse, WithSuggestion> {
    Err(PortInUse)?;
    Ok(())
}
