//! A type that is neither a strategy nor a separator fails inside a tuple.

use errortools::{AsDisplay, Formatted};

fn main() {
    let _ = format!("{}", Formatted::<_, (AsDisplay, String)>::new("x"));
}
