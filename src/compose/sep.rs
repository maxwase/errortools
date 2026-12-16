//! Separators: strategies that ignore the value and write a fixed string.

use core::fmt;

use super::Format;

/// A fixed string that a strategy tuple writes between its elements.
///
/// Every `Sep` is a [`Format`] strategy for any value: it writes
/// [`Sep::SEP`] and ignores the value.
///
/// ```
/// use errortools::{AsDisplay, Formatted, Sep};
///
/// struct Arrow;
///
/// impl Sep for Arrow {
///     const SEP: &'static str = " -> ";
/// }
///
/// let rendered = Formatted::<_, (AsDisplay, Arrow, AsDisplay)>::new("x").to_string();
/// assert_eq!(rendered, "x -> x");
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a separator",
    note = "implement `Sep` with `const SEP: &'static str`"
)]
pub trait Sep {
    /// The string the separator writes.
    const SEP: &'static str;
}

#[diagnostic::do_not_recommend]
impl<S: Sep, T: ?Sized> Format<T> for S {
    fn fmt(_: &T, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(S::SEP)
    }
}

/// Separator that writes `": "`.
///
/// ```
/// use errortools::{ColonSpace, Formatted};
///
/// assert_eq!(Formatted::<_, ColonSpace>::new(()).to_string(), ": ");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ColonSpace;

impl Sep for ColonSpace {
    const SEP: &'static str = ": ";
}

/// Separator that writes `"; "`.
///
/// ```
/// use errortools::{Formatted, SemicolonSpace};
///
/// assert_eq!(Formatted::<_, SemicolonSpace>::new(()).to_string(), "; ");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SemicolonSpace;

impl Sep for SemicolonSpace {
    const SEP: &'static str = "; ";
}

/// Separator that writes a line feed.
///
/// ```
/// use errortools::{Formatted, NewLine};
///
/// assert_eq!(Formatted::<_, NewLine>::new(()).to_string(), "\n");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NewLine;

impl Sep for NewLine {
    const SEP: &'static str = "\n";
}

/// Separator that writes a single space.
///
/// ```
/// use errortools::{Formatted, Space};
///
/// assert_eq!(Formatted::<_, Space>::new(()).to_string(), " ");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Space;

impl Sep for Space {
    const SEP: &'static str = " ";
}

#[cfg(test)]
mod tests {
    use crate::Formatted;

    use super::*;

    /// Render `()` through each built-in separator and expect its string.
    #[test]
    fn sep_writes_const() {
        struct TestCase {
            name: &'static str,
            rendered: String,
            expected: &'static str,
        }

        let test_cases = [
            TestCase {
                name: "colon space",
                rendered: Formatted::<_, ColonSpace>::new(()).to_string(),
                expected: ": ",
            },
            TestCase {
                name: "semicolon space",
                rendered: Formatted::<_, SemicolonSpace>::new(()).to_string(),
                expected: "; ",
            },
            TestCase {
                name: "new line",
                rendered: Formatted::<_, NewLine>::new(()).to_string(),
                expected: "\n",
            },
            TestCase {
                name: "space",
                rendered: Formatted::<_, Space>::new(()).to_string(),
                expected: " ",
            },
        ];

        for test_case in test_cases {
            assert_eq!(
                test_case.rendered, test_case.expected,
                "Test case: {}",
                test_case.name
            );
        }
    }
}
