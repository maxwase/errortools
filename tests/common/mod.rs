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
