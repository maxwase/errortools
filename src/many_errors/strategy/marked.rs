//! Shared nested-list traversal behind [`List`](super::List) and
//! [`Bullets`](super::Bullets).
//!
//! Both shapes are the same rose-tree walk; they differ only in the row marker
//! (`"1. "` vs `"• "`) and two indent offsets, captured by [`Marker`]. The
//! geometry is tracked in columns: `row` is where a node's marker starts, and
//! `content` is where its text starts (right after the marker), the column
//! that foreign content (leaf chains and group labels) re-indents to when it
//! embeds newlines. Structural writes (markers, headers) stay raw.

use core::{error::Error, fmt};

use crate::{
    Format,
    indent::{Repeat, indented},
    many_errors::{ManyErrors, Node},
    with_context::WithContext,
};

use super::{ErrorCount, Label, LeafChain, NO_ERRORS};

/// Row marker and indent offsets distinguishing a [`List`](super::List) from
/// a [`Bullets`](super::Bullets) rendering.
pub(super) trait Marker {
    /// Column of top-level markers.
    const TOP_ROW: usize;
    /// Offset from a group's marker column to its children's marker column.
    const NEST: usize;

    /// Writes the `"\n{row spaces}{marker} "` prefix for child `index` and
    /// returns the column right after it.
    fn write_marker(
        f: &mut fmt::Formatter<'_>,
        row: usize,
        index: usize,
    ) -> Result<usize, fmt::Error>;
}

/// Entry point: renders `errors` as a marked nested list.
///
/// - `None` writes `"no errors"`.
/// - `One` renders the lone child flush — no header, no marker (a lone error
///   reads better inline than as `"1. …"` / `"• …"`).
/// - `Many` writes the `"N errors:"` header, then one marked row per child at
///   [`Marker::TOP_ROW`].
pub(super) fn draw_marked_many<M, C, E, GC, F, GF>(
    errors: &ManyErrors<C, E, GC, F, GF>,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result
where
    M: Marker,
    E: Error,
    F: Format<WithContext<C, E, F>>,
    GF: Format<GC>,
{
    match errors {
        ManyErrors::None => f.write_str(NO_ERRORS),
        ManyErrors::One(node) => draw_marked_node::<M, C, E, GC, F, GF>(node, 0, 0, f),
        ManyErrors::Many(nodes) => {
            write!(f, "{}:", ErrorCount(nodes.len()))?;
            draw_children::<M, C, E, GC, F, GF>(nodes, M::TOP_ROW, f)
        }
    }
}

/// Writes one marked row per node: the `M` marker at column `row`, then the
/// node with its content column right after the marker.
fn draw_children<M, C, E, GC, F, GF>(
    nodes: &[Node<C, E, GC, F, GF>],
    row: usize,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result
where
    M: Marker,
    E: Error,
    F: Format<WithContext<C, E, F>>,
    GF: Format<GC>,
{
    for (index, node) in nodes.iter().enumerate() {
        let content = M::write_marker(f, row, index)?;
        draw_marked_node::<M, C, E, GC, F, GF>(node, row, content, f)?;
    }
    Ok(())
}

/// Renders one node whose marker sits at column `row` and whose foreign
/// content re-indents to column `content`.
///
/// - `Leaf` → the whole pair on one logical line via [`LeafChain`]: `{w}`
///   (context/error through `F`) followed by its `": "`-joined source chain
///   (same output as [`OneLine`](crate::OneLine), without requiring
///   `C: Debug`).
/// - `Group` → the label through `GF`, then:
///   - empty group → `": no errors"`;
///   - single child → `": "` and recurse at the *same* columns (the child
///     sits inline after the colon, not on a new marked row);
///   - many children → `" (N errors):"` header, then marked rows at
///     `row + `[`Marker::NEST`].
fn draw_marked_node<M, C, E, GC, F, GF>(
    node: &Node<C, E, GC, F, GF>,
    row: usize,
    content: usize,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result
where
    M: Marker,
    E: Error,
    F: Format<WithContext<C, E, F>>,
    GF: Format<GC>,
{
    match node {
        Node::Leaf(w) => indented(f, Repeat(" ", content), LeafChain(w)),
        Node::Group(w) => match w.errors.as_ref() {
            ManyErrors::None => indented(
                f,
                Repeat(" ", content),
                format_args!("{}{NO_ERRORS}", Label::<_, GF>::new(&w.context, ": ")),
            ),
            ManyErrors::One(inner) => {
                indented(
                    f,
                    Repeat(" ", content),
                    Label::<_, GF>::new(&w.context, ": "),
                )?;
                draw_marked_node::<M, C, E, GC, F, GF>(inner, row, content, f)
            }
            ManyErrors::Many(nodes) => {
                indented(
                    f,
                    Repeat(" ", content),
                    format_args!(
                        "{}({}):",
                        Label::<_, GF>::new(&w.context, " "),
                        ErrorCount(nodes.len())
                    ),
                )?;
                draw_children::<M, C, E, GC, F, GF>(nodes, row + M::NEST, f)
            }
        },
    }
}
