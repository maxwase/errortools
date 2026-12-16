//! Sequential composition: tuples of strategies, [`Then`] and [`Empty`].
//!
//! A tuple of strategies is itself a strategy: each element writes in order
//! against the same value. The tuple implements [`Format<T>`] exactly when
//! every element does. Each element renders through a fresh formatter, so
//! flags of the outer formatter do not reach the pieces.

use core::{
    fmt::{self, Write},
    marker::PhantomData,
};

use derive_where::derive_where;

use super::{Format, Render};

/// [`Format`] strategy that writes nothing.
///
/// ```
/// use errortools::{AsDisplay, Empty, Formatted};
///
/// assert_eq!(Formatted::<_, Empty>::new("x").to_string(), "");
/// assert_eq!(Formatted::<_, (AsDisplay, Empty)>::new("x").to_string(), "x");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Empty;

impl<T: ?Sized> Format<T> for Empty {
    fn fmt(_: &T, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

/// [`Format`] strategy that writes `S`, then `R`, but only if `R` writes
/// something.
///
/// `S` is written just before the first non-empty piece of `R`'s output, so
/// nothing is buffered. `R` renders through a fresh formatter.
///
/// ```
/// use errortools::{AsDisplay, Empty, Formatted, NewLine, Then};
///
/// let written = Formatted::<_, (AsDisplay, Then<NewLine, AsDisplay>)>::new("x");
/// assert_eq!(written.to_string(), "x\nx");
///
/// let skipped = Formatted::<_, (AsDisplay, Then<NewLine, Empty>)>::new("x");
/// assert_eq!(skipped.to_string(), "x");
/// ```
#[derive_where(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Then<S, R>(PhantomData<fn() -> (S, R)>);

/// Prints the inner strategies, built with [`Default`].
impl<S: fmt::Debug + Default, R: fmt::Debug + Default> fmt::Debug for Then<S, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Then")
            .field(&S::default())
            .field(&R::default())
            .finish()
    }
}

impl<T, S, R> Format<T> for Then<S, R>
where
    T: ?Sized,
    S: Format<T>,
    R: Format<T>,
{
    fn fmt(value: &T, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut writer = SepFirst::<T, S> {
            inner: f,
            value,
            pending: true,
            sep: PhantomData,
        };
        write!(writer, "{}", Render::<T, R>::new(value))
    }
}

/// A [`fmt::Write`] adapter that writes `S` before the first non-empty chunk
/// and passes everything through.
struct SepFirst<'a, 'b, T: ?Sized, S> {
    inner: &'a mut fmt::Formatter<'b>,
    value: &'a T,
    pending: bool,
    sep: PhantomData<fn() -> S>,
}

impl<T: ?Sized, S: Format<T>> Write for SepFirst<'_, '_, T, S> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if s.is_empty() {
            return Ok(());
        }

        if self.pending {
            self.pending = false;
            S::fmt(self.value, self.inner)?;
        }

        self.inner.write_str(s)
    }
}

/// Implements [`Format<T>`] for one tuple arity; elements write left to right.
macro_rules! impl_tuple_format {
    ($($E:ident),+) => {
        impl<T: ?Sized, $($E: Format<T>),+> Format<T> for ($($E,)+) {
            fn fmt(value: &T, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                $(write!(f, "{}", Render::<T, $E>::new(value))?;)+
                Ok(())
            }
        }
    };
}

impl_tuple_format!(A, B);
impl_tuple_format!(A, B, C);
impl_tuple_format!(A, B, C, D);
impl_tuple_format!(A, B, C, D, E);
impl_tuple_format!(A, B, C, D, E, F);

#[cfg(test)]
mod tests {
    use crate::{AsDisplay, ColonSpace, Formatted, NewLine};

    use super::*;

    /// Render `"x"` through `(AsDisplay, Then<NewLine, Empty>)` and expect `"x"`.
    #[test]
    fn then_skips_sep_when_right_empty() {
        let rendered = Formatted::<_, (AsDisplay, Then<NewLine, Empty>)>::new("x").to_string();

        assert_eq!(rendered, "x");
    }

    /// Render `"x"` through `(AsDisplay, ColonSpace, AsDisplay)` and expect `"x: x"`.
    #[test]
    fn tuple_runs_in_sequence() {
        let rendered = Formatted::<_, (AsDisplay, ColonSpace, AsDisplay)>::new("x").to_string();

        assert_eq!(rendered, "x: x");
    }

    /// Render `"x"` through a tuple with width 10 and expect no padding.
    #[test]
    fn tuple_ignores_outer_flags() {
        let formatted = Formatted::<_, (AsDisplay, ColonSpace, AsDisplay)>::new("x");

        assert_eq!(format!("{formatted:>10}"), "x: x");
    }
}
