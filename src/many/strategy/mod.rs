//! Strategies that render a [`ManyErrors`]: [`Joined`], [`Tree`], [`List`]
//! and [`Bullets`].
//!
//! Every strategy starts with a header that counts the leaves, `1 error` or
//! `N errors`, and writes `no errors` for an empty collection. A group with
//! one child renders as `label: child`; a larger group renders as
//! `label (N errors)` followed by its children.

mod bullets;
mod joined;
mod list;
mod rows;
mod tree;

use core::fmt::{self, Display, Write};

pub use bullets::Bullets;
pub use joined::Joined;
pub use list::List;
pub use tree::Tree;

use super::{ManyErrors, Node};

/// Written for a collection with no leaves.
const NO_ERRORS: &str = "no errors";

/// Displays `1 error` or `{count} errors`.
fn count(count: usize) -> impl Display {
    fmt::from_fn(move |f| match count {
        1 => f.write_str("1 error"),
        _ => write!(f, "{count} errors"),
    })
}

/// Displays `label` followed by `sep`, or nothing when `label` writes nothing.
///
/// Runs `label`'s `Display` twice: once to probe for emptiness, once to write.
fn labelled<'a, L: Display + ?Sized>(label: &'a L, sep: &'a str) -> impl Display + use<'a, L> {
    fmt::from_fn(move |f| {
        if writes_nothing(label) {
            return Ok(());
        }

        write!(f, "{label}{sep}")
    })
}

/// Returns whether `value` displays as the empty string.
fn writes_nothing(value: &(impl Display + ?Sized)) -> bool {
    /// A [`Write`] that fails on the first non-empty write.
    struct Probe;

    impl Write for Probe {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            if s.is_empty() {
                Ok(())
            } else {
                Err(fmt::Error)
            }
        }
    }

    write!(Probe, "{value}").is_ok()
}

/// Returns the node of `errors` when it holds exactly one.
fn only_node<E, L>(errors: &ManyErrors<E, L>) -> Option<&Node<E, L>> {
    let mut nodes = errors.nodes();
    let first = nodes.next();

    first.filter(|_| nodes.next().is_none())
}
