//! `()` is not an error, so `with_context` is not available on it.

use errortools::ResultExt;

fn main() {
    let _ = Err::<(), ()>(()).with_context("ctx");
}
