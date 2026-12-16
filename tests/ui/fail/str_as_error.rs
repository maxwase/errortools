//! A `&str` is not an error, so `context` is not available on it.

use errortools::ResultExt;

fn main() {
    let _ = Err::<(), &str>("x").context("ctx");
}
