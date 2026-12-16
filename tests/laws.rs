//! Contract law checks over generated chains.

mod common;

use errortools::ErrorExt;
use proptest::prelude::*;

/// An error with an owned message and an optional source.
#[derive(Debug, thiserror::Error)]
#[error("{text}")]
struct Owned {
    text: String,
    #[source]
    source: Option<Box<Owned>>,
}

/// Builds a chain of [`Owned`] errors, outermost message first.
fn owned(chain: &[String]) -> Owned {
    let (last, rest) = chain.split_last().expect("chain must not be empty");
    let root = Owned {
        text: last.clone(),
        source: None,
    };
    rest.iter().rev().fold(root, |source, text| Owned {
        text: text.clone(),
        source: Some(Box::new(source)),
    })
}

/// Chains of 1 to 4 messages built from lowercase letters, spaces, `\n` and `\r`.
fn chains() -> impl Strategy<Value = Vec<String>> {
    proptest::collection::vec("[a-z \n\r]{0,12}", 1..=4)
}

/// Unicode glyph that starts a child message in `chain` output.
const LAST: &str = "└─ ";
/// Unicode glyph that indents under a child in `chain` output.
const GAP: &str = "   ";

/// Pairs each trimmed message line with the prefix `chain` puts before it.
fn chain_lines(chain: &[String]) -> Vec<(String, &str)> {
    chain
        .iter()
        .enumerate()
        .flat_map(|(depth, message)| {
            message
                .split('\n')
                .enumerate()
                .map(move |(line_index, line)| {
                    let prefix = match (depth, line_index) {
                        (0, _) => String::new(),
                        (_, 0) => GAP.repeat(depth - 1) + LAST,
                        _ => GAP.repeat(depth),
                    };
                    (prefix, line.trim_end())
                })
        })
        .collect()
}

proptest! {
    /// 1. Render a generated chain with `one_line`.
    /// 2. Expect no `\n` and no `\r` in the output.
    #[test]
    fn law_one_line_single_line(chain in chains()) {
        let rendered = owned(&chain).one_line().to_string();

        prop_assert!(!rendered.contains(['\n', '\r']), "{rendered:?}");
    }

    /// 1. Render a generated chain with `chain`.
    /// 2. Split every message on `\n` and trim each line's end.
    /// 3. Strip the glyph prefix from each output line.
    /// 4. Expect the stripped output lines to equal the trimmed message lines in order.
    #[test]
    fn law_no_data_loss_chain(chain in chains()) {
        let rendered = owned(&chain).chain().to_string();
        let expected = chain_lines(&chain);

        prop_assert_eq!(rendered.split('\n').count(), expected.len(), "{:?}", rendered);
        for (output_line, (prefix, line)) in rendered.split('\n').zip(expected) {
            let stripped = output_line
                .strip_prefix(prefix.as_str())
                .or_else(|| (output_line == prefix.trim_end()).then_some(""));
            prop_assert_eq!(stripped, Some(line), "{:?}", rendered);
        }
    }

    /// 1. Render a generated chain with `chain`.
    /// 2. Expect no output line to end in a space.
    #[test]
    fn law_no_trailing_ws(chain in chains()) {
        let rendered = owned(&chain).chain().to_string();

        prop_assert!(rendered.split('\n').all(|line| !line.ends_with(' ')), "{rendered:?}");
    }

    /// 1. Render a generated chain with `chain`.
    /// 2. Split the output on `\n`.
    /// 3. Expect no line to end in `\r`.
    #[test]
    fn law_chain_no_carriage_return(chain in chains()) {
        let rendered = owned(&chain).chain().to_string();

        prop_assert!(rendered.split('\n').all(|line| !line.ends_with('\r')), "{rendered:?}");
    }
}

#[cfg(feature = "json")]
proptest! {
    /// 1. Render a generated chain with `Json`.
    /// 2. Parse the output as JSON.
    /// 3. Expect `error` to be the first message and `error.sources` the rest.
    #[test]
    fn law_json_roundtrips(chain in chains()) {
        let rendered = owned(&chain).formatted::<errortools::Json>().to_string();
        let parsed = serde_json::from_str::<serde_json::Value>(&rendered)?;
        let Some((top, rest)) = chain.split_first() else {
            return Err(TestCaseError::fail("empty chain"));
        };

        prop_assert_eq!(&parsed["error"], &serde_json::json!(top), "{}", rendered);
        prop_assert_eq!(&parsed["error.sources"], &serde_json::json!(rest), "{}", rendered);
        prop_assert!(!rendered.contains('\n'), "{}", rendered);
    }
}

/// Shape of a generated `ManyErrors`: leaves hold messages, groups hold children.
#[cfg(feature = "alloc")]
#[derive(Debug, Clone)]
enum Shape {
    Leaf(String),
    Group(Vec<Shape>),
}

/// Trees of depth at most 3 with at most 4 children per group; some groups are empty.
#[cfg(feature = "alloc")]
fn shapes(message: &'static str) -> impl Strategy<Value = Vec<Shape>> {
    let leaf = message.prop_map(Shape::Leaf);
    let node = leaf.prop_recursive(3, 64, 4, |inner| {
        proptest::collection::vec(inner, 0..=4).prop_map(Shape::Group)
    });
    proptest::collection::vec(node, 0..=4)
}

/// A built `ManyErrors` with the labels of its non-empty and empty groups.
#[cfg(feature = "alloc")]
struct Built {
    errors: errortools::ManyErrors<Owned, String>,
    labels: Vec<String>,
    empty_labels: Vec<String>,
}

