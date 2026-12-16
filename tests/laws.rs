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
