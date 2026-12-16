#![cfg(feature = "miette7")]

use core::fmt;

use errortools::{ManyErrors, WithContext};
use miette::{Diagnostic, LabeledSpan, SourceCode};

const HELP: &str = "check the config file";
const SOURCE: &str = "port = eighty";
const LABEL: &str = "expected a number";

/// Test error that carries a help message, a label and source code.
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

    fn labels(&self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> {
        Some(Box::new(core::iter::once(LabeledSpan::at(7..13, LABEL))))
    }

    fn source_code(&self) -> Option<&dyn SourceCode> {
        Some(&SOURCE)
    }
}

/// 1. Wrap a diagnostic with a context.
/// 2. Expect the help of the inner diagnostic.
/// 3. Expect the label of the inner diagnostic.
/// 4. Expect the source code of the inner diagnostic.
#[test]
fn miette_wrapped_diagnostic_forwards() {
    let error = WithContext::new("loading", Helpful);

    let help = error.help().map(|help| help.to_string());
    let labels: Vec<Option<String>> = error
        .labels()
        .into_iter()
        .flatten()
        .map(|label| label.label().map(str::to_owned))
        .collect();
    let source = error
        .source_code()
        .and_then(|source| source.read_span(&(0..SOURCE.len()).into(), 0, 0).ok())
        .map(|contents| String::from_utf8_lossy(contents.data()).into_owned());

    assert_eq!(help.as_deref(), Some(HELP));
    assert_eq!(labels, [Some(LABEL.to_owned())]);
    assert_eq!(source.as_deref(), Some(SOURCE));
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
