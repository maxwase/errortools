//! The [`Json`] strategy.

use core::{error::Error, fmt};

use crate::{ErrorExt, Format};

/// Writes the error chain as one line of JSON:
/// `{"error":"top","error.sources":["mid","root"]}`.
///
/// The keys match `tracing`'s JSON output for `&dyn Error`. Line breaks in
/// messages are escaped, so the output is always one line.
///
/// `Json` renders any `Error` chain as messages for logs. The `Serialize`
/// impl on `ManyErrors` (feature `serde`) is structural data for transport
/// and needs serde leaves.
///
/// ```
/// use errortools::{ErrorExt, Json};
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("{0}")]
/// struct Msg(&'static str, #[source] Option<Box<Msg>>);
///
/// let error = Msg("top", Some(Box::new(Msg("root", None))));
/// assert_eq!(
///     error.formatted::<Json>().to_string(),
///     r#"{"error":"top","error.sources":["root"]}"#,
/// );
/// ```
///
/// A `ManyErrors`, alone or as a source, renders as one message: its
/// `Joined` line. For one JSON line per leaf, walk the collection.
/// [`nodes`](crate::ManyErrors::nodes) gives the group labels, and
/// [`serialize_chain`](crate::ErrorExt::serialize_chain) gives the chain:
///
/// ```
/// use std::io;
///
/// use errortools::{ErrorExt, ManyErrors, Node};
///
/// let mut errors = ManyErrors::default();
/// errors.push(io::Error::other("disk full"));
/// errors.push_group("config", ManyErrors::from_iter([io::Error::other("bad port")]));
///
/// let lines: Vec<String> = errors
///     .nodes()
///     .flat_map(|node| match node {
///         Node::Leaf(error) => vec![serde_json::json!({ "chain": error.serialize_chain() })],
///         Node::Group(label, group) => group
///             .leaves()
///             .map(|error| serde_json::json!({ "group": label, "chain": error.serialize_chain() }))
///             .collect(),
///     })
///     .map(|line| line.to_string())
///     .collect();
/// assert_eq!(
///     lines,
///     [
///         r#"{"chain":{"error":"disk full","error.sources":[]}}"#,
///         r#"{"chain":{"error":"bad port","error.sources":[]},"group":"config"}"#,
///     ],
/// );
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Json;

impl<E: Error + ?Sized> Format<E> for Json {
    fn fmt(error: &E, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let json = serde_json::to_string(&error.serialize_chain()).map_err(|_| fmt::Error)?;
        f.write_str(&json)
    }
}
