//! Generic formatting core: the [`Format`] trait, the [`Formatted`] wrapper,
//! separators and sequential composition.

use core::{fmt, marker::PhantomData};

use derive_where::derive_where;

use crate::OneLine;

mod sep;
mod seq;

pub use sep::{ColonSpace, NewLine, SemicolonSpace, Sep, Space};
pub use seq::{Empty, Then};

/// A static strategy that formats a value of type `T`.
///
/// A strategy is a type-level tag: it is never instantiated, and
/// [`Format::fmt`] takes the value instead of `&self`. Each strategy declares
/// its own bounds on `T`; the trait imposes nothing beyond `?Sized`.
///
/// Formatter flags (width, precision, fill) are ignored by every strategy.
///
/// ```
/// use core::fmt;
///
/// use errortools::{Format, Formatted};
///
/// struct Shout;
///
/// impl Format<&str> for Shout {
///     fn fmt(value: &&str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         write!(f, "{}!", value.to_uppercase())
///     }
/// }
///
/// let rendered = Formatted::<_, Shout>::new("hello").to_string();
/// assert_eq!(rendered, "HELLO!");
/// ```
///
/// A strategy that has no impl for the value type is a compile error where
/// the wrapper is displayed:
///
/// ```compile_fail,E0599
/// use errortools::{Formatted, Unicode};
///
/// let rendered = Formatted::<_, Unicode>::new("boom").to_string();
/// ```
#[diagnostic::on_unimplemented(
    message = "the strategy `{Self}` cannot format `{T}`",
    label = "`{Self}` does not implement `Format<{T}>`",
    note = "implement `Format<{T}>` for `{Self}`, or pick a strategy that supports this type"
)]
pub trait Format<T: ?Sized> {
    /// Writes `value` to `f` using the strategy.
    fn fmt(value: &T, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

/// [`Format`] strategy that writes the value's own [`fmt::Display`] output.
///
/// ```
/// use errortools::{AsDisplay, Formatted};
///
/// assert_eq!(Formatted::<_, AsDisplay>::new(42).to_string(), "42");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AsDisplay;

impl<T: fmt::Display + ?Sized> Format<T> for AsDisplay {
    fn fmt(value: &T, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(value, f)
    }
}

/// An owning wrapper whose [`fmt::Display`] and [`fmt::Debug`] render the
/// value through the [`Format`] strategy `F`.
///
/// `Debug` renders through `F` too, so `{:?}` in logging macros shows the
/// rendered text.
///
/// ```
/// use errortools::{AsDisplay, ColonSpace, Formatted};
///
/// let rendered = Formatted::<_, (AsDisplay, ColonSpace, AsDisplay)>::new("x");
/// assert_eq!(rendered.to_string(), "x: x");
/// assert_eq!(format!("{rendered:?}"), "x: x");
/// ```
#[derive_where(Clone, Copy, PartialEq, Eq, Hash; T)]
#[must_use = "a formatting wrapper does nothing unless displayed"]
pub struct Formatted<T, F = OneLine>(T, PhantomData<fn() -> F>);

impl<T, F> Formatted<T, F> {
    /// Wraps `value` so it renders through the strategy `F`.
    ///
    /// ```
    /// use errortools::{AsDisplay, Formatted};
    ///
    /// assert_eq!(Formatted::<_, AsDisplay>::new("x").to_string(), "x");
    /// ```
    pub const fn new(value: T) -> Self {
        Formatted(value, PhantomData)
    }

    /// Returns a reference to the wrapped value.
    ///
    /// ```
    /// use errortools::{AsDisplay, Formatted};
    ///
    /// let formatted = Formatted::<_, AsDisplay>::new("x");
    /// assert_eq!(formatted.inner().to_string(), "x");
    /// ```
    pub const fn inner(&self) -> &T {
        &self.0
    }

    /// Unwraps the value and drops the strategy.
    ///
    /// ```
    /// use errortools::{AsDisplay, Formatted};
    ///
    /// let formatted = Formatted::<_, AsDisplay>::new("x");
    /// assert_eq!(formatted.into_inner().to_string(), "x");
    /// ```
    pub fn into_inner(self) -> T {
        self.0
    }
}

/// Renders through `F` on a fresh formatter, so outer flags are ignored.
impl<T, F: Format<T>> fmt::Display for Formatted<T, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", fmt::from_fn(|f| F::fmt(&self.0, f)))
    }
}

/// Same output as [`fmt::Display`].
impl<T, F: Format<T>> fmt::Debug for Formatted<T, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1. Wrap `"x"` with the strategy `(AsDisplay, ColonSpace, AsDisplay)`.
    /// 2. Expect `Debug` output to equal `Display` output.
    #[test]
    fn formatted_debug_equals_display() {
        let formatted = Formatted::<_, (AsDisplay, ColonSpace, AsDisplay)>::new("x");

        assert_eq!(format!("{formatted:?}"), formatted.to_string());
    }

    /// 1. Render `"x"` with `{:>10}` and `{:>10?}` through `AsDisplay`, a tuple and a top-level `Then`.
    /// 2. Expect no padding.
    #[test]
    fn formatted_ignores_formatter_flags() {
        use crate::{NewLine, Then};

        struct TestCase {
            name: &'static str,
            display: String,
            debug: String,
            expected: &'static str,
        }

        let as_display = Formatted::<_, AsDisplay>::new("x");
        let tuple = Formatted::<_, (AsDisplay, ColonSpace, AsDisplay)>::new("x");
        let then = Formatted::<_, Then<NewLine, AsDisplay>>::new("x");
        let test_cases = [
            TestCase {
                name: "as display",
                display: format!("{as_display:>10}"),
                debug: format!("{as_display:>10?}"),
                expected: "x",
            },
            TestCase {
                name: "tuple",
                display: format!("{tuple:>10}"),
                debug: format!("{tuple:>10?}"),
                expected: "x: x",
            },
            TestCase {
                name: "top-level then",
                display: format!("{then:>10}"),
                debug: format!("{then:>10?}"),
                expected: "\nx",
            },
        ];

        for test_case in test_cases {
            assert_eq!(
                test_case.display, test_case.expected,
                "Test case: {}",
                test_case.name
            );
            assert_eq!(
                test_case.debug, test_case.expected,
                "Test case: {}",
                test_case.name
            );
        }
    }
}
