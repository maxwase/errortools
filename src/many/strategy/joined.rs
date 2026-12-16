//! The [`Joined`] strategy.

use core::{
    error::Error,
    fmt::{self, Display, Write},
};

use super::{NO_ERRORS, count, labelled, only_node};
use crate::{Format, ManyErrors, Node, OneLine, compose::isolated, strategy::Escaped};

/// Writes a [`ManyErrors`] on one line.
///
/// A header counts the leaves. Siblings are separated by `; `, and a group
/// with more than one child wraps its children in parentheses. Each leaf
/// renders through [`OneLine`], and `\n` and `\r` inside labels are escaped
/// the same way, so the output never holds a line break.
///
/// This is the [`Display`] of [`ManyErrors`].
///
/// ```
/// use std::io;
///
/// use errortools::{ErrorExt, Joined, ManyErrors};
///
/// let mut region = ManyErrors::default();
/// region.push(io::Error::other("timed out"));
/// region.push(io::Error::other("refused"));
///
/// let mut errors = ManyErrors::default();
/// errors.push_group("us-east-1", region);
/// errors.push(io::Error::other("quota\nexceeded"));
///
/// let expected = r"3 errors: us-east-1 (2 errors: timed out; refused); quota\nexceeded";
/// assert_eq!(errors.formatted::<Joined>().to_string(), expected);
/// assert_eq!(errors.to_string(), expected);
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Joined;

impl<E: Error, L: Display> Format<ManyErrors<E, L>> for Joined {
    fn fmt(errors: &ManyErrors<E, L>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if errors.is_empty() {
            return f.write_str(NO_ERRORS);
        }

        write!(f, "{}: ", count(errors.len()))?;
        write_nodes(errors, f)
    }
}

/// Writes the nodes of `errors` separated by `; `.
fn write_nodes<E: Error, L: Display>(
    errors: &ManyErrors<E, L>,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    let mut nodes = errors.nodes();

    if let Some(first) = nodes.next() {
        write_node(first, f)?;
    }

    nodes.try_for_each(|node| {
        f.write_str("; ")?;
        write_node(node, f)
    })
}

/// Writes `node`: a leaf through [`OneLine`], a group with one child as
/// `label: child`, a larger group as `label (N errors: children)`.
fn write_node<E: Error, L: Display>(node: &Node<E, L>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match node {
        Node::Leaf(error) => isolated::<E, OneLine>(error, f),
        Node::Group(label, errors) => match only_node(errors) {
            Some(child) => {
                write!(Escaped(&mut *f), "{}", labelled(label, ": "))?;
                write_node(child, f)
            }
            None => {
                write!(Escaped(&mut *f), "{}", labelled(label, " "))?;
                write!(f, "({}: ", count(errors.len()))?;
                write_nodes(errors, f)?;
                f.write_char(')')
            }
        },
    }
}
