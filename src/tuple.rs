//! Tuples as composite [`Format`] strategies.
//!
//! A tuple of strategies is itself a strategy: each element writes in order
//! against the same value, so `(OneLine, NewLine, Suggestion)` renders the
//! one-line chain, a newline, then the suggestion hint. Bounds compose
//! automatically: the tuple implements [`Format<E>`] exactly when every
//! element does.
//!
//! Every element writes unconditionally. Wrap a trailing pair in
//! [`Then`](crate::separator::Then) to drop a separator whose right side
//! turns out empty.
//!
//! Each element renders through a fresh formatter, so width, precision and
//! other flags of the outer formatter do not reach the pieces (otherwise
//! `{:>20}` would pad every field separately).

use core::fmt;

use crate::{Format, FormattedRef};

/// Implements [`Format<E>`] for one tuple arity; elements write left to right.
macro_rules! impl_tuple_format {
    ($($T:ident),+) => {
        impl<E: ?Sized, $($T: Format<E>),+> Format<E> for ($($T,)+) {
            fn fmt(error: &E, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                $(write!(f, "{}", FormattedRef::<E, $T>::new(error))?;)+
                Ok(())
            }
        }
    };
}

impl_tuple_format!(A, B);
impl_tuple_format!(A, B, C);
impl_tuple_format!(A, B, C, D);
impl_tuple_format!(A, B, C, D, G);
impl_tuple_format!(A, B, C, D, G, H);
