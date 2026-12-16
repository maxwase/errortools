//! `sources`, `ErrorExt` and the chain strategies.

mod common;

use std::{error::Error, fmt, io};

use errortools::{
    AsDisplay, ColonSpace, ErrorExt, Formatted, NewLine, OneLine, Sep, Then, sources,
};

use common::{Msg, msg};

/// An error that wraps an `io::Error` as its source.
#[derive(Debug, thiserror::Error)]
#[error("load failed")]
struct LoadError(#[source] io::Error);

/// Separator that writes `" -> "`.
struct Arrow;

impl Sep for Arrow {
    const SEP: &'static str = " -> ";
}

/// 1. Build `msg(["a", "b"])`.
/// 2. Take the second item of `sources`.
/// 3. Downcast it to `Msg` and expect text `"b"`.
#[test]
fn sources_items_downcast() {
    let error = msg(&["a", "b"]);

    let second = sources(&error).nth(1).unwrap();

    assert_eq!(second.downcast_ref::<Msg>().unwrap().text, "b");
}

/// 1. Wrap a `NotFound` `io::Error` in `LoadError`.
/// 2. Expect `find_source::<io::Error>()` to return it with kind `NotFound`.
/// 3. Expect `contains::<fmt::Error>()` to be false.
#[test]
fn find_source_finds_inner_io() {
    let error = LoadError(io::Error::from(io::ErrorKind::NotFound));

    let found = error.find_source::<io::Error>().unwrap();

    assert_eq!(found.kind(), io::ErrorKind::NotFound);
    assert!(!error.contains::<fmt::Error>());
}

/// Expect the root cause of `msg(["a", "b", "c"])` to display as `"c"`.
#[test]
fn root_cause_is_last() {
    assert_eq!(msg(&["a", "b", "c"]).root_cause().to_string(), "c");
}

/// Render `msg(["a\nb", "c"])` with `one_line` and expect `"a\\nb: c"`.
#[test]
fn one_line_escapes_newlines() {
    assert_eq!(msg(&["a\nb", "c"]).one_line().to_string(), "a\\nb: c");
}

/// Render `msg(["a\r\nb", "c"])` with `one_line` and expect `"a\\r\\nb: c"`.
#[test]
fn one_line_escapes_carriage_returns() {
    assert_eq!(msg(&["a\r\nb", "c"]).one_line().to_string(), "a\\r\\nb: c");
}

/// Render `msg(["a", "b"])` through `OneLine<Arrow>` and expect `"a -> b"`.
#[test]
fn one_line_custom_sep() {
    let rendered = msg(&["a", "b"]).formatted::<OneLine<Arrow>>().to_string();

    assert_eq!(rendered, "a -> b");
}

/// Render each chain with `pretty` and expect the std `Report::pretty(true)` text.
#[test]
fn pretty_matches_std_report() {
    struct TestCase {
        name: &'static str,
        chain: &'static [&'static str],
        expected: &'static str,
    }

    let test_cases = [
        TestCase {
            name: "one source",
            chain: &["top", "mid"],
            expected: "top\n\nCaused by:\n      mid",
        },
        TestCase {
            name: "two sources, multi-line",
            chain: &["top", "mid\nline2", "root"],
            expected: "top\n\nCaused by:\n   0: mid\n      line2\n   1: root",
        },
        TestCase {
            name: "no source",
            chain: &["top"],
            expected: "top",
        },
        TestCase {
            name: "blank line in a source",
            chain: &["top", "mid\n\nafter"],
            expected: "top\n\nCaused by:\n      mid\n      \n      after",
        },
    ];

    for test_case in test_cases {
        assert_eq!(
            msg(test_case.chain).pretty().to_string(),
            test_case.expected,
            "Test case: {}",
            test_case.name
        );
    }
}

/// 1. Box `msg(["a", "b"])` as `Box<dyn Error + Send + Sync>`.
/// 2. Render the unsized error with `one_line`, `chain` and `pretty`.
/// 3. Expect the same text as for the sized error.
#[test]
fn renderers_work_on_boxed_dyn() {
    let boxed: Box<dyn Error + Send + Sync> = Box::new(msg(&["a", "b"]));

    assert_eq!((*boxed).one_line().to_string(), "a: b");
    assert_eq!((*boxed).chain().to_string(), "a\n└─ b");
    assert_eq!((*boxed).pretty().to_string(), "a\n\nCaused by:\n      b");
}

/// 1. Render `"x"` and `msg(["a", "b"])` with `{:>10}` through `AsDisplay`, a tuple, a top-level `Then` and `one_line`.
/// 2. Expect no padding.
#[test]
fn renderers_ignore_formatter_flags() {
    struct TestCase {
        name: &'static str,
        rendered: String,
        expected: &'static str,
    }

    let error = msg(&["a", "b"]);
    let test_cases = [
        TestCase {
            name: "as display",
            rendered: format!("{:>10}", Formatted::<_, AsDisplay>::new("x")),
            expected: "x",
        },
        TestCase {
            name: "tuple",
            rendered: format!(
                "{:>10}",
                Formatted::<_, (AsDisplay, ColonSpace, AsDisplay)>::new("x")
            ),
            expected: "x: x",
        },
        TestCase {
            name: "top-level then",
            rendered: format!("{:>10}", Formatted::<_, Then<NewLine, AsDisplay>>::new("x")),
            expected: "\nx",
        },
        TestCase {
            name: "one_line",
            rendered: format!("{:>10}", error.one_line()),
            expected: "a: b",
        },
        TestCase {
            name: "one_line debug",
            rendered: format!("{:>10?}", error.one_line()),
            expected: "a: b",
        },
    ];

    for test_case in test_cases {
        assert_eq!(
            test_case.rendered, test_case.expected,
            "Test case: {}",
            test_case.name
        );
    }
}
