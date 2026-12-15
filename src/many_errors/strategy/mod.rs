//! Aggregate format strategies for [`ManyErrors`](crate::ManyErrors): [`Tree`], [`List`], [`Bullets`], [`Joined`].
//!
//! All strategies implement [`Format<ManyErrors<…>>`], so they work with both
//! the owned [`Formatted`](crate::Formatted) and the borrowing
//! [`FormattedRef`](crate::FormattedRef) wrappers.
//!
//! `Summary` is the crate-internal shallow strategy backing the default
//! [`Display`]: own text only, no source chains.
//!
//! # Authoring a custom aggregate strategy
//!
//! A custom strategy is a unit type implementing
//! [`Format<ManyErrors<…>>`](crate::Format). Match on the public
//! [`ManyErrors`](crate::ManyErrors) and [`Node`](crate::Node) variants to walk
//! the tree, and reuse the public
//! helpers here so the output stays consistent with the built-in shapes:
//! [`ErrorCount`] for the `"N errors"` count phrase, [`NO_ERRORS`] for the empty
//! marker, and [`LeafChain`] to render a leaf together with its `": "`-joined
//! source chain (without forcing a `C: Debug` bound). Re-indent any embedded
//! newlines with [`indented`](crate::indent::indented).
//!
//! Group headers are rendered through the group's own label strategy `GF` via
//! `write!(f, "{w}")` (default [`AsDisplay`](crate::AsDisplay): the label's own
//! `Display`). `GF` is a label-only [`Format<GC>`](crate::Format); the structural
//! ` (N errors):` / `: ` and the children are added by the aggregate strategy
//! itself, which owns all nested layout.
//!
//! ```
//! use core::fmt::{self, Formatter};
//! use errortools::{Format, ManyErrors, Node};
//! use errortools::many_errors::strategy::{ErrorCount, LeafChain, NO_ERRORS};
//!
//! // A flat strategy: "<count> errors -> leaf; leaf; …", leaves only.
//! struct Arrows;
//! impl<C, E, GC, F, GF> Format<ManyErrors<C, E, GC, F, GF>> for Arrows
//! where
//!     E: core::error::Error,
//!     F: Format<errortools::WithContext<C, E, F>>,
//! {
//!     fn fmt(errors: &ManyErrors<C, E, GC, F, GF>, f: &mut Formatter<'_>) -> fmt::Result {
//!         if errors.is_empty() {
//!             return f.write_str(NO_ERRORS);
//!         }
//!         write!(f, "{} ->", ErrorCount(errors.len()))?;
//!         for (i, node) in errors.iter().enumerate() {
//!             let sep = if i == 0 { " " } else { "; " };
//!             if let Node::Leaf(w) = node {
//!                 write!(f, "{sep}{}", LeafChain(w))?;
//!             }
//!         }
//!         Ok(())
//!     }
//! }
//!
//! let mut errs = ManyErrors::<&str, std::io::Error>::new();
//! errs.push("a.txt", std::io::Error::other("missing"));
//! errs.push("b.txt", std::io::Error::other("denied"));
//! assert_eq!(
//!     errs.formatted::<Arrows>().to_string(),
//!     "2 errors -> a.txt: missing; b.txt: denied",
//! );
//! ```

use core::{
    error::Error,
    fmt::{self, Display},
};

use crate::{Format, sources, with_context::WithContext};

mod bullets;
mod list;
mod marked;
mod one_line;
mod tree;

pub use bullets::Bullets;
pub use list::List;
pub use one_line::Joined;
pub(crate) use one_line::Summary;
pub use tree::Tree;

/// Emits the `Format<ManyErrors<…>>` impl for an aggregate strategy with no
/// extra generic parameters.
///
/// The closure-like argument names the entry-point `draw_*` call.
///
/// Note no `C: Display`/`C: Debug` bound: leaves render through `F`, group
/// labels through `GF` — the strategies decide what each context must
/// implement (so e.g. a `PathBuf` context works with
/// [`PathColon`](crate::with_context::PathColon)).
macro_rules! impl_aggregate_format {
    ($strategy:ident, |$errors:ident, $f:ident| $call:expr) => {
        impl<C, E, GC, F, GF> $crate::Format<$crate::ManyErrors<C, E, GC, F, GF>> for $strategy
        where
            E: ::core::error::Error,
            F: $crate::Format<$crate::with_context::WithContext<C, E, F>>,
            GF: $crate::Format<GC>,
        {
            fn fmt(
                $errors: &$crate::ManyErrors<C, E, GC, F, GF>,
                $f: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                $call
            }
        }
    };
}

