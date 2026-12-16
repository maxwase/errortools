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

/// Test error with a given message.
#[derive(Debug)]
struct Leaf(&'static str);

impl fmt::Display for Leaf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl core::error::Error for Leaf {}

impl Diagnostic for Leaf {}

/// 1. Build a group with two leaves and a nested group with one leaf, all with distinct messages.
/// 2. Expect `related()` to yield one item per leaf.
/// 3. Expect `related()` messages to equal `leaves()` messages in order.
#[test]
fn miette_related_lists_leaves() {
    let mut nested = ManyErrors::default();
    nested.push(Leaf("c"));
    let mut errors = ManyErrors::<Leaf, &str>::default();
    errors.push(Leaf("a"));
    errors.push(Leaf("b"));
    errors.push_group("nested", nested);

    let related: Vec<String> = errors
        .related()
        .into_iter()
        .flatten()
        .map(|diagnostic| diagnostic.to_string())
        .collect();
    let leaves: Vec<String> = errors.leaves().map(ToString::to_string).collect();

    assert_eq!(related.len(), errors.len());
    assert_eq!(related, leaves);
}
