//! Quality of life utilities for error handling in Rust.
#![cfg_attr(not(any(feature = "std", test)), no_std)]
#![warn(missing_docs)]

#[cfg(feature = "alloc")]
extern crate alloc;

use core::{error::Error, fmt, iter, marker::PhantomData};

use derive_where::derive_where;

mod chain;
mod compose;
mod connectors;
pub mod indent;
mod oneline;

pub use chain::Chain;
pub use compose::{
    AsDisplay, ColonSpace, Empty, Format, Formatted, NewLine, SemicolonSpace, Sep, Space, Then,
};
pub use connectors::{Ascii, Connectors, TreeConnectors, Unicode};
pub use oneline::OneLine;

/// Iterator over an error and its source chain.
///
/// The first item is `error` itself; subsequent items come from
/// [`Error::source`].
///
/// ```
/// use errortools::sources;
/// use std::io;
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("Failed to read config")]
/// struct ConfigError(#[source] io::Error);
///
/// let error = ConfigError(io::Error::other("disk full"));
/// let messages: Vec<String> = sources(&error).map(ToString::to_string).collect();
/// assert_eq!(messages, ["Failed to read config", "disk full"]);
/// ```
pub fn sources<'a>(error: &'a dyn Error) -> impl Iterator<Item = &'a dyn Error> + 'a {
    iter::successors(Some(error), |e| Error::source(*e))
}

/// A helper trait to format errors.
pub trait FormatError {
    /// Formats the error in a single line concatenated by `: `.
    fn one_line(&self) -> FormattedRef<'_, Self, OneLine> {
        self.formatted::<OneLine>()
    }

    /// Formats the error as an indented source-chain ladder.
    ///
    /// For aggregate many-error rendering (branching tree) see
    /// `ManyErrors::tree` (requires the `alloc` feature).
    fn chain(&self) -> FormattedRef<'_, Self, Chain> {
        self.formatted::<Chain>()
    }

    /// Formats the error using a custom [`Format`] strategy.
    ///
    /// Available on any [`Error`] via the blanket impl. Types that should
    /// render even when they don't implement `Error` provide an unbounded
    /// inherent twin that shadows this method and returns the same wrapper —
    /// see `ManyErrors::formatted` (requires the `alloc` feature).
    fn formatted<F>(&self) -> FormattedRef<'_, Self, F> {
        FormattedRef::new(self)
    }
}

impl<E: Error + ?Sized> FormatError for E {}

/// A borrowing error wrapper that uses a static [`Format`] strategy for
/// [`fmt::Display`] — the by-reference twin of [`Formatted`].
///
/// Returned by the borrowing helpers ([`FormatError::one_line`],
/// [`FormatError::chain`], [`FormatError::formatted`], `ManyErrors::tree`, …).
/// It borrows `E` rather than storing a `&E` by value, so its `Display` needs
/// only `F: Format<E>` (never `F: Format<&E>`) and `E` may be unsized, such as
/// `dyn Error`.
///
/// `F` is a type-level tag, exactly as in [`Formatted`].
#[derive_where(Clone, Copy)]
#[derive_where(PartialEq, Eq, Hash; E)]
#[must_use = "a formatting wrapper does nothing unless displayed"]
pub struct FormattedRef<'a, E: ?Sized, F = OneLine>(&'a E, PhantomData<fn() -> F>);

impl<'a, E: ?Sized, F> FormattedRef<'a, E, F> {
    /// Borrows `error` so its `Display` impl uses the [`Format`] strategy `F`.
    pub const fn new(error: &'a E) -> Self {
        FormattedRef(error, PhantomData)
    }
}

/// Renders the borrowed value via the strategy `F`; the only requirement is
/// `F: Format<E>`, as for [`Formatted`].
impl<E: ?Sized, F: Format<E>> fmt::Display for FormattedRef<'_, E, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        F::fmt(self.0, f)
    }
}

/// Same `{ error, format }` shape as [`Formatted`]'s `Debug`, under the name
/// `FormattedRef`; the strategy is materialized via [`Default`].
impl<E: fmt::Debug + ?Sized, F: fmt::Debug + Default> fmt::Debug for FormattedRef<'_, E, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FormattedRef")
            .field("error", &self.0)
            .field("format", &F::default())
            .finish()
    }
}