pub(crate) use impl_aggregate_format;

/// Rendered when an aggregate (or a group) has no children.
pub const NO_ERRORS: &str = "no errors";

/// `"N errors"` — the count phrase every aggregate header builds on
/// (`"N errors:"`, `" (N errors):"`, `"N errors: "`). One definition keeps the
/// wording identical across [`Tree`], [`List`], [`Bullets`], [`Joined`], the
/// default `Display`, and any custom strategy that reuses it.
pub struct ErrorCount(pub usize);

impl Display for ErrorCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} errors", self.0)
    }
}

/// Displays a leaf pair (`{w}` via its strategy `F`) followed by its
/// `": "`-joined source chain.
///
/// Output-identical to routing the leaf through [`OneLine`](crate::OneLine):
/// [`WithContext`]'s `Error::source` skips the inner error (already printed by
/// `F`), so both walks start at the same place. Unlike `OneLine`, this does not
/// go through `WithContext: Error`, so it imposes no `C: Debug` bound.
///
/// Reuse this in a custom aggregate strategy to render a leaf node's
/// [`WithContext`] pair identically to the built-in shapes.
pub struct LeafChain<'a, C, E, F>(pub &'a WithContext<C, E, F>);

impl<C, E, F> Display for LeafChain<'_, C, E, F>
where
    E: Error,
    F: Format<WithContext<C, E, F>>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        F::fmt(self.0, f)?;
        // `sources` yields the error itself first; skipping it leaves exactly
        // the sources (`WithContext::source` starts past the inner error too).
        for src in sources(&self.0.error).skip(1) {
            write!(f, ": {src}")?;
        }
        Ok(())
    }
}

/// Renders a group label through its label strategy `GF`, then `sep` only if
/// the label wrote anything, so an empty label (e.g. [`Empty`](crate::Empty))
/// leaves no stray separator. Wrapped as one [`Display`] value so it can be
/// handed to [`indented`](crate::indent::indented).
pub(crate) struct Label<'a, GC: ?Sized, GF> {
    pub context: &'a GC,
    pub sep: &'static str,
    pub strategy: core::marker::PhantomData<fn() -> GF>,
}

impl<'a, GC: ?Sized, GF> Label<'a, GC, GF> {
    pub const fn new(context: &'a GC, sep: &'static str) -> Self {
        Self {
            context,
            sep,
            strategy: core::marker::PhantomData,
        }
    }
}

impl<GC: ?Sized, GF: Format<GC>> Display for Label<'_, GC, GF> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut writer = TrackWritten {
            inner: f,
            written: false,
        };
        fmt::Write::write_fmt(
            &mut writer,
            format_args!("{}", crate::FormattedRef::<GC, GF>::new(self.context)),
        )?;
        if writer.written {
            f.write_str(self.sep)?;
        }
        Ok(())
    }
}

/// [`fmt::Write`] pass-through that records whether any non-empty chunk went by.
struct TrackWritten<'a, 'b> {
    inner: &'a mut fmt::Formatter<'b>,
    written: bool,
}

impl fmt::Write for TrackWritten<'_, '_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.written |= !s.is_empty();
        self.inner.write_str(s)
    }
}

#[cfg(test)]
pub(super) mod test_helpers {
    use crate::ManyErrors;
    use crate::many_errors::{Node, Subgroup};
    use crate::tests::{Inner, Mid};

