//! The sealed [`ResultExt`] extension trait.

#[cfg(feature = "alloc")]
use alloc::sync::Arc;
use core::{error::Error, fmt::Display, panic::Location};
#[cfg(feature = "std")]
use std::path::Path;

#[cfg(feature = "std")]
use super::{DisplayPath, WithPath};
use super::{Located, WithContext};
use crate::ErrorExt;

mod sealed {
    /// Restricts [`ResultExt`](super::ResultExt) to `Result`.
    pub trait Sealed {}

    impl<T, E> Sealed for Result<T, E> {}
}

/// Context and panic helpers for `Result<T, E>` where `E: Error`.
///
/// The trait is sealed: only `Result` implements it. Errors that do not
/// implement [`Error`], such as `&str`, `()` or `Box<dyn Error + Send + Sync>`,
/// have no context methods. Turn a boxed error into an `Arc` first:
///
/// ```
/// use std::{error::Error, sync::Arc};
///
/// use errortools::{ErrorExt, ResultExt};
///
/// fn parse() -> Result<u8, Box<dyn Error + Send + Sync>> {
///     Ok("x".parse::<u8>()?)
/// }
///
/// let error = parse()
///     .map_err(Arc::<dyn Error + Send + Sync>::from)
///     .with_context("parsing the port")
///     .unwrap_err();
/// assert_eq!(error.one_line().to_string(), "parsing the port: invalid digit found in string");
/// ```
///
/// `anyhow::Context` and the context traits of eyre and snafu also have a
/// `with_context` method. With one of them and `ResultExt` both in scope,
/// `result.with_context(c)` fails with E0034 at the call site. Importing
/// either trait as `_` does not help. Call the method as a function instead:
/// `ResultExt::with_context(result, c)`.
pub trait ResultExt<T, E: Error>: sealed::Sealed {
    /// Wraps the error in a [`WithContext`] with `context`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::{ErrorExt, ResultExt};
    ///
    /// let error = Err::<(), _>(io::Error::other("disk full")).with_context("reading").unwrap_err();
    /// assert_eq!(error.one_line().to_string(), "reading: disk full");
    /// ```
    fn with_context<C: Display>(self, context: C) -> Result<T, WithContext<C, E>>;

    /// Wraps the error in a [`WithContext`] with the context returned by `f`.
    /// `f` runs only on `Err`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::{ErrorExt, ResultExt};
    ///
    /// let id = 7;
    /// let error = Err::<(), _>(io::Error::other("gone"))
    ///     .with_context_lazy(|| format!("loading user {id}"))
    ///     .unwrap_err();
    /// assert_eq!(error.one_line().to_string(), "loading user 7: gone");
    /// ```
    fn with_context_lazy<C: Display>(self, f: impl FnOnce() -> C) -> Result<T, WithContext<C, E>>;

    /// Wraps the error in a [`WithPath`] with `path`.
    ///
    /// ```
    /// use std::fs;
    ///
    /// use errortools::{ErrorExt, ResultExt};
    ///
    /// let error = fs::read("no/such").with_path("no/such").unwrap_err();
    /// assert!(error.one_line().to_string().starts_with("no/such: "));
    /// ```
    #[cfg(feature = "std")]
    fn with_path<P: AsRef<Path>>(self, path: P) -> Result<T, WithPath<P, E>>;

    /// Wraps the error in a [`Located`] with the caller's source location.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ResultExt;
    ///
    /// let error = Err::<(), _>(io::Error::other("boom")).located().unwrap_err();
    /// assert_eq!(error.context.file(), file!());
    /// assert_eq!(error.context.line(), line!() - 2);
    /// ```
    #[track_caller]
    fn located(self) -> Result<T, Located<E>>;

    /// Moves the error into an `Arc<dyn Error + Send + Sync>`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ResultExt;
    ///
    /// let erased = Err::<(), _>(io::Error::other("boom")).erase().unwrap_err();
    /// assert_eq!(erased.downcast_ref::<io::Error>().unwrap().to_string(), "boom");
    /// ```
    #[cfg(feature = "alloc")]
    fn erase(self) -> Result<T, Arc<dyn Error + Send + Sync>>
    where
        E: Send + Sync + 'static;

    /// Returns the `Ok` value. Panics on `Err` with the error rendered through
    /// [`one_line`](ErrorExt::one_line).
    ///
    /// ```
    /// use std::{io, panic};
    ///
    /// use errortools::ResultExt;
    ///
    /// assert_eq!(Ok::<_, io::Error>(3).unwrap_chain(), 3);
    ///
    /// let payload = panic::catch_unwind(|| {
    ///     Err::<(), _>(io::Error::other("disk full")).with_context("reading").unwrap_chain()
    /// })
    /// .unwrap_err();
    /// assert_eq!(
    ///     payload.downcast_ref::<String>().unwrap(),
    ///     "called `unwrap_chain()` on an `Err` value: reading: disk full"
    /// );
    /// ```
    #[track_caller]
    fn unwrap_chain(self) -> T;

    /// Returns the `Ok` value. Panics on `Err` with `msg`, then the error
    /// rendered through [`one_line`](ErrorExt::one_line).
    ///
    /// ```
    /// use std::{io, panic};
    ///
    /// use errortools::ResultExt;
    ///
    /// assert_eq!(Ok::<_, io::Error>(3).expect_chain("boot"), 3);
    ///
    /// let payload = panic::catch_unwind(|| {
    ///     Err::<(), _>(io::Error::other("disk full")).expect_chain("boot")
    /// })
    /// .unwrap_err();
    /// assert_eq!(payload.downcast_ref::<String>().unwrap(), "boot: disk full");
    /// ```
    #[track_caller]
    fn expect_chain(self, msg: &str) -> T;
}

impl<T, E: Error> ResultExt<T, E> for Result<T, E> {
    fn with_context<C: Display>(self, context: C) -> Result<T, WithContext<C, E>> {
        self.map_err(|error| WithContext::new(context, error))
    }

    fn with_context_lazy<C: Display>(self, f: impl FnOnce() -> C) -> Result<T, WithContext<C, E>> {
        self.map_err(|error| WithContext::new(f(), error))
    }

    #[cfg(feature = "std")]
    fn with_path<P: AsRef<Path>>(self, path: P) -> Result<T, WithPath<P, E>> {
        self.with_context(DisplayPath::new(path))
    }

    #[track_caller]
    fn located(self) -> Result<T, Located<E>> {
        match self {
            Ok(value) => Ok(value),
            Err(error) => Err(WithContext::new(Location::caller(), error)),
        }
    }

    #[cfg(feature = "alloc")]
    fn erase(self) -> Result<T, Arc<dyn Error + Send + Sync>>
    where
        E: Send + Sync + 'static,
    {
        self.map_err(|error| Arc::new(error) as Arc<dyn Error + Send + Sync>)
    }

    #[track_caller]
    fn unwrap_chain(self) -> T {
        match self {
            Ok(value) => value,
            Err(error) => panic!(
                "called `unwrap_chain()` on an `Err` value: {}",
                error.one_line()
            ),
        }
    }

    #[track_caller]
    fn expect_chain(self, msg: &str) -> T {
        match self {
            Ok(value) => value,
            Err(error) => panic!("{msg}: {}", error.one_line()),
        }
    }
}
