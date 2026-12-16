//! The [`Pretty`] strategy.

use core::{
    error::Error,
    fmt::{self, Write},
    iter,
};

use super::lines::Indented;
use crate::{Format, sources::walk};

/// Continuation prefix of every source line.
const SOURCE_INDENT: &str = "      ";

/// Writes the error the way std `Report::pretty(true)` does.
///
/// The top message comes first. Sources follow a `Caused by:` line: one
/// source is indented by six spaces; two or more are numbered from 0.
///
/// ```
/// use errortools::ErrorExt;
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("{0}")]
/// struct Msg(&'static str, #[source] Option<Box<Msg>>);
///
/// let error = Msg("top", Some(Box::new(Msg("mid", Some(Box::new(Msg("root", None)))))));
/// assert_eq!(error.pretty().to_string(), "top\n\nCaused by:\n   0: mid\n   1: root");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pretty;

impl<E: Error + ?Sized> Format<E> for Pretty {
    fn fmt(error: &E, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut messages = walk(&error);

        if let Some(top) = messages.next() {
            write!(f, "{top}")?;
        }

        let Some(first) = messages.next() else {
            return Ok(());
        };
        let mut rest = messages.peekable();
        let numbered = rest.peek().is_some();

        f.write_str("\n\nCaused by:")?;

        for (index, cause) in iter::once(first).chain(rest).enumerate() {
            f.write_char('\n')?;
            let mut indented = Indented::new(&mut *f, SOURCE_INDENT);
            if numbered {
                write!(indented, "{index: >4}: {cause}")?;
            } else {
                write!(indented, "{SOURCE_INDENT}{cause}")?;
            }
        }

        Ok(())
    }
}