    /// An aggregate holding one group `"g"` with no errors. Builders skip
    /// empty groups, so this one is assembled from the enum variants directly,
    /// the way a group emptied after the fact looks.
    pub fn empty_group() -> ManyErrors<&'static str, Inner> {
        ManyErrors::One(Node::Group(Subgroup::new("g", ManyErrors::new())))
    }

    pub fn two_leaves() -> ManyErrors<&'static str, Inner> {
        let mut e = ManyErrors::new();
        e.push("a", Inner::A);
        e.push("b", Inner::B);
        e
    }

    pub fn with_chain() -> ManyErrors<&'static str, Mid> {
        let mut e = ManyErrors::new();
        e.push("a", Mid::Inner(Inner::A));
        e.push("b", Mid::Inner(Inner::B));
        e
    }
}

#[cfg(test)]
mod tests {
    use core::fmt::{self, Display, Formatter};

    use super::LeafChain;
    use crate::tests::{Inner, Mid};
    use crate::{Format, FormatError, ManyErrors, WithContext};

    use super::test_helpers::two_leaves;

    /// `LeafChain` is output-identical to `OneLine` on the same `WithContext`.
    #[test]
    fn test_leaf_chain_equals_one_line() {
        let w = WithContext::<_, _, crate::with_context::Colon>::new("ctx", Mid::Inner(Inner::A));
        assert_eq!(LeafChain(&w).to_string(), w.one_line().to_string());

        let no_source = WithContext::<_, _, crate::with_context::Colon>::new("ctx", Inner::A);
        assert_eq!(
            LeafChain(&no_source).to_string(),
            no_source.one_line().to_string()
        );
    }

    /// A `Display`-only (non-`Debug`) context renders through every shape.
    #[test]
    fn test_non_debug_context_renders() {
        struct NoDebug(&'static str);
        impl Display for NoDebug {
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str(self.0)
            }
        }

        let mut e = ManyErrors::<NoDebug, Inner>::new();
        e.push(NoDebug("a"), Inner::A);
        e.push(NoDebug("b"), Inner::B);

        assert_eq!(e.to_string(), "2 errors: a: InnerA; b: InnerB");
        assert_eq!(
            e.tree().to_string(),
            "2 errors:\n├─ a: InnerA\n└─ b: InnerB"
        );
        assert_eq!(
            e.list().to_string(),
            "2 errors:\n1. a: InnerA\n2. b: InnerB"
        );
        assert_eq!(
            e.bullets().to_string(),
            "2 errors:\n  • a: InnerA\n  • b: InnerB"
        );
        assert_eq!(e.one_line().to_string(), "2 errors: a: InnerA; b: InnerB");
    }

    /// A non-`Display` context (`PathBuf`) renders when `F` knows how to print
    /// it ([`PathColon`](crate::with_context::PathColon)) — no `C: Display`
    /// bound anywhere in the aggregate path.
    #[cfg(feature = "std")]
    #[test]
    fn test_non_display_context_via_path_colon() {
        use crate::with_context::PathColon;
        use std::{io, path::PathBuf};

        let mut e = ManyErrors::<PathBuf, io::Error, &str, PathColon>::new();
        e.push(PathBuf::from("a.txt"), io::Error::other("missing"));
        e.push(PathBuf::from("b.txt"), io::Error::other("denied"));

        assert_eq!(e.to_string(), "2 errors: a.txt: missing; b.txt: denied");
        assert_eq!(
            e.tree().to_string(),
            "2 errors:\n├─ a.txt: missing\n└─ b.txt: denied"
        );
        assert_eq!(
            e.list().to_string(),
            "2 errors:\n1. a.txt: missing\n2. b.txt: denied"
        );
        assert_eq!(
            e.one_line().to_string(),
            "2 errors: a.txt: missing; b.txt: denied"
        );
    }

    /// A user marker built per the documented recipe formats through the
    /// unbounded inherent [`ManyErrors::formatted`].
    #[test]
    fn test_user_marker_via_recipe() {
        struct Count;
        impl<C, E, GC, F, GF> Format<ManyErrors<C, E, GC, F, GF>> for Count {
            fn fmt(errors: &ManyErrors<C, E, GC, F, GF>, f: &mut Formatter<'_>) -> fmt::Result {
                write!(f, "{} direct children", errors.len())
            }
        }

        let e = two_leaves();
        assert_eq!(e.formatted::<Count>().to_string(), "2 direct children");
    }
}
