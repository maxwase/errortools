//! A type that is neither a strategy nor a separator fails as a strategy.

use errortools::Formatted;

fn main() {
    let _ = format!("{}", Formatted::<_, String>::new("x"));
}
