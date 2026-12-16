//! A downstream `Sep` works as a tuple element.

use errortools::{AsDisplay, Formatted, Sep};

struct Arrow;

impl Sep for Arrow {
    const SEP: &'static str = " -> ";
}

fn main() {
    let rendered = Formatted::<_, (AsDisplay, Arrow, AsDisplay)>::new("x").to_string();
    assert_eq!(rendered, "x -> x");
}
