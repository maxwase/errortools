//! The [`List`] strategy.

use core::{
    error::Error,
    fmt::{self, Display},
    iter,
};

use super::rows::{self, Rows};
use crate::{Format, ManyErrors, strategy::lines::repeat};

/// Writes a [`ManyErrors`] as a numbered list.
///
/// A header counts the leaves. Each group numbers its children from 1, and
/// their rows start under the first character of the group's text. Each leaf
/// writes its chain joined by `: `. Continuation lines align under the text,
/// `\r\n` counts as a line break, and no line ends in whitespace.
///
/// ```
/// use std::io;
///
/// use errortools::{ErrorExt, List, ManyErrors};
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
///     errors.formatted::<List>().to_string(),
///     "3 errors:\n1. us-east-1 (2 errors):\n   1. timed out\n   2. refused\n2. quota\n   exceeded",
/// );
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct List;

/// Marks the row at `index` with `{index + 1}. `; continuation lines get as
/// many spaces as the marker is wide.
impl Rows for List {
    const INDENT: &'static str = "";

    fn marker(index: usize, _last: bool) -> impl Display {
        fmt::from_fn(move |f| write!(f, "{}. ", index + 1))
    }

    fn under(index: usize, _last: bool) -> impl Display {
        repeat(" ", digits(index + 1) + ". ".len())
    }
}

/// Returns the number of decimal digits in `number`.
fn digits(number: usize) -> usize {
    iter::successors(Some(number), |rest| (*rest >= 10).then_some(rest / 10)).count()
}

impl<E: Error, L: Display> Format<ManyErrors<E, L>> for List {
    fn fmt(errors: &ManyErrors<E, L>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        rows::draw::<Self, E, L>(errors, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Count the digits of numbers around powers of ten and expect the decimal width.
    #[test]
    fn digits_counts_decimal_width() {
        struct TestCase {
            name: &'static str,
            number: usize,
            expected: usize,
        }

        let cases = [
            TestCase {
                name: "zero",
                number: 0,
                expected: 1,
            },
            TestCase {
                name: "largest one digit",
                number: 9,
                expected: 1,
            },
            TestCase {
                name: "smallest two digits",
                number: 10,
                expected: 2,
            },
            TestCase {
                name: "largest two digits",
                number: 99,
                expected: 2,
            },
            TestCase {
                name: "smallest three digits",
                number: 100,
                expected: 3,
            },
        ];

        for TestCase {
            name,
            number,
            expected,
        } in cases
        {
            assert_eq!(digits(number), expected, "Test case: {name}");
        }
    }
}
