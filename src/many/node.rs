//! The [`Node`] type.

use super::ManyErrors;

/// One entry of a [`ManyErrors`]: an error, or a labelled group of errors.
///
/// ```
/// use std::io;
///
/// use errortools::{ManyErrors, Node};
///
/// let mut errors = ManyErrors::default();
/// errors.push_node(Node::Leaf(io::Error::other("a")));
/// errors.push_node(Node::Group("config", ManyErrors::from_iter([io::Error::other("b")])));
///
/// let kinds: Vec<&str> = errors
///     .nodes()
///     .map(|node| match node {
///         Node::Leaf(_) => "leaf",
///         Node::Group(..) => "group",
///     })
///     .collect();
/// assert_eq!(kinds, ["leaf", "group"]);
/// ```
///
/// With the `serde` feature, a node serializes externally tagged:
/// `{"leaf": error}` or `{"group": [label, nodes]}`. See
/// [`ManyErrors`'s serialization](ManyErrors#serialization).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Node<E, L = !> {
    /// A single error.
    Leaf(E),
    /// A label and the errors under it.
    Group(L, ManyErrors<E, L>),
}

impl<E, L> Node<E, L> {
    /// Returns the number of leaves in this node, counted recursively.
    pub(super) fn len(&self) -> usize {
        match self {
            Self::Leaf(_) => 1,
            Self::Group(_, errors) => errors.len(),
        }
    }

    /// Applies `f` to every leaf, keeping the structure.
    pub(super) fn map_errors<E2, F: FnMut(E) -> E2>(self, f: &mut F) -> Node<E2, L> {
        match self {
            Self::Leaf(error) => Node::Leaf(f(error)),
            Self::Group(label, errors) => Node::Group(label, errors.map_errors(f)),
        }
    }

    /// Applies `f` to every group label, keeping the structure.
    pub(super) fn map_labels_with<L2, F: FnMut(L) -> L2>(self, f: &mut F) -> Node<E, L2> {
        match self {
            Self::Leaf(error) => Node::Leaf(error),
            Self::Group(label, errors) => Node::Group(f(label), errors.map_labels_with(f)),
        }
    }
}
