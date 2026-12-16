//! The [`ManyErrors`] collection.

mod collect;
mod node;
mod strategy;

use alloc::{vec, vec::Vec};
use core::{error::Error, fmt, iter, slice};

pub use collect::ResultIteratorExt;
pub use node::Node;
pub use strategy::{Bullets, Joined, List, Tree};

use crate::compose::isolated;

/// A tree of errors: leaves, and groups labelled by `L`.
///
/// The default `L = !` allows no groups. Groups never hold zero leaves:
/// pushing an empty group does nothing.
///
/// ```
/// use std::io;
///
/// use errortools::ManyErrors;
///
/// let mut config = ManyErrors::default();
/// config.push(io::Error::other("missing key"));
/// config.push(io::Error::other("bad value"));
///
/// let mut errors = ManyErrors::default();
/// errors.push(io::Error::other("disk full"));
/// errors.push_group("config", config);
///
/// assert_eq!(errors.len(), 3);
/// assert!(errors.into_result(()).is_err());
/// ```
///
/// # Serialization
///
/// With the `serde` feature, `ManyErrors` implements `Serialize` and
/// `Deserialize` as its sequence of [`Node`]s, when `E` and `L` do. A
/// [`Node`] is externally tagged: `{"leaf": error}` or
/// `{"group": [label, nodes]}`. Deserializing drops empty groups, like
/// [`push_group`](Self::push_group).
///
/// ```
/// # #[cfg(feature = "serde")] {
/// use errortools::ManyErrors;
///
/// #[derive(Debug, PartialEq, thiserror::Error, serde::Serialize, serde::Deserialize)]
/// #[error("{0}")]
/// struct Invalid(String);
///
/// let mut errors = ManyErrors::default();
/// errors.push(Invalid("disk full".into()));
/// errors.push_group("config", ManyErrors::from_iter([Invalid("bad port".into())]));
///
/// let json = serde_json::to_string(&errors).unwrap();
/// assert_eq!(json, r#"[{"leaf":"disk full"},{"group":["config",[{"leaf":"bad port"}]]}]"#);
///
/// let back: ManyErrors<Invalid, String> = serde_json::from_str(&json).unwrap();
/// assert_eq!(back.to_string(), errors.to_string());
/// # }
/// ```
///
/// Leaves need `E: Serialize`. For std errors that are not serde types, map
/// the leaves first: `errors.map(|e| serde_error::Error::new(&e))` with the
/// `serde-error` crate, or `errors.map(|e| e.to_string())`. This impl is
/// structural data for transport; the `Json` strategy and
/// [`ErrorExt::serialize_chain`](crate::ErrorExt::serialize_chain) instead
/// render any `Error` chain as messages for logs.
///
/// Format limits:
///
/// - TOML needs a table at the top level, so wrap the collection in a struct field.
/// - URL-encoded formats (`serde_urlencoded`) take only flat key-value maps, so nested collections do not fit.
/// - Protobuf is not a serde format: `prost` generates its own types.
#[must_use]
#[derive(Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
pub struct ManyErrors<E, L = !>(Vec<Node<E, L>>);

impl<E> ManyErrors<E> {
    /// Returns an empty collection. Only for `L = !` (no groups); use
    /// `default()` when you need labels.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ManyErrors;
    ///
    /// let mut errors = ManyErrors::new();
    /// errors.push(io::Error::other("x"));
    /// assert_eq!(errors.len(), 1);
    /// ```
    #[must_use = "an empty collection does nothing until errors are pushed"]
    pub const fn new() -> Self {
        Self(Vec::new())
    }
}

impl<E, L> ManyErrors<E, L> {
    /// Appends one error.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ManyErrors;
    ///
    /// let mut errors = ManyErrors::new();
    /// errors.push(io::Error::other("x"));
    /// assert_eq!(errors.len(), 1);
    /// ```
    pub fn push(&mut self, error: E) {
        self.0.push(Node::Leaf(error));
    }

    /// Appends `errors` under `label`. Does nothing if `errors` is empty.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ManyErrors;
    ///
    /// let mut errors = ManyErrors::default();
    /// errors.push_group("empty", ManyErrors::default());
    /// errors.push_group("config", ManyErrors::from_iter([io::Error::other("x")]));
    /// assert_eq!(errors.nodes().count(), 1);
    /// assert_eq!(errors.len(), 1);
    /// ```
    pub fn push_group(&mut self, label: L, errors: ManyErrors<E, L>) {
        if !errors.is_empty() {
            self.0.push(Node::Group(label, errors));
        }
    }

