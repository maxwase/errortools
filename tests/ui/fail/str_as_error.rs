//! A `&str` is not an error, so `with_context` is not available on it.

use errortools::ResultExt;

fn main() {
    let _ = Err::<(), &str>("x").with_context("ctx");
}
