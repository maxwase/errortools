//! `Detached` snapshots of chains and `ManyErrors` trees.
#![cfg(feature = "alloc")]

mod common;

use errortools::{Detached, ErrorExt, Tree};

use common::{chain_fixtures, many_fixtures};

static_assertions::assert_impl_all!(Detached: Send, Sync);

/// 1. Detach every chain fixture.
/// 2. Expect `one_line`, `chain` and `pretty` of the snapshot to equal those of the original.
#[test]
fn detach_preserves_every_strategy() {
    for (name, error) in chain_fixtures() {
        let detached = error.detach();
        assert_eq!(
            detached.one_line().to_string(),
            error.one_line().to_string(),
            "Test case: {name}"
        );
        assert_eq!(
            detached.chain().to_string(),
            error.chain().to_string(),
            "Test case: {name}"
        );
        assert_eq!(
            detached.pretty().to_string(),
            error.pretty().to_string(),
            "Test case: {name}"
        );
    }
}

/// 1. Detach each leaf of every many fixture.
/// 2. Expect the `Tree` rendering to equal that of the original.
#[test]
fn detach_each_preserves_tree() {
    for (name, errors) in many_fixtures() {
        let detached = errors.detach_each();
        assert_eq!(
            detached.formatted::<Tree>().to_string(),
            errors.formatted::<Tree>().to_string(),
            "Test case: {name}"
        );
    }
}

/// 1. Detach a three-message chain.
/// 2. Expect each source to downcast to `Detached` and the root cause to hold the last message.
#[test]
fn detach_sources_downcast() {
    let detached = common::msg(&["a", "b", "c"]).detach();

    assert_eq!(
        errortools::sources(&detached).last().unwrap().to_string(),
        "c"
    );
    assert!(errortools::sources(&detached).all(|source| source.is::<Detached>()));
}
