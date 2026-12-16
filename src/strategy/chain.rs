//! The [`Chain`] strategy.

use core::{
    error::Error,
    fmt::{self, Write},
    marker::PhantomData,
};

use derive_where::derive_where;

use super::{
    glyphs::{Glyphs, Unicode},
    lines::{Indented, TrimEnd, repeat},
};
use crate::{Format, sources::walk};

/// Writes the error and its sources as an indented ladder drawn with `G`.
///
/// Each source starts on a new line under the previous message. Continuation
/// lines of a multi-line message align under its first character. `\r\n`
/// counts as a line break, and no line ends in whitespace.
///
/// ```
/// use errortools::{Ascii, Chain, ErrorExt};
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("{0}")]
/// struct Msg(&'static str, #[source] Option<Box<Msg>>);
///
/// let error = Msg("top", Some(Box::new(Msg("mid\nmore", Some(Box::new(Msg("root", None)))))));
/// assert_eq!(error.chain().to_string(), "top\n└─ mid\n   more\n   └─ root");
/// assert_eq!(
///     error.formatted::<Chain<Ascii>>().to_string(),
///     "top\n`- mid\n   more\n   `- root",
/// );
/// ```
#[derive_where(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Chain<G: Glyphs = Unicode>(PhantomData<fn() -> G>);

/// Prints the glyph type, built with [`Default`].
impl<G: Glyphs + fmt::Debug + Default> fmt::Debug for Chain<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Chain").field(&G::default()).finish()
    }
}

/// Writes the top message, then each source at depth `n` after `n - 1` gaps
/// and the last-child glyph; continuation lines get `n` gaps.
impl<E: Error + ?Sized, G: Glyphs> Format<E> for Chain<G> {
    fn fmt(error: &E, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let glyphs = G::get();
        let mut out = TrimEnd::new(f);

        for (depth, error) in walk(&error).enumerate() {
            if let Some(gaps) = depth.checked_sub(1) {
                write!(out, "\n{}{}", repeat(glyphs.gap, gaps), glyphs.last)?;
            }

            let continuation = repeat(glyphs.gap, depth);
            write!(Indented::new(&mut out, continuation), "{error}")?;
        }

        Ok(())
    }
}
