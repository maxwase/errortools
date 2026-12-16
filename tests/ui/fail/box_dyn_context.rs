//! `Box<dyn Error + Send + Sync>` does not implement `Error`, so `context` is not available on it.

use std::error::Error;

use errortools::ResultExt;

fn main() {
    let boxed: Box<dyn Error + Send + Sync> = "x".into();
    let _ = Err::<(), _>(boxed).context("ctx");
}
