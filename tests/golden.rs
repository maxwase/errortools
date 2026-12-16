//! Golden snapshots of every strategy over the shared fixtures.

mod common;

use errortools::{Ascii, Chain, ErrorExt};

use common::chain_fixtures;

/// Asserts `rendered` against the snapshot `tests/snapshots/{name}.snap`.
fn golden(name: &str, rendered: String) {
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path("snapshots");
    settings.set_prepend_module_to_snapshot(false);
    settings.bind(|| insta::assert_snapshot!(name, rendered));
}

/// Render every chain fixture with `one_line` and compare it to its snapshot.
#[test]
fn chain_one_line_baseline() {
    for (name, error) in chain_fixtures() {
        golden(&format!("{name}.one_line"), error.one_line().to_string());
    }
}

/// Render every chain fixture with `chain`, `Chain<Ascii>` and `pretty` and compare each to its snapshot.
#[test]
fn chain_multi_line_strategies() {
    for (name, error) in chain_fixtures() {
        golden(&format!("{name}.chain"), error.chain().to_string());
        golden(
            &format!("{name}.chain_ascii"),
            error.formatted::<Chain<Ascii>>().to_string(),
        );
        golden(&format!("{name}.pretty"), error.pretty().to_string());
    }
}

/// Render every chain fixture with `Json` and compare it to its snapshot.
#[cfg(feature = "json")]
#[test]
fn chain_json() {
    for (name, error) in chain_fixtures() {
        golden(
            &format!("{name}.json"),
            error.formatted::<errortools::Json>().to_string(),
        );
    }
}

/// Render every many fixture with `Joined`, `Tree`, `Tree<Ascii>`, `List` and `Bullets` and compare each to its snapshot.
#[cfg(feature = "alloc")]
#[test]
fn many_strategies() {
    use errortools::{Bullets, Joined, List, Tree};

    for (name, errors) in common::many_fixtures() {
        golden(
            &format!("{name}.joined"),
            errors.formatted::<Joined>().to_string(),
        );
        golden(
            &format!("{name}.tree"),
            errors.formatted::<Tree>().to_string(),
        );
        golden(
            &format!("{name}.tree_ascii"),
            errors.formatted::<Tree<Ascii>>().to_string(),
        );
        golden(
            &format!("{name}.list"),
            errors.formatted::<List>().to_string(),
        );
        golden(
            &format!("{name}.bullets"),
            errors.formatted::<Bullets>().to_string(),
        );
    }
}
