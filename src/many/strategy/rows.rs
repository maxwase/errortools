//! Row layout shared by [`Tree`](super::Tree), [`List`](super::List) and
//! [`Bullets`](super::Bullets).
//!
//! Each node starts a row: the parent's prefix, then a marker. Continuation
//! lines of the node and the rows of its children start with the parent's
//! prefix followed by the marker's continuation.

use core::{
    error::Error,
    fmt::{self, Display, Write},
};

use super::{NO_ERRORS, count, labelled, only_node};
use crate::{
    many::{ManyErrors, Node},
    sources::walk,
    strategy::lines::{Indented, TrimEnd},
};

/// Markers that tell one row layout from another.
pub(super) trait Rows {
    /// Written before every top-level marker.
    const INDENT: &'static str;

    /// Displays the marker of the row at `index`; `last` is true for the last sibling.
    fn marker(index: usize, last: bool) -> impl Display;

    /// Displays what stands under the marker of the row at `index` on later lines.
    fn under(index: usize, last: bool) -> impl Display;
}

/// The text that starts a line: the parent's prefix, then `piece`.
struct Prefix<'a> {
    parent: Option<&'a Prefix<'a>>,
    piece: &'a dyn Display,
}

impl Display for Prefix<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(parent) = self.parent {
            parent.fmt(f)?;
        }

        self.piece.fmt(f)
    }
}

/// Writes the header, then one row per node laid out by `R`.
pub(super) fn draw<R: Rows, E: Error, L: Display>(
    errors: &ManyErrors<E, L>,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    if errors.is_empty() {
        return f.write_str(NO_ERRORS);
    }

    let mut out = TrimEnd::new(f);
    write!(out, "{}:", count(errors.len()))?;

    let indent = Prefix {
        parent: None,
        piece: &R::INDENT,
    };
    draw_rows::<R, E, L>(errors, &indent, &mut out)
}

/// Writes each node of `errors` on a new row after `base`.
fn draw_rows<R: Rows, E: Error, L: Display>(
    errors: &ManyErrors<E, L>,
    base: &Prefix<'_>,
    out: &mut impl Write,
) -> fmt::Result {
    let mut nodes = errors.nodes().enumerate().peekable();

    while let Some((index, node)) = nodes.next() {
        let last = nodes.peek().is_none();
        write!(out, "\n{base}{}", R::marker(index, last))?;

        let under = R::under(index, last);
        let prefix = Prefix {
            parent: Some(base),
            piece: &under,
        };
        draw_node::<R, E, L>(node, &prefix, out)?;
    }

    Ok(())
}

/// Writes `node` after its marker; its continuation lines start with `prefix`.
///
/// A leaf writes its chain. A group with one child writes `label: ` and the
/// child on the same row. A larger group writes `label (N errors):` and its
/// children on rows after `prefix`.
fn draw_node<R: Rows, E: Error, L: Display>(
    node: &Node<E, L>,
    prefix: &Prefix<'_>,
    out: &mut impl Write,
) -> fmt::Result {
    match node {
        Node::Leaf(error) => write_chain(error, &mut Indented::new(out, prefix)),
        Node::Group(label, errors) => match only_node(errors) {
            Some(child) => {
                write!(
                    Indented::new(&mut *out, prefix),
                    "{}",
                    labelled(label, ": ")
                )?;
                draw_node::<R, E, L>(child, prefix, out)
            }
            None => {
                write!(
                    Indented::new(&mut *out, prefix),
                    "{}({}):",
                    labelled(label, " "),
                    count(errors.len()),
                )?;
                draw_rows::<R, E, L>(errors, prefix, out)
            }
        },
    }
}

/// Writes `error` and its sources joined by `: `, keeping line breaks.
fn write_chain<E: Error>(error: &E, out: &mut impl Write) -> fmt::Result {
    let mut messages = walk(&error);

    if let Some(top) = messages.next() {
        write!(out, "{top}")?;
    }

    messages.try_for_each(|message| write!(out, ": {message}"))
}
