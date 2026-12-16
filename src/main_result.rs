//! [`MainResult`], [`MainError`] and [`WithSuggestion`]: returning a rendered error from `main`.

use core::{error::Error, fmt, marker::PhantomData};

use derive_where::derive_where;

use crate::{Format, NewLine, OneLine, Suggestion, Then, compose::isolated};

/// A result type for `fn main` whose error renders through the strategy `F`.
///
/// When `main` returns `Err`, std prints `Error: ` and the error's `Debug`
/// output to stderr, then exits with code 1. [`MainError`]'s `Debug` renders
/// through `F`, so the printed text is the rendered chain.
///
/// `?` converts any error that `E` can be built from, so a source error
/// reaches `main` in one step:
///
/// ```
/// use std::io;
///
/// use errortools::MainResult;
///
/// #[derive(Debug, thiserror::Error)]
/// enum AppError {
///     #[error("cannot read config")]
///     Io(#[from] io::Error),
/// }
///
/// fn run() -> MainResult<(), AppError> {
///     Err(io::Error::other("file missing"))?;
///     Ok(())
/// }
///
/// let error = run().unwrap_err();
/// assert_eq!(format!("{error:?}"), "cannot read config: file missing");
/// ```
///
/// `E` must implement `Error`, and std's `Box<dyn Error>` does not, so
/// `MainResult<(), Box<dyn Error + Send + Sync>>` does not compile. Use a
/// typed error, or turn the box into a [`Detached`](crate::Detached) with
/// `.map_err(|e| e.detach())`:
///
/// ```
/// use std::{error::Error, io};
///
/// use errortools::{Detached, ErrorExt, MainResult};
///
/// fn load() -> Result<(), Box<dyn Error + Send + Sync>> {
///     Err(io::Error::other("file missing").into())
/// }
///
/// fn run() -> MainResult<(), Detached> {
///     load().map_err(|e| e.detach())?;
///     Ok(())
/// }
///
/// let error = run().unwrap_err();
/// assert_eq!(format!("{error:?}"), "file missing");
/// ```
pub type MainResult<T, E, F = OneLine> = Result<T, MainError<E, F>>;

/// A strategy that writes `F`, then the error's [`Suggestion`] after `S`.
///
/// `S` and the hint are written only if the hint is non-empty, so an error
/// without a hint leaves no trailing separator.
///
/// ```
/// use std::fmt;
///
/// use errortools::{ErrorExt, Suggest, WithSuggestion};
///
/// #[derive(Debug, thiserror::Error)]
/// enum PortError {
///     #[error("port in use")]
///     InUse,
///     #[error("port closed")]
///     Closed,
/// }
///
/// impl Suggest for PortError {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         match self {
///             Self::InUse => f.write_str("help: pass --port"),
///             Self::Closed => Ok(()),
///         }
///     }
/// }
///
/// assert_eq!(PortError::InUse.formatted::<WithSuggestion>().to_string(), "port in use\nhelp: pass --port");
/// assert_eq!(PortError::Closed.formatted::<WithSuggestion>().to_string(), "port closed");
/// ```
pub type WithSuggestion<F = OneLine, S = NewLine> = (F, Then<S, Suggestion>);

/// The error half of [`MainResult`]: owns an error `E` whose `Debug` renders
/// through the strategy `F`.
///
/// ```
/// use errortools::{Chain, MainError};
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("cannot start")]
/// struct Start(#[source] Bind);
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("address in use")]
/// struct Bind;
///
/// let error = MainError::<_, Chain>::new(Start(Bind));
/// assert_eq!(format!("{error:?}"), "cannot start\n└─ address in use");
/// ```
// Must never implement `Error`: the blanket `From<S: Error>` below would
// overlap with std's `From<T> for T`.
#[derive_where(Clone, PartialEq, Eq, Hash; E)]
#[must_use = "a `MainError` should be returned from `main` or rendered"]
pub struct MainError<E, F = OneLine>(E, PhantomData<fn() -> F>);

impl<E, F> MainError<E, F> {
    /// Wraps `error` so its `Debug` renders through `F`.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::MainError;
    ///
    /// let error = MainError::<_>::new(io::Error::other("boom"));
    /// assert_eq!(format!("{error:?}"), "boom");
    /// ```
    pub const fn new(error: E) -> Self {
        Self(error, PhantomData)
    }

    /// Returns a reference to the wrapped error.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::MainError;
    ///
    /// let error = MainError::<_>::new(io::Error::other("boom"));
    /// assert_eq!(error.inner().to_string(), "boom");
    /// ```
    pub const fn inner(&self) -> &E {
        &self.0
    }

    /// Unwraps the error and drops the strategy.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::MainError;
    ///
    /// let error = MainError::<_>::new(io::Error::other("boom"));
    /// assert_eq!(error.into_inner().to_string(), "boom");
    /// ```
    pub fn into_inner(self) -> E {
        self.0
    }
}

/// Renders the error through `F` on a fresh formatter. This is what `main`
/// prints after `Error: `.
impl<E, F: Format<E>> fmt::Debug for MainError<E, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        isolated::<E, F>(&self.0, f)
    }
}

/// Builds `E` from `source`, so `?` lifts both `E` and any error `E` converts
/// from.
///
/// ```
/// use std::io;
///
/// use errortools::MainError;
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("cannot read config")]
/// struct Config(#[from] io::Error);
///
/// let error: MainError<Config> = io::Error::other("file missing").into();
/// assert_eq!(format!("{error:?}"), "cannot read config: file missing");
/// ```
impl<S: Error, E: From<S>, F> From<S> for MainError<E, F> {
    fn from(source: S) -> Self {
        Self::new(E::from(source))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ErrorExt, Pretty, Suggest};

    /// An error with a hint when `hint` is non-empty.
    #[derive(Debug, thiserror::Error)]
    #[error("port in use")]
    struct PortInUse {
        hint: &'static str,
    }

    impl Suggest for PortInUse {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.hint)
        }
    }

    struct TestCase {
        name: &'static str,
        hint: &'static str,
        expected: &'static str,
    }

    /// 1. Render errors with and without a hint through `WithSuggestion`.
    /// 2. Expect the hint on the next line, and no trailing newline without a hint.
    #[test]
    fn with_suggestion_writes_newline_only_before_hint() {
        let test_cases = [
            TestCase {
                name: "hint",
                hint: "help: pass --port",
                expected: "port in use\nhelp: pass --port",
            },
            TestCase {
                name: "no hint",
                hint: "",
                expected: "port in use",
            },
        ];

        for test_case in test_cases {
            let error = PortInUse {
                hint: test_case.hint,
            };

            let rendered = error.formatted::<WithSuggestion>().to_string();

            assert_eq!(
                rendered, test_case.expected,
                "Test case: {}",
                test_case.name
            );
        }
    }

    /// 1. Wrap an error in `MainError` with `Pretty`.
    /// 2. Render it with `{:>40?}`.
    /// 3. Expect the plain `Pretty` output.
    #[test]
    fn main_error_debug_ignores_flags() {
        let error = MainError::<_, Pretty>::new(PortInUse { hint: "" });

        assert_eq!(format!("{error:>40?}"), "port in use");
    }
}