    /// Appends a leaf or a group. Does nothing for a group with no leaves.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::{ManyErrors, Node};
    ///
    /// let mut errors = ManyErrors::default();
    /// errors.push_node(Node::Leaf(io::Error::other("x")));
    /// errors.push_node(Node::Group("empty", ManyErrors::default()));
    /// assert_eq!(errors.nodes().count(), 1);
    /// ```
    pub fn push_node(&mut self, node: Node<E, L>) {
        match node {
            Node::Leaf(error) => self.push(error),
            Node::Group(label, errors) => self.push_group(label, errors),
        }
    }

    /// Returns the `Ok` value, or records the error and returns `None`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ManyErrors;
    ///
    /// let mut errors = ManyErrors::new();
    /// assert_eq!(errors.check(Ok::<_, io::Error>(1)), Some(1));
    /// assert_eq!(errors.check(Err::<i32, _>(io::Error::other("x"))), None);
    /// assert_eq!(errors.len(), 1);
    /// ```
    pub fn check<T>(&mut self, result: Result<T, E>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.push(error);
                None
            }
        }
    }

    /// Returns the number of leaves, counted recursively through groups.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ManyErrors;
    ///
    /// let mut errors = ManyErrors::default();
    /// errors.push(io::Error::other("a"));
    /// errors.push_group("config", ManyErrors::from_iter([io::Error::other("b"), io::Error::other("c")]));
    /// assert_eq!(errors.len(), 3);
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.iter().map(Node::len).sum()
    }

    /// Returns `true` if there are no leaves.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ManyErrors;
    ///
    /// let mut errors = ManyErrors::new();
    /// assert!(errors.is_empty());
    /// errors.push(io::Error::other("x"));
    /// assert!(!errors.is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        // Groups are never empty, so no nodes means no leaves.
        self.0.is_empty()
    }

    /// Returns the top-level nodes, in insertion order.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::{ManyErrors, Node};
    ///
    /// let mut errors = ManyErrors::default();
    /// errors.push(io::Error::other("a"));
    /// errors.push_group("config", ManyErrors::from_iter([io::Error::other("b")]));
    ///
    /// let labels: Vec<&str> = errors
    ///     .nodes()
    ///     .filter_map(|node| match node {
    ///         Node::Group(label, _) => Some(*label),
    ///         Node::Leaf(_) => None,
    ///     })
    ///     .collect();
    /// assert_eq!(labels, ["config"]);
    /// ```
    pub fn nodes(&self) -> slice::Iter<'_, Node<E, L>> {
        self.0.iter()
    }

    /// Returns every leaf, depth first, in insertion order.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ManyErrors;
    ///
    /// let mut errors = ManyErrors::default();
    /// errors.push(io::Error::other("a"));
    /// errors.push_group("config", ManyErrors::from_iter([io::Error::other("b")]));
    /// errors.push(io::Error::other("c"));
    ///
    /// let messages: Vec<String> = errors.leaves().map(|e| e.to_string()).collect();
    /// assert_eq!(messages, ["a", "b", "c"]);
    /// ```
    pub fn leaves(&self) -> impl Iterator<Item = &E> + use<'_, E, L> {
        let mut levels = vec![self.0.iter()];

        iter::from_fn(move || {
            loop {
                match levels.last_mut()?.next() {
                    Some(Node::Leaf(error)) => return Some(error),
                    Some(Node::Group(_, errors)) => levels.push(errors.0.iter()),
                    None => drop(levels.pop()),
                }
            }
        })
    }

    /// Returns `Ok(ok)` if there are no leaves, else `Err(self)`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ManyErrors;
    ///
    /// let empty = ManyErrors::<io::Error>::new();
    /// assert_eq!(empty.into_result(1).ok(), Some(1));
    ///
    /// let mut errors = ManyErrors::new();
    /// errors.push(io::Error::other("x"));
    /// assert_eq!(errors.into_result(1).unwrap_err().len(), 1);
    /// ```
    pub fn into_result<T>(self, ok: T) -> Result<T, Self> {
        if self.is_empty() { Ok(ok) } else { Err(self) }
    }

    /// Applies `f` to every leaf, keeping groups and order.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ManyErrors;
    ///
    /// let errors: ManyErrors<io::Error> = ManyErrors::from_iter([io::Error::other("x")]);
    /// let messages = errors.map(|e| e.to_string());
    /// assert_eq!(messages.leaves().collect::<Vec<_>>(), ["x"]);
    /// ```
    #[must_use = "`map` consumes the collection and returns the mapped one"]
    pub fn map<E2>(self, mut f: impl FnMut(E) -> E2) -> ManyErrors<E2, L> {
        self.map_errors(&mut f)
    }

    /// Applies `f` to every group label, keeping leaves and order.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::{ManyErrors, Node};
    ///
    /// let mut errors = ManyErrors::default();
    /// errors.push_group(1, ManyErrors::from_iter([io::Error::other("x")]));
    ///
    /// let errors = errors.map_labels(|line| format!("line {line}"));
    /// let Some(Node::Group(label, _)) = errors.nodes().next() else { panic!() };
    /// assert_eq!(label, "line 1");
    /// ```
    #[must_use = "`map_labels` consumes the collection and returns the mapped one"]
    pub fn map_labels<L2>(self, mut f: impl FnMut(L) -> L2) -> ManyErrors<E, L2> {
        self.map_labels_with(&mut f)
    }

    /// Applies `f` to every leaf, borrowing the closure.
    fn map_errors<E2, F: FnMut(E) -> E2>(self, f: &mut F) -> ManyErrors<E2, L> {
        ManyErrors(self.0.into_iter().map(|node| node.map_errors(f)).collect())
    }

    /// Applies `f` to every group label, borrowing the closure.
    fn map_labels_with<L2, F: FnMut(L) -> L2>(self, f: &mut F) -> ManyErrors<E, L2> {
        ManyErrors(
            self.0
                .into_iter()
                .map(|node| node.map_labels_with(f))
                .collect(),
        )
    }
}

