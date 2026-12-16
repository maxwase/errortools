//! Shared fixtures for integration tests.
#![allow(dead_code)]

use std::{error::Error, fmt};

/// An error with a static message and an optional source.
#[derive(Debug)]
pub struct Msg {
    pub text: &'static str,
    pub source: Option<Box<Msg>>,
}

impl fmt::Display for Msg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text)
    }
}

/// Returns the inner `Msg`, not the `Box`, so sources downcast to `Msg`.
impl Error for Msg {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source
            .as_deref()
            .map(|source| source as &(dyn Error + 'static))
    }
}

/// Builds a chain of [`Msg`] errors, outermost message first.
pub fn msg(chain: &[&'static str]) -> Msg {
    let (last, rest) = chain.split_last().expect("chain must not be empty");
    let root = Msg {
        text: last,
        source: None,
    };
    rest.iter().rev().fold(root, |source, text| Msg {
        text,
        source: Some(Box::new(source)),
    })
}

/// Named chain fixtures covering line breaks, empty messages and Unicode.
pub fn chain_fixtures() -> Vec<(&'static str, Msg)> {
    vec![
        ("single", msg(&["top"])),
        ("chain3", msg(&["top", "mid", "root"])),
        (
            "multiline",
            msg(&["top line1\nline2", "mid\n\nafter blank", "root"]),
        ),
        ("trailing_nl", msg(&["top\n", "root"])),
        ("empty_msg", msg(&["top", "", "root"])),
        ("crlf", msg(&["top\r\nsecond", "root"])),
        ("unicode", msg(&["δ — 日本", "root"])),
    ]
}

/// Builds a collection from `leaves` and `groups`, leaves first.
#[cfg(feature = "alloc")]
fn many(
    leaves: impl IntoIterator<Item = Msg>,
    groups: impl IntoIterator<Item = (&'static str, errortools::ManyErrors<Msg, &'static str>)>,
) -> errortools::ManyErrors<Msg, &'static str> {
    let mut errors: errortools::ManyErrors<Msg, &'static str> = leaves.into_iter().collect();
    groups
        .into_iter()
        .for_each(|(label, group)| errors.push_group(label, group));
    errors
}

/// Named `ManyErrors` fixtures covering nesting, single-child groups and line breaks.
#[cfg(feature = "alloc")]
pub fn many_fixtures() -> Vec<(&'static str, errortools::ManyErrors<Msg, &'static str>)> {
    let mut nested_groups = many(
        [],
        [(
            "us-east-1",
            many(
                [
                    msg(&["i-0a1", "connection timed out"]),
                    msg(&["i-0b2", "connection refused"]),
                ],
                [],
            ),
        )],
    );
    nested_groups.push(msg(&["eu-west-1", "quota exceeded"]));

    let mut level_two = many(
        [msg(&["b1"])],
        [("c", many([msg(&["c1"]), msg(&["c2"])], []))],
    );
    level_two.push(msg(&["b2"]));
    let mut deep_nested = many([], [("a", many([msg(&["a1"])], [("b", level_two)]))]);
    deep_nested.push(msg(&["z"]));

    vec![
        ("empty", many([], [])),
        ("one_leaf", many([msg(&["disk full"])], [])),
        ("two_leaves", many([msg(&["first"]), msg(&["second"])], [])),
        ("leaf_with_chain", many([msg(&["a.toml", "disk full"])], [])),
        ("nested_groups", nested_groups),
        ("deep_nested", deep_nested),
        (
            "single_child_group",
            many([], [("config", many([msg(&["missing key"])], []))]),
        ),
        (
            "multiline_leaf",
            many([msg(&["line1\n\nline3", "cause"]), msg(&["after"])], []),
        ),
        (
            "crlf_leaf",
            many([msg(&["first\r\nsecond"]), msg(&["other"])], []),
        ),
    ]
}
