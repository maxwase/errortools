//! Golden snapshots of every strategy over the shared fixtures.

mod common;

use errortools::{Formatted, OneLine};

use common::chain_fixtures;

/// Asserts `rendered` against the snapshot `tests/snapshots/{name}.snap`.
fn golden(name: &str, rendered: String) {
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path("snapshots");
    settings.set_prepend_module_to_snapshot(false);
    settings.bind(|| insta::assert_snapshot!(name, rendered));
}

/// Render every chain fixture with `OneLine` and compare it to its snapshot.
#[test]
fn chain_one_line_baseline() {
    for (name, error) in chain_fixtures() {
        golden(
            &format!("{name}.one_line"),
            Formatted::<_, OneLine>::new(error).to_string(),
        );
    }
}