impl<E, L> Default for ManyErrors<E, L> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

/// Reads a node sequence and drops empty groups.
#[cfg(feature = "serde")]
impl<'de, E, L> serde::Deserialize<'de> for ManyErrors<E, L>
where
    E: serde::Deserialize<'de>,
    L: serde::Deserialize<'de>,
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let nodes = Vec::<Node<E, L>>::deserialize(deserializer)?;

        let mut errors = Self::default();
        nodes.into_iter().for_each(|node| errors.push_node(node));
        Ok(errors)
    }
}

/// Prints the top-level nodes as a list.
impl<E: fmt::Debug, L: fmt::Debug> fmt::Debug for ManyErrors<E, L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(&self.0).finish()
    }
}

/// Writes the [`Joined`] summary of all leaves.
///
/// ```
/// use std::io;
///
/// use errortools::ManyErrors;
///
/// let mut errors = ManyErrors::default();
/// errors.push(io::Error::other("disk full"));
/// errors.push_group("config", ManyErrors::from_iter([io::Error::other("missing key")]));
///
/// assert_eq!(errors.to_string(), "2 errors: disk full; config: missing key");
/// ```
impl<E: Error, L: fmt::Display> fmt::Display for ManyErrors<E, L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        isolated::<Self, Joined>(self, f)
    }
}

/// Has no [`source`](Error::source): the leaves are reached through
/// [`leaves`](ManyErrors::leaves) or [`nodes`](ManyErrors::nodes).
///
/// ```
/// use std::{error::Error, io};
///
/// use errortools::{ErrorExt, ManyErrors, Tree};
///
/// let errors: ManyErrors<io::Error> = ManyErrors::from_iter([io::Error::other("x")]);
///
/// assert!(errors.source().is_none());
/// assert_eq!(errors.formatted::<Tree>().to_string(), "1 error:\n└─ x");
/// ```
impl<E: Error, L: fmt::Display + fmt::Debug> Error for ManyErrors<E, L> {}

impl<E, L> FromIterator<E> for ManyErrors<E, L> {
    fn from_iter<I: IntoIterator<Item = E>>(errors: I) -> Self {
        Self(errors.into_iter().map(Node::Leaf).collect())
    }
}

impl<E, L> Extend<E> for ManyErrors<E, L> {
    fn extend<I: IntoIterator<Item = E>>(&mut self, errors: I) {
        self.0.extend(errors.into_iter().map(Node::Leaf));
    }
}

impl<E, L> IntoIterator for ManyErrors<E, L> {
    type Item = Node<E, L>;
    type IntoIter = vec::IntoIter<Node<E, L>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, E, L> IntoIterator for &'a ManyErrors<E, L> {
    type Item = &'a Node<E, L>;
    type IntoIter = slice::Iter<'a, Node<E, L>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
