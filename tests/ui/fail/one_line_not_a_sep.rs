//! A type that is not a separator fails as the `OneLine` separator.

use errortools::{ErrorExt, OneLine};

#[derive(Debug, thiserror::Error)]
#[error("boom")]
struct Boom;

fn main() {
    let _ = Boom.formatted::<OneLine<String>>();
}
