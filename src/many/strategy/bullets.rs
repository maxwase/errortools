//! The [`Bullets`] strategy.

use core::{
    error::Error,
    fmt::{self, Display},
};

use super::rows::{self, Rows};
use crate::{Format, ManyErrors};

/// Writes a [`ManyErrors`] as a bulleted list.
///
/// A header counts the leaves. Top-level rows are indented by two spaces, and
/// a group's rows start under the first character of its text. Each leaf
/// writes its chain joined by `: `. Continuation lines align under the text,
/// `\r\n` counts as a line break, and no line ends in whitespace.
///
/// ```
/// use std::io;
///
/// use errortools::{Bullets, ErrorExt, ManyErrors};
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
///     errors.formatted::<Bullets>().to_string(),
///     "3 errors:\n  • us-east-1 (2 errors):\n    • timed out\n    • refused\n  • quota\n    exceeded",
/// );
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Bullets;

/// Marks every row with `• `; continuation lines get two spaces.
impl Rows for Bullets {
    const INDENT: &'static str = "  ";

    fn marker(_index: usize, _last: bool) -> impl Display {
        "• "
    }

    fn under(_index: usize, _last: bool) -> impl Display {
        "  "
    }
}

impl<E: Error, L: Display> Format<ManyErrors<E, L>> for Bullets {
    fn fmt(errors: &ManyErrors<E, L>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        rows::draw::<Self, E, L>(errors, f)
    }
}
