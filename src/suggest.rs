//! The [`Suggest`] trait and the [`Suggestion`] strategy.

use core::fmt;

use crate::{Format, WithContext};

/// A hint for how to fix an error.
///
/// The default `fmt` writes nothing, so a type implements only the hints it
/// has. [`Suggestion`] renders the hint of the outermost error; it does not
/// walk the source chain. [`WithContext`] forwards to its wrapped error.
///
/// ```
/// use std::fmt;
///
/// use errortools::{Formatted, Suggest, Suggestion};
///
/// #[derive(Debug, thiserror::Error)]
/// enum EnvError {
///     #[error("missing .env")]
///     Missing,
///     #[error("bad line")]
///     BadLine,
/// }
///
/// impl Suggest for EnvError {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         match self {
///             Self::Missing => f.write_str("copy .env.example to .env"),
///             Self::BadLine => Ok(()),
///         }
///     }
/// }
///
/// assert_eq!(Formatted::<_, Suggestion>::new(EnvError::Missing).to_string(), "copy .env.example to .env");
/// assert_eq!(Formatted::<_, Suggestion>::new(EnvError::BadLine).to_string(), "");
/// ```
///
/// The `ManyErrors` layouts (`Tree`, `List`, `Bullets`, `Joined`) do not
/// print hints, and `ManyErrors` does not implement `Suggest`. To show them,
/// render the tree, then the hint of each leaf that has one:
///
/// ```
/// # #[cfg(feature = "alloc")] {
/// use std::fmt::{self, Write};
///
/// use errortools::{ErrorExt, ManyErrors, Suggest, Suggestion, Tree};
///
/// #[derive(Debug, thiserror::Error)]
/// enum EnvError {
///     #[error("missing .env")]
///     Missing,
///     #[error("bad line")]
///     BadLine,
/// }
///
/// impl Suggest for EnvError {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         match self {
///             Self::Missing => f.write_str("copy .env.example to .env"),
///             Self::BadLine => Ok(()),
///         }
///     }
/// }
///
/// let errors: ManyErrors<_> = ManyErrors::from_iter([EnvError::Missing, EnvError::BadLine]);
///
/// let mut out = errors.formatted::<Tree>().to_string();
/// for leaf in errors.leaves() {
///     let hint = leaf.formatted::<Suggestion>().to_string();
///     if !hint.is_empty() {
///         write!(out, "\nhelp: {hint}").unwrap();
///     }
/// }
/// assert_eq!(out, "2 errors:\n├─ missing .env\n└─ bad line\nhelp: copy .env.example to .env");
/// # }
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no suggestion to render",
    label = "`{Self}` does not implement `Suggest`",
    note = "implement `Suggest` for `{Self}`; an empty impl is enough for a type with no hint"
)]
pub trait Suggest {
    /// Writes the hint for `self` to `f`. The default writes nothing.
    ///
    /// On a type that also implements `Display`, `x.fmt(f)` is ambiguous.
    /// Call `Suggest::fmt(&x, f)` instead.
    ///
    /// ```
    /// use errortools::{Formatted, Suggest, Suggestion};
    ///
    /// struct NoHint;
    ///
    /// impl Suggest for NoHint {}
    ///
    /// assert_eq!(Formatted::<_, Suggestion>::new(NoHint).to_string(), "");
    /// ```
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

/// Forwards to `T`.
impl<T: Suggest + ?Sized> Suggest for &T {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Suggest::fmt(*self, f)
    }
}

/// Forwards to the wrapped error.
///
/// ```
/// use std::fmt;
///
/// use errortools::{Formatted, Suggest, Suggestion, WithContext};
///
/// struct Missing;
///
/// impl Suggest for Missing {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         f.write_str("create it")
///     }
/// }
///
/// let error = WithContext::new("loading", Missing);
/// assert_eq!(Formatted::<_, Suggestion>::new(error).to_string(), "create it");
/// ```
impl<C, E: Suggest> Suggest for WithContext<C, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Suggest::fmt(&self.error, f)
    }
}

/// Renders the error's [`Suggest`] hint.
///
/// `WithSuggestion` needs the `std` feature. Without it, spell the same
/// strategy as `(F, Then<NewLine, Suggestion>)`.
///
/// ```
/// use std::fmt;
///
/// use errortools::{ErrorExt, Suggest, Suggestion};
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("port in use")]
/// struct PortInUse;
///
/// impl Suggest for PortInUse {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         f.write_str("pick another port with --port")
///     }
/// }
///
/// assert_eq!(PortInUse.formatted::<Suggestion>().to_string(), "pick another port with --port");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Suggestion;

impl<E: Suggest + ?Sized> Format<E> for Suggestion {
    fn fmt(error: &E, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Suggest::fmt(error, f)
    }
}
