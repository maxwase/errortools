//! Opt-in exit codes: [`Exit`], [`ExitResult`] and [`ExitError`].
//!
//! The exit happens when a rendered `ExitError` is dropped on the main thread. Logging it with `{:?}` and then dropping it exits the process at that point. Log the inner error (`e.inner()`) instead.
//!
//! ```no_run
//! use std::io;
//!
//! use errortools::exit::{Exit, ExitResult};
//!
//! #[derive(Debug, thiserror::Error)]
//! enum AppError {
//!     #[error("failed to read config")]
//!     Config(#[from] io::Error),
//! }
//!
//! impl Exit for AppError {
//!     fn exit_code(&self) -> u8 {
//!         sysexits::ExitCode::Config.into()
//!     }
//! }
//!
//! // Prints `Error: failed to read config: file missing` and exits with code 78.
//! fn main() -> ExitResult<(), AppError> {
//!     Err(io::Error::other("file missing"))?;
//!     Ok(())
//! }
//! ```

use core::{
    error::Error,
    fmt,
    marker::PhantomData,
    sync::atomic::{AtomicBool, Ordering},
};
use std::{process, thread};

use crate::{Format, OneLine, compose::isolated};

/// The process exit code for an error.
///
/// The default is 1, the code std uses when `main` returns `Err`. The crate
/// defines no code constants; [`sysexits`](https://docs.rs/sysexits) has them.
///
/// The crate implements `Exit` for no type. The orphan rule stops you from
/// implementing it for a crate type such as `ManyErrors`, so wrap it in a
/// newtype of your own to use it with [`ExitResult`].
///
/// ```
/// use errortools::exit::Exit;
///
/// #[derive(Debug, thiserror::Error)]
/// enum AppError {
///     #[error("bad config")]
///     Config,
///     #[error("crashed")]
///     Crash,
/// }
///
/// impl Exit for AppError {
///     fn exit_code(&self) -> u8 {
///         match self {
///             Self::Config => sysexits::ExitCode::Config.into(),
///             Self::Crash => 1,
///         }
///     }
/// }
///
/// assert_eq!(AppError::Config.exit_code(), 78);
/// assert_eq!(AppError::Crash.exit_code(), 1);
/// ```
pub trait Exit {
    /// Returns the exit code for `self`. The default is 1.
    ///
    /// ```
    /// use errortools::exit::Exit;
    ///
    /// struct Failed;
    ///
    /// impl Exit for Failed {}
    ///
    /// assert_eq!(Failed.exit_code(), 1);
    /// ```
    fn exit_code(&self) -> u8 {
        1
    }
}

/// A result type for `fn main` whose error renders through the strategy `F`
/// and exits the process with the error's [`Exit`] code.
///
/// ```no_run
/// use errortools::exit::{Exit, ExitResult};
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("something failed")]
/// struct Failed;
///
/// impl Exit for Failed {
///     fn exit_code(&self) -> u8 {
///         3
///     }
/// }
///
/// // Prints `Error: something failed` and exits with code 3.
/// fn main() -> ExitResult<(), Failed> {
///     Err(Failed)?;
///     Ok(())
/// }
/// ```
pub type ExitResult<T, E, F = OneLine> = Result<T, ExitError<E, F>>;

/// The error half of [`ExitResult`]: owns an error `E` and its exit code.
///
/// `Debug` renders `E` through `F` and marks the error as rendered. Dropping
/// a rendered `ExitError` on the thread named `main` exits the process with
/// [`code`](Self::code). Elsewhere, or while the thread is panicking (for
/// example after `unwrap()`), dropping it does nothing.
///
/// ```
/// use std::thread;
///
/// use errortools::exit::{Exit, ExitError};
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("something failed")]
/// struct Failed;
///
/// impl Exit for Failed {}
///
/// let rendered = thread::Builder::new()
///     .name("worker".into())
///     .spawn(|| format!("{:?}", ExitError::<Failed>::from(Failed)))
///     .unwrap()
///     .join()
///     .unwrap();
/// assert_eq!(rendered, "something failed");
/// ```
// Must never implement `Error`: the blanket `From<S: Error>` below would
// overlap with std's `From<T> for T`.
#[must_use = "an `ExitError` should be returned from `main`"]
pub struct ExitError<E, F = OneLine> {
    error: E,
    code: u8,
    rendered: AtomicBool,
    _f: PhantomData<fn() -> F>,
}

impl<E, F> ExitError<E, F> {
    /// Returns the exit code computed when the error was converted.
    ///
    /// ```
    /// use errortools::exit::{Exit, ExitError};
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("bad config")]
    /// struct BadConfig;
    ///
    /// impl Exit for BadConfig {
    ///     fn exit_code(&self) -> u8 {
    ///         sysexits::ExitCode::Config.into()
    ///     }
    /// }
    ///
    /// assert_eq!(ExitError::<BadConfig>::from(BadConfig).code(), 78);
    /// ```
    pub const fn code(&self) -> u8 {
        self.code
    }

    /// Returns a reference to the wrapped error. Log this instead of the
    /// `ExitError`, so the process does not exit on drop.
    ///
    /// ```
    /// use errortools::exit::{Exit, ExitError};
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("bad config")]
    /// struct BadConfig;
    ///
    /// impl Exit for BadConfig {}
    ///
    /// let error = ExitError::<BadConfig>::from(BadConfig);
    /// assert_eq!(error.inner().to_string(), "bad config");
    /// ```
    pub const fn inner(&self) -> &E {
        &self.error
    }
}

/// Renders the error through `F` on a fresh formatter and marks it as
/// rendered. This is what `main` prints after `Error: `.
impl<E, F: Format<E>> fmt::Debug for ExitError<E, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.rendered.store(true, Ordering::Relaxed);
        isolated::<E, F>(&self.error, f)
    }
}

/// Builds `E` from `source` and computes its exit code, so `?` lifts both `E`
/// and any error `E` converts from.
///
/// ```
/// use std::io;
///
/// use errortools::exit::{Exit, ExitError};
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("cannot read config")]
/// struct Config(#[from] io::Error);
///
/// impl Exit for Config {
///     fn exit_code(&self) -> u8 {
///         sysexits::ExitCode::Config.into()
///     }
/// }
///
/// let error: ExitError<Config> = io::Error::other("file missing").into();
/// assert_eq!(error.code(), 78);
/// ```
impl<S: Error, E: From<S> + Exit, F> From<S> for ExitError<E, F> {
    fn from(source: S) -> Self {
        let error = E::from(source);
        let code = error.exit_code();

        Self {
            error,
            code,
            rendered: AtomicBool::new(false),
            _f: PhantomData,
        }
    }
}

/// Exits the process with `code` if the error was rendered, this is the main
/// thread, and the thread is not panicking.
impl<E, F> Drop for ExitError<E, F> {
    fn drop(&mut self) {
        let rendered = *self.rendered.get_mut();
        let on_main_thread = thread::current().name() == Some("main");

        if rendered && on_main_thread && !thread::panicking() {
            process::exit(self.code.into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, thiserror::Error)]
    #[error("something failed")]
    struct Failed;

    impl Exit for Failed {}

    /// 1. Spawn a thread named `worker`.
    /// 2. Render an `ExitError` with `{:?}` on it and drop it.
    /// 3. Join the thread and expect the rendered text.
    #[test]
    fn drop_off_main_thread_does_not_exit() {
        let rendered = thread::Builder::new()
            .name("worker".into())
            .spawn(|| format!("{:?}", ExitError::<Failed>::from(Failed)))
            .unwrap()
            .join()
            .unwrap();

        assert_eq!(rendered, "something failed");
    }
}
