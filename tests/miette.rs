#![cfg(feature = "miette7")]

use core::fmt;

use errortools::{ManyErrors, WithContext};
use miette::Diagnostic;

const HELP: &str = "check the config file";

/// Test error that carries a help message.
#[derive(Debug)]
struct Helpful;

impl fmt::Display for Helpful {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("bad config")
    }
}

impl core::error::Error for Helpful {}

impl Diagnostic for Helpful {
    fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new(HELP))
    }
}

/// 1. Wrap a diagnostic with a context.
/// 2. Expect the help of the inner diagnostic.
#[test]
fn miette_help_forwards() {
    let error = WithContext::new("loading", Helpful);

    let help = error.help().map(|help| help.to_string());

    assert_eq!(help.as_deref(), Some(HELP));
}

/// 1. Build a group with two leaves and a nested group with one leaf.
/// 2. Expect `related()` to yield one item per leaf.
#[test]
fn miette_related_lists_leaves() {
    let mut nested = ManyErrors::default();
    nested.push(Helpful);
    let mut errors = ManyErrors::<Helpful, &str>::default();
    errors.push(Helpful);
    errors.push(Helpful);
    errors.push_group("nested", nested);

    let related = errors.related().map(Iterator::count);

    assert_eq!(related, Some(errors.len()));
}
