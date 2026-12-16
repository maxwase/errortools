//! [`DisplayPath`] and [`WithPath`].

use core::fmt;
use std::path::Path;

use super::WithContext;

/// A path-like value that displays through [`Path::display`].
///
/// ```
/// use std::path::PathBuf;
///
/// use errortools::DisplayPath;
///
/// let path = DisplayPath::new(PathBuf::from("cfg/a.toml"));
/// assert_eq!(path.to_string(), "cfg/a.toml");
/// assert_eq!(format!("{path:?}"), "\"cfg/a.toml\"");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[must_use = "a formatting wrapper does nothing unless displayed"]
pub struct DisplayPath<P>(P);

impl<P> DisplayPath<P> {
    /// Wraps `path` so it displays through [`Path::display`].
    ///
    /// ```
    /// use errortools::DisplayPath;
    ///
    /// assert_eq!(DisplayPath::new("a/b").to_string(), "a/b");
    /// ```
    pub const fn new(path: P) -> Self {
        Self(path)
    }

    /// Returns a reference to the wrapped path.
    ///
    /// ```
    /// use errortools::DisplayPath;
    ///
    /// assert_eq!(*DisplayPath::new("a/b").inner(), "a/b");
    /// ```
    pub const fn inner(&self) -> &P {
        &self.0
    }

    /// Unwraps the path.
    ///
    /// ```
    /// use errortools::DisplayPath;
    ///
    /// assert_eq!(DisplayPath::new("a/b").into_inner(), "a/b");
    /// ```
    pub fn into_inner(self) -> P {
        self.0
    }
}

impl<P: AsRef<Path>> fmt::Display for DisplayPath<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.as_ref().display().fmt(f)
    }
}

/// Writes the path's `Debug` form.
impl<P: AsRef<Path>> fmt::Debug for DisplayPath<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.as_ref().fmt(f)
    }
}

/// Wraps the path.
///
/// ```
/// use errortools::DisplayPath;
///
/// let path: DisplayPath<&str> = "a/b".into();
/// assert_eq!(path.to_string(), "a/b");
/// ```
impl<P> From<P> for DisplayPath<P> {
    fn from(path: P) -> Self {
        Self(path)
    }
}

/// An error with a file system path attached as its context.
///
/// Built by [`ResultExt::with_path`](crate::ResultExt::with_path).
///
/// ```
/// use std::{fs, path::PathBuf};
///
/// use errortools::{ErrorExt, ResultExt, WithPath};
///
/// let error: WithPath<PathBuf, _> = fs::read("no/such").with_path(PathBuf::from("no/such")).unwrap_err();
/// assert_eq!(error.to_string(), "no/such");
/// assert!(error.one_line().to_string().starts_with("no/such: "));
/// ```
///
/// To build one without a `Result`, call `WithPath::new` with the path and
/// the error. `.into()` turns the path into a [`DisplayPath`]:
///
/// ```
/// use std::{io, path::PathBuf};
///
/// use errortools::{ErrorExt, WithPath};
///
/// let path = PathBuf::from("app.conf");
/// let error: WithPath<PathBuf, io::Error> = WithPath::new(path.into(), io::Error::other("line 3: bad value"));
/// assert_eq!(error.one_line().to_string(), "app.conf: line 3: bad value");
/// ```
pub type WithPath<P, E> = WithContext<DisplayPath<P>, E>;
