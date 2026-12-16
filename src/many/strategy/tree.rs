//! The [`Tree`] strategy.

use core::{
    error::Error,
    fmt::{self, Display},
    marker::PhantomData,
};

use derive_where::derive_where;

use super::rows::{self, Rows};
use crate::{Format, Glyphs, ManyErrors, Unicode};

/// Writes a [`ManyErrors`] as a tree drawn with `G`.
///
/// A header counts the leaves. Each leaf writes its chain joined by `: `.
/// Continuation lines of a multi-line message or label align under its first
/// character, `\r\n` counts as a line break, and no line ends in whitespace.
///
/// ```
/// use std::io;
///
/// use errortools::{Ascii, ErrorExt, ManyErrors, Tree};
///
/// let mut region = ManyErrors::default();
/// region.push(io::Error::other("timed out"));
/// region.push(io::Error::other("refused"));
///
/// let mut errors = ManyErrors::default();
/// errors.push_group("us-east-1", region);
/// errors.push(io::Error::other("quota\nexceeded"));
///
/// assert_eq!(
///     errors.formatted::<Tree>().to_string(),
///     "3 errors:\n├─ us-east-1 (2 errors):\n│  ├─ timed out\n│  └─ refused\n└─ quota\n   exceeded",
/// );
/// assert_eq!(
///     errors.formatted::<Tree<Ascii>>().to_string(),
///     "3 errors:\n|- us-east-1 (2 errors):\n|  |- timed out\n|  `- refused\n`- quota\n   exceeded",
/// );
/// ```
#[derive_where(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Tree<G: Glyphs = Unicode>(PhantomData<fn() -> G>);

/// Prints the glyph type, built with [`Default`].
impl<G: Glyphs + fmt::Debug + Default> fmt::Debug for Tree<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Tree").field(&G::default()).finish()
    }
}

/// Marks a row with the branch glyph, or the last-child glyph for the last
/// sibling; continuation lines get the pipe, or the gap under the last sibling.
impl<G: Glyphs> Rows for Tree<G> {
    const INDENT: &'static str = "";

    fn marker(_index: usize, last: bool) -> impl Display {
        let glyphs = G::get();
        if last { glyphs.last } else { glyphs.branch }
    }

    fn under(_index: usize, last: bool) -> impl Display {
        let glyphs = G::get();
        if last { glyphs.gap } else { glyphs.pipe }
    }
}

impl<E: Error, L: Display, G: Glyphs> Format<ManyErrors<E, L>> for Tree<G> {
    fn fmt(errors: &ManyErrors<E, L>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        rows::draw::<Self, E, L>(errors, f)
    }
}
