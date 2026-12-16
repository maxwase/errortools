//! The [`OneLine`] strategy.

use core::{
    error::Error,
    fmt::{self, Write},
    marker::PhantomData,
};

use derive_where::derive_where;

use crate::{ColonSpace, Format, Sep, sources::walk};

/// Writes the error and its sources on one line, joined by `S`.
///
/// Inside messages, `\n` and `\r` are written as the two-character escapes
/// `\n` and `\r`. Without line breaks, the output matches std `Report`'s
/// single-line form.
///
/// The "no `\n`" rule covers message text only. A separator the user
/// picks, such as [`NewLine`](crate::NewLine), is written as is.
///
/// ```
/// use std::io;
///
/// use errortools::{ErrorExt, NewLine, OneLine, SemicolonSpace};
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("failed to load\nconfig")]
/// struct LoadError(#[source] io::Error);
///
/// let error = LoadError(io::Error::other("disk full"));
/// assert_eq!(error.one_line().to_string(), r"failed to load\nconfig: disk full");
/// assert_eq!(
///     error.formatted::<OneLine<SemicolonSpace>>().to_string(),
///     r"failed to load\nconfig; disk full",
/// );
/// assert_eq!(
///     error.formatted::<OneLine<NewLine>>().to_string(),
///     "failed to load\\nconfig\ndisk full",
/// );
/// ```
#[derive_where(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct OneLine<S: Sep = ColonSpace>(PhantomData<fn() -> S>);

/// Prints the separator type, built with [`Default`].
impl<S: Sep + fmt::Debug + Default> fmt::Debug for OneLine<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("OneLine").field(&S::default()).finish()
    }
}

impl<E: Error + ?Sized, S: Sep> Format<E> for OneLine<S> {
    fn fmt(error: &E, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut messages = walk(&error);

        if let Some(top) = messages.next() {
            write!(Escaped(f), "{top}")?;
        }

        for message in messages {
            f.write_str(S::SEP)?;
            write!(Escaped(f), "{message}")?;
        }

        Ok(())
    }
}

/// A [`fmt::Write`] adapter that writes `\n` and `\r` as escapes.
pub(crate) struct Escaped<'a, W: ?Sized>(pub(crate) &'a mut W);

impl<W: Write + ?Sized> Write for Escaped<'_, W> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for piece in s.split_inclusive(['\n', '\r']) {
            let (text, escape) = split_line_break(piece);
            self.0.write_str(text)?;
            self.0.write_str(escape)?;
        }

        Ok(())
    }
}

/// Splits a trailing `\n` or `\r` off `piece` and returns it as an escape.
fn split_line_break(piece: &str) -> (&str, &'static str) {
    if let Some(text) = piece.strip_suffix('\n') {
        (text, r"\n")
    } else if let Some(text) = piece.strip_suffix('\r') {
        (text, r"\r")
    } else {
        (piece, "")
    }
}
