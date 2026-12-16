//! The [`ErrorExt`] extension trait.

use core::{
    error::Error,
    fmt::{self, Debug, Display},
};

use crate::{Chain, Format, OneLine, Pretty, compose::isolated, sources};

/// Renderers and source-chain lookups for every [`Error`].
///
/// The renderers borrow the error, work on unsized errors such as
/// `dyn Error`, and ignore formatter flags. `detach` and `serialize_chain`
/// work on `dyn Error` too; `root_cause`, `find_source` and `contains` need a
/// sized error. The renderers' `Debug` output equals their
/// `Display` output.
///
/// ```
/// use std::io;
///
/// use errortools::ErrorExt;
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("failed to load config")]
/// struct LoadError(#[source] io::Error);
///
/// let error = LoadError(io::Error::other("disk full"));
/// assert_eq!(error.one_line().to_string(), "failed to load config: disk full");
/// assert!(error.contains::<io::Error>());
/// ```
pub trait ErrorExt: Error {
    /// Renders the error through [`OneLine`]: `top: mid: root`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ErrorExt;
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("failed to load config")]
    /// struct LoadError(#[source] io::Error);
    ///
    /// let error = LoadError(io::Error::other("disk full"));
    /// assert_eq!(error.one_line().to_string(), "failed to load config: disk full");
    /// ```
    #[must_use]
    fn one_line(&self) -> impl Display + Debug + use<'_, Self> {
        render::<Self, OneLine>(self)
    }

    /// Renders the error through [`Chain`] as an indented ladder.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ErrorExt;
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("failed to load config")]
    /// struct LoadError(#[source] io::Error);
    ///
    /// let error = LoadError(io::Error::other("disk full"));
    /// assert_eq!(error.chain().to_string(), "failed to load config\n└─ disk full");
    /// ```
    #[must_use]
    fn chain(&self) -> impl Display + Debug + use<'_, Self> {
        render::<Self, Chain>(self)
    }

    /// Renders the error through [`Pretty`], like std `Report::pretty(true)`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ErrorExt;
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("failed to load config")]
    /// struct LoadError(#[source] io::Error);
    ///
    /// let error = LoadError(io::Error::other("disk full"));
    /// assert_eq!(
    ///     error.pretty().to_string(),
    ///     "failed to load config\n\nCaused by:\n      disk full",
    /// );
    /// ```
    #[must_use]
    fn pretty(&self) -> impl Display + Debug + use<'_, Self> {
        render::<Self, Pretty>(self)
    }

    /// Renders the error through the strategy `F`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::{Ascii, Chain, ErrorExt};
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("failed to load config")]
    /// struct LoadError(#[source] io::Error);
    ///
    /// let error = LoadError(io::Error::other("disk full"));
    /// assert_eq!(
    ///     error.formatted::<Chain<Ascii>>().to_string(),
    ///     "failed to load config\n`- disk full",
    /// );
    /// ```
    #[must_use]
    fn formatted<F: Format<Self>>(&self) -> impl Display + Debug + use<'_, Self, F> {
        render::<Self, F>(self)
    }

    /// Returns the last error in the source chain, or `self` if it has no
    /// source.
    ///
    /// Needs `Self: Sized + 'static`, so it does not work on `dyn Error` or
    /// through a report's deref. There, walk [`sources`](crate::sources)
    /// instead: `sources(&*report).last()`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ErrorExt;
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("failed to load config")]
    /// struct LoadError(#[source] io::Error);
    ///
    /// let error = LoadError(io::Error::other("disk full"));
    /// assert_eq!(error.root_cause().to_string(), "disk full");
    /// ```
    fn root_cause(&self) -> &(dyn Error + 'static)
    where
        Self: Sized + 'static,
    {
        let top: &(dyn Error + 'static) = self;
        sources(top).fold(top, |_, error| error)
    }

    /// Returns the first error of type `T`, checking `self` first, then each
    /// source.
    ///
    /// Needs `Self: Sized + 'static`, so it does not work on `dyn Error` or
    /// through a report's deref. There, walk [`sources`](crate::sources)
    /// instead: `sources(&*report).find_map(|e| e.downcast_ref::<T>())`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ErrorExt;
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("failed to load config")]
    /// struct LoadError(#[source] io::Error);
    ///
    /// let error = LoadError(io::Error::from(io::ErrorKind::NotFound));
    /// let io_error = error.find_source::<io::Error>().unwrap();
    /// assert_eq!(io_error.kind(), io::ErrorKind::NotFound);
    /// ```
    fn find_source<T: Error + 'static>(&self) -> Option<&T>
    where
        Self: Sized + 'static,
    {
        sources(self).find_map(|error| error.downcast_ref::<T>())
    }

    /// Returns whether `self` or any source is of type `T`.
    ///
    /// Needs `Self: Sized + 'static`, so it does not work on `dyn Error` or
    /// through a report's deref. There, walk [`sources`](crate::sources)
    /// instead: `sources(&*report).any(|e| e.is::<T>())`.
    ///
    /// ```
    /// use std::{fmt, io};
    ///
    /// use errortools::ErrorExt;
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("failed to load config")]
    /// struct LoadError(#[source] io::Error);
    ///
    /// let error = LoadError(io::Error::other("disk full"));
    /// assert!(error.contains::<io::Error>());
    /// assert!(!error.contains::<fmt::Error>());
    /// ```
    fn contains<T: Error + 'static>(&self) -> bool
    where
        Self: Sized + 'static,
    {
        self.find_source::<T>().is_some()
    }

    /// Copies the messages of the chain into an owned [`Detached`](crate::Detached).
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ErrorExt;
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("failed to load config")]
    /// struct LoadError(#[source] io::Error);
    ///
    /// let detached = LoadError(io::Error::other("disk full")).detach();
    /// assert_eq!(detached.chain().to_string(), "failed to load config\n└─ disk full");
    /// ```
    #[must_use]
    #[cfg(feature = "alloc")]
    fn detach(&self) -> crate::Detached {
        crate::Detached::capture(&self)
    }

    /// Serializes the source chain as a map:
    /// `{"error": "top", "error.sources": ["mid", "root"]}`.
    ///
    /// The keys match `tracing`'s JSON output for `&dyn Error`. With no
    /// sources, `"error.sources"` is `[]`.
    ///
    /// ```
    /// # #[cfg(feature = "json")] {
    /// use errortools::ErrorExt;
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("{0}")]
    /// struct Msg(&'static str, #[source] Option<Box<Msg>>);
    ///
    /// let error = Msg("top", Some(Box::new(Msg("root", None))));
    /// assert_eq!(
    ///     serde_json::to_string(&error.serialize_chain()).unwrap(),
    ///     r#"{"error":"top","error.sources":["root"]}"#,
    /// );
    /// # }
    /// ```
    #[cfg(feature = "serde")]
    fn serialize_chain(&self) -> impl ::serde::Serialize + use<'_, Self> {
        crate::serde::SerializeChain(self)
    }
}

impl<E: Error + ?Sized> ErrorExt for E {}

/// Displays `value` through `F` on a fresh formatter, so outer flags are
/// ignored; `Debug` gives the same output.
fn render<T: ?Sized, F: Format<T>>(value: &T) -> impl Display + Debug + use<'_, T, F> {
    fmt::from_fn(move |f| isolated::<T, F>(value, f))
}
