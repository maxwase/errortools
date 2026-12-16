//! The [`Detached`] owned error snapshot.

use alloc::{boxed::Box, string::ToString, vec::Vec};
use core::{error::Error, fmt};

/// An owned snapshot of an error chain: one message per level.
///
/// Build one with [`ErrorExt::detach`](crate::ErrorExt::detach). It holds no
/// borrows and no generic data, so it is `Send + Sync + 'static`. Every source
/// is itself a `Detached`.
///
/// The derived `Clone`, `PartialEq`, `Hash`, `Debug` and the drop glue recurse along the chain, so their depth equals the chain length.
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
/// assert_eq!(detached.to_string(), "failed to load config");
/// assert_eq!(detached.one_line().to_string(), "failed to load config: disk full");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Detached {
    message: Box<str>,
    cause: Option<Box<Detached>>,
}

impl Detached {
    /// Captures `error` and its sources.
    pub(crate) fn capture(error: &(dyn Error + '_)) -> Self {
        let causes: Vec<Box<str>> = crate::sources::walk(error)
            .skip(1)
            .map(message_of)
            .collect();

        let cause = causes.into_iter().rev().fold(None, |cause, message| {
            Some(Box::new(Self { message, cause }))
        });
        Self {
            message: message_of(error),
            cause,
        }
    }

    /// Returns this level's message.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ErrorExt;
    ///
    /// assert_eq!(io::Error::other("disk full").detach().message(), "disk full");
    /// ```
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns the next level, if any.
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
    /// assert_eq!(detached.cause().map(|cause| cause.message()), Some("disk full"));
    /// ```
    #[must_use]
    pub fn cause(&self) -> Option<&Detached> {
        self.cause.as_deref()
    }
}

impl fmt::Display for Detached {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for Detached {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause().map(|cause| cause as _)
    }
}

/// Returns the plain `Display` text of `error`, without formatter flags.
fn message_of(error: &(dyn Error + '_)) -> Box<str> {
    error.to_string().into_boxed_str()
}
