//! The `ManyErrors` model and the `ResultIteratorExt` collectors.
#![cfg(feature = "alloc")]

mod common;

use errortools::{ManyErrors, Node, ResultIteratorExt};

use common::{Msg, msg};

/// Returns the texts of the leaves of `errors`, depth first.
fn leaf_texts<L>(errors: &ManyErrors<Msg, L>) -> Vec<&'static str> {
    errors.leaves().map(|leaf| leaf.text).collect()
}

/// Builds a flat collection with one leaf per text.
fn flat(texts: &[&'static str]) -> ManyErrors<Msg, &'static str> {
    texts.iter().map(|text| msg(&[text])).collect()
}

/// 1. Push leaves "a" and "b".
/// 2. Push a group with leaves "c", "d" and "e".
/// 3. Expect `len()` 5 and `is_empty()` false.
#[test]
fn len_counts_leaves_recursively() {
    let mut errors = flat(&["a", "b"]);
    errors.push_group("group", flat(&["c", "d", "e"]));

    assert_eq!(errors.len(), 5);
    assert!(!errors.is_empty());
}

/// 1. Push an empty group with `push_group`.
/// 2. Push an empty group with `push_node`.
/// 3. Expect no nodes, `len()` 0 and `is_empty()` true.
#[test]
fn empty_group_ignored() {
    let mut errors = ManyErrors::<Msg, &str>::default();
    errors.push_group("first", ManyErrors::default());
    errors.push_node(Node::Group("second", ManyErrors::default()));

    assert_eq!(errors.nodes().count(), 0);
    assert_eq!(errors.len(), 0);
    assert!(errors.is_empty());
}

/// 1. Build `ManyErrors::new()` with no type annotation.
/// 2. Push an `io::Error`.
/// 3. Expect `len()` 1.
#[test]
fn new_infers_without_annotations() {
    let mut errors = ManyErrors::new();
    errors.push(std::io::Error::other("x"));

    assert_eq!(errors.len(), 1);
}

/// 1. Check `Ok(1)` and expect `Some(1)`.
/// 2. Check `Err("bad")` and expect `None`.
/// 3. Expect the leaves to be `["bad"]`.
#[test]
fn check_records_err_returns_ok() {
    let mut errors = ManyErrors::new();

    assert_eq!(errors.check(Ok::<_, Msg>(1)), Some(1));
    assert_eq!(errors.check(Err::<i32, _>(msg(&["bad"]))), None);
    assert_eq!(leaf_texts(&errors), ["bad"]);
}

/// 1. Collect only `Ok` items with `collect_all` and expect `Ok` with all values.
/// 2. Collect a mix with `collect_all` and expect `Err` with every error, in order.
#[test]
fn collect_all_ok_and_err() {
    let all_ok: Result<Vec<i32>, ManyErrors<Msg>> = [Ok(1), Ok(2)].into_iter().collect_all();
    assert_eq!(all_ok.unwrap(), [1, 2]);

    let mixed: Result<Vec<i32>, ManyErrors<Msg>> =
        [Ok(1), Err(msg(&["a"])), Ok(2), Err(msg(&["b"]))]
            .into_iter()
            .collect_all();
    assert_eq!(leaf_texts(&mixed.unwrap_err()), ["a", "b"]);
}

/// 1. Partition a mix of `Ok` and `Err` items with `partition_results`.
/// 2. Expect every `Ok` value and every error, each in order.
#[test]
fn partition_results_splits() {
    let (values, errors): (Vec<i32>, _) = [Ok(1), Err(msg(&["a"])), Ok(2), Err(msg(&["b"]))]
        .into_iter()
        .partition_results();

    assert_eq!(values, [1, 2]);
    assert_eq!(leaf_texts(&errors), ["a", "b"]);
}

/// 1. Push leaf "a".
/// 2. Push a group with leaf "b" and a nested group with leaf "c".
/// 3. Push leaf "d".
/// 4. Expect the leaves `["a", "b", "c", "d"]`.
#[test]
fn leaves_depth_first_order() {
    let mut inner = flat(&["b"]);
    inner.push_group("nested", flat(&["c"]));

    let mut errors = flat(&["a"]);
    errors.push_group("outer", inner);
    errors.push(msg(&["d"]));

    assert_eq!(leaf_texts(&errors), ["a", "b", "c", "d"]);
}

/// 1. Call `into_result` on an empty collection and expect `Ok`.
/// 2. Call `into_result` on a collection with one leaf and expect `Err` holding it.
#[test]
fn into_result_err_iff_nonempty() {
    assert_eq!(ManyErrors::<Msg>::new().into_result(1).ok(), Some(1));

    let errors = flat(&["a"]).into_result(1).unwrap_err();
    assert_eq!(leaf_texts(&errors), ["a"]);
}

static_assertions::assert_impl_all!(
    ManyErrors<std::fmt::Error>: Clone, PartialEq, Eq, std::hash::Hash, std::fmt::Debug, Default
);
static_assertions::assert_impl_all!(
    Node<std::fmt::Error>: Clone, PartialEq, Eq, std::hash::Hash, std::fmt::Debug
);
