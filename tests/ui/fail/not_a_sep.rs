//! A type with no `Format` impl fails as a strategy.

use errortools::Formatted;

fn main() {
    let _ = format!("{}", Formatted::<_, String>::new("x"));
}
