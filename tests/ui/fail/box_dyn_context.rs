//! `Box<dyn Error + Send + Sync>` does not implement `Error`, so `with_context` is not available on it.

use std::error::Error;

use errortools::ResultExt;

fn main() {
    let boxed: Box<dyn Error + Send + Sync> = "x".into();
    let _ = Err::<(), _>(boxed).with_context("ctx");
}
