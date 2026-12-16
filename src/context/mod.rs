//! Context wrappers: [`WithContext`], [`WithPath`], [`Located`] and [`ResultExt`].

#[cfg(feature = "std")]
mod path;
mod result_ext;

use core::panic::Location;

#[cfg(feature = "std")]
pub use path::{DisplayPath, WithPath};
pub use result_ext::ResultExt;

/// An error with a context message attached.
///
/// `Display` writes only the context. `source()` returns the wrapped error, so
/// strategies render the context as its own level and lookups such as
/// [`find_source`](crate::ErrorExt::find_source) reach the wrapped error.
///
/// ```
/// use std::{error::Error, io};
///
/// use errortools::{ErrorExt, WithContext};
///
/// let error = WithContext::new("reading config", io::Error::other("disk full"));
/// assert_eq!(error.to_string(), "reading config");
/// assert_eq!(error.source().unwrap().to_string(), "disk full");
/// assert_eq!(error.one_line().to_string(), "reading config: disk full");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("{context}")]
pub struct WithContext<C, E> {
    /// The context message.
    pub context: C,
    /// The wrapped error.
    #[source]
    pub error: E,
}

impl<C, E> WithContext<C, E> {
    /// Attaches `context` to `error`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::{ErrorExt, WithContext};
    ///
    /// let error = WithContext::new("opening", io::Error::other("denied"));
    /// assert_eq!(error.one_line().to_string(), "opening: denied");
    /// ```
    pub const fn new(context: C, error: E) -> Self {
        Self { context, error }
    }
}

/// An error tagged with the source location where it was wrapped.
///
/// Built by [`ResultExt::located`]. The context displays as `file:line:column`.
///
/// ```
/// use std::io;
///
/// use errortools::{Located, ResultExt};
///
/// let (error, line): (Located<io::Error>, u32) =
///     (Err::<(), _>(io::Error::other("boom")).located().unwrap_err(), line!());
/// let column = error.context.column();
/// assert_eq!(error.to_string(), format!("{}:{line}:{column}", file!()));
/// ```
pub type Located<E> = WithContext<&'static Location<'static>, E>;
