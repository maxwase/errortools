//! `Serialize` and `Deserialize` for `ManyErrors` and `Node`.
#![cfg(all(feature = "serde", feature = "alloc"))]

use errortools::ManyErrors;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

const DISK_FULL: &str = "disk full";
const BAD_PORT: &str = "bad port";

/// A serde leaf error.
#[derive(Debug, PartialEq, thiserror::Error, Serialize, Deserialize)]
#[error("{message}")]
struct Leaf {
    message: String,
}

/// Top-level TOML table that holds a collection.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(bound(serialize = "L: Serialize", deserialize = "L: Deserialize<'de>"))]
struct Report<L> {
    errors: ManyErrors<Leaf, L>,
}

/// Builds a leaf with `message`.
fn leaf(message: &str) -> Leaf {
    Leaf {
        message: message.to_owned(),
    }
}

/// Serializes `errors` to TOML inside a [`Report`] and reads it back.
fn toml_round_trip<L>(errors: ManyErrors<Leaf, L>) -> ManyErrors<Leaf, L>
where
    L: Serialize + DeserializeOwned,
{
    let text = toml::to_string(&Report { errors }).unwrap();
    toml::from_str::<Report<L>>(&text).unwrap().errors
}

/// A labelled collection and its JSON text.
struct TestCase {
    name: &'static str,
    errors: fn() -> ManyErrors<Leaf, String>,
    json: &'static str,
}

/// 1. Serialize each labelled collection to JSON and expect the exact text.
/// 2. Deserialize the JSON and expect a collection equal to the original.
/// 3. Round-trip the collection through TOML and expect it equal to the original.
#[test]
fn labelled_round_trip() {
    let test_cases = [
        TestCase {
            name: "leaves",
            errors: || ManyErrors::from_iter([leaf(DISK_FULL), leaf(BAD_PORT)]),
            json: r#"[{"leaf":{"message":"disk full"}},{"leaf":{"message":"bad port"}}]"#,
        },
        TestCase {
            name: "leaf and group",
            errors: || {
                let mut errors = ManyErrors::default();
                errors.push(leaf(DISK_FULL));
                errors.push_group("config".to_owned(), ManyErrors::from_iter([leaf(BAD_PORT)]));
                errors
            },
            json: r#"[{"leaf":{"message":"disk full"}},{"group":["config",[{"leaf":{"message":"bad port"}}]]}]"#,
        },
    ];

    for test_case in test_cases {
        let errors = (test_case.errors)();

        let json = serde_json::to_string(&errors).unwrap();
        assert_eq!(json, test_case.json, "Test case: {}", test_case.name);

        let from_json: ManyErrors<Leaf, String> = serde_json::from_str(&json).unwrap();
        assert_eq!(from_json, errors, "Test case: {}", test_case.name);

        assert_eq!(
            toml_round_trip((test_case.errors)()),
            errors,
            "Test case: {}",
            test_case.name
        );
    }
}

/// 1. Build a `ManyErrors<Leaf>` with the default `!` label.
/// 2. Round-trip it through JSON and through TOML.
/// 3. Expect both results equal to the original.
#[test]
fn unlabelled_round_trip() {
    let errors = || ManyErrors::<Leaf>::from_iter([leaf(DISK_FULL), leaf(BAD_PORT)]);

    let json = serde_json::to_string(&errors()).unwrap();
    let from_json: ManyErrors<Leaf> = serde_json::from_str(&json).unwrap();

    assert_eq!(from_json, errors());
    assert_eq!(toml_round_trip(errors()), errors());
}

/// 1. Deserialize JSON with a leaf and an empty group.
/// 2. Expect a collection with only the leaf.
#[test]
fn deserialize_drops_empty_groups() {
    let json = r#"[{"leaf":{"message":"disk full"}},{"group":["config",[]]}]"#;

    let errors: ManyErrors<Leaf, String> = serde_json::from_str(json).unwrap();

    assert_eq!(errors, ManyErrors::from_iter([leaf(DISK_FULL)]));
}
