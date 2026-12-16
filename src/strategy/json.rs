//! The [`Json`] strategy.

use core::{error::Error, fmt};

use crate::{ErrorExt, Format};

/// Writes the error chain as one line of JSON:
/// `{"error":"top","error.sources":["mid","root"]}`.
///
/// The keys match `tracing`'s JSON output for `&dyn Error`. Line breaks in
/// messages are escaped, so the output is always one line.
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
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Json;

impl<E: Error + ?Sized> Format<E> for Json {
    fn fmt(error: &E, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let json = serde_json::to_string(&error.serialize_chain()).map_err(|_| fmt::Error)?;
        f.write_str(&json)
    }
}