/// Builds `shapes` into a `ManyErrors`, prefixing each leaf with `<lN>` and labelling each group `<gN>` after its children.
#[cfg(feature = "alloc")]
fn build(shapes: &[Shape]) -> Built {
    let mut leaves = 0;
    let mut labels = Vec::new();
    let mut empty_labels = Vec::new();
    let errors = build_level(shapes, &mut leaves, &mut labels, &mut empty_labels);

    Built {
        errors,
        labels,
        empty_labels,
    }
}

/// Builds one level of `shapes`, numbering leaves and recording each group label as non-empty or empty.
#[cfg(feature = "alloc")]
fn build_level(
    shapes: &[Shape],
    leaves: &mut usize,
    labels: &mut Vec<String>,
    empty_labels: &mut Vec<String>,
) -> errortools::ManyErrors<Owned, String> {
    let mut errors = errortools::ManyErrors::default();

    for shape in shapes {
        match shape {
            Shape::Leaf(text) => {
                errors.push(owned(&[format!("<l{leaves}>{text}")]));
                *leaves += 1;
            }
            Shape::Group(children) => {
                let group = build_level(children, leaves, labels, empty_labels);
                let label = format!("<g{}>", labels.len() + empty_labels.len());
                if group.is_empty() {
                    empty_labels.push(label.clone());
                } else {
                    labels.push(label.clone());
                }
                errors.push_group(label, group);
            }
        }
    }

    errors
}

/// Renders `errors` with `Joined`, `Tree`, `List` and `Bullets`, each paired with its name.
#[cfg(feature = "alloc")]
fn render_all(errors: &errortools::ManyErrors<Owned, String>) -> [(&'static str, String); 4] {
    use errortools::{Bullets, Joined, List, Tree};

    [
        ("joined", errors.formatted::<Joined>().to_string()),
        ("tree", errors.formatted::<Tree>().to_string()),
        ("list", errors.formatted::<List>().to_string()),
        ("bullets", errors.formatted::<Bullets>().to_string()),
    ]
}

#[cfg(feature = "alloc")]
/// One named rendering checked by a law.
struct TestCase {
    name: &'static str,
    rendered: String,
}

#[cfg(feature = "alloc")]
proptest! {
    /// 1. Render a generated `ManyErrors` with every strategy.
    /// 2. Expect `no errors` when `len()` is 0.
    /// 3. Otherwise expect the first line to start with the exact header `{len} error:` or `{len} errors:`.
    #[test]
    fn law_header_counts_leaves(shapes in shapes("[a-z]{1,6}")) {
        let errors = build(&shapes).errors;
        let n = errors.len();
        let header = format!("{n} error{}:", if n == 1 { "" } else { "s" });

        for (name, rendered) in render_all(&errors) {
            if n == 0 {
                prop_assert_eq!(&rendered, "no errors", "{}", name);
                continue;
            }
            let Some(first_line) = rendered.lines().next() else {
                return Err(TestCaseError::fail(format!("{name}: empty output")));
            };
            prop_assert!(first_line.starts_with(&header), "{}: {:?}", name, rendered);
        }
    }

    /// 1. Render a generated `ManyErrors` with every strategy.
    /// 2. Expect every leaf message (unique through its `<lN>` prefix) and every non-empty group label in each output.
    /// 3. Expect no empty group label in any output.
    #[test]
    fn law_no_data_loss_many(shapes in shapes("[a-z]{1,6}")) {
        let built = build(&shapes);

        for (name, rendered) in render_all(&built.errors) {
            for leaf in built.errors.leaves() {
                prop_assert!(rendered.contains(&leaf.text), "{}: {:?} in {:?}", name, leaf.text, rendered);
            }
            for label in &built.labels {
                prop_assert!(rendered.contains(label), "{}: {:?} in {:?}", name, label, rendered);
            }
            for label in &built.empty_labels {
                prop_assert!(!rendered.contains(label), "{}: {:?} in {:?}", name, label, rendered);
            }
        }
    }

    /// 1. Render a generated `ManyErrors` whose messages hold `\n` and `\r` with `Joined`.
    /// 2. Expect no `\n` and no `\r` in the output.
    #[test]
    fn law_joined_single_line(shapes in shapes("[a-z\n\r]{1,6}")) {
        let errors = build(&shapes).errors;
        let rendered = errors.formatted::<errortools::Joined>().to_string();

        prop_assert!(!rendered.contains(['\n', '\r']), "{rendered:?}");
    }

    /// 1. Render a generated `ManyErrors` whose messages hold spaces, `\n` and `\r` with `Tree`, `List` and `Bullets`.
    /// 2. Split each output on `\n`.
    /// 3. Expect no line to end in whitespace.
    #[test]
    fn law_no_trailing_ws_many(shapes in shapes("[a-z \n\r]{0,6}")) {
        use errortools::{Bullets, List, Tree};

        let errors = build(&shapes).errors;
        let test_cases: [TestCase; 3] = [
            TestCase { name: "tree", rendered: errors.formatted::<Tree>().to_string() },
            TestCase { name: "list", rendered: errors.formatted::<List>().to_string() },
            TestCase { name: "bullets", rendered: errors.formatted::<Bullets>().to_string() },
        ];

        for test_case in test_cases {
            prop_assert!(
                test_case.rendered.split('\n').all(|line| !line.ends_with(char::is_whitespace)),
                "Test case: {}",
                test_case.name
            );
        }
    }
}
