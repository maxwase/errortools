//! Per-error source-chain ladder renderer ([`Chain`]).
//!
//! This is distinct from `Tree` (requires the `alloc` feature), which renders
//! a branching *aggregate* of many errors. `Chain` renders a *single* error's
//! linear source chain as an indented ladder:
//!
//! ```text
//! top error
//! └─ source 1
//!    └─ source 2
//! ```

use core::{error::Error, fmt, marker::PhantomData};

use derive_where::derive_where;

use crate::{
    Format,
    connectors::{Connectors, Unicode},
    indent::{Repeat, indented},
    sources,
};

/// Per-error source-chain ladder format, drawn with a [`Connectors`] glyph set.
///
/// ```text
/// top error
/// └─ source 1
///    └─ source 2
/// ```
///
/// # `Chain` vs `Tree`
///
/// `Chain` formats a **single** error's linear source chain — one error, one
/// straight line of causes. `Tree` (requires `alloc`) formats a **`ManyErrors`
/// aggregate** — many independent errors, each with their own source chain,
/// arranged as a branching tree. They share the same [`Connectors`] glyph
/// vocabulary so `Chain<Ascii>` and `Tree<Ascii>` look consistent.
///
/// A linear chain is a degenerate tree — every node is an only-child — so it
/// uses only the "last child" branch glyph ([`Connectors::LAST`]) and the blank
/// continuation ([`Connectors::GAP`]). The marker is printed before each source
/// and the continuation is repeated `depth - 1` times.
///
/// Use [`FormatError::chain`](crate::FormatError::chain) for the most common case.
/// For aggregate many-error rendering see `Tree` (requires the `alloc` feature).
///
/// An aggregate (`ManyErrors`, requires the `alloc` feature) buried in the source chain
/// renders as one shallow summary line and stops the walk (its `source()` is
/// `None`, and branching can't be recovered through `dyn Error`) — lift it
/// into a `push_group` of an outer aggregate for deep rendering.
#[derive_where(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Chain<C = Unicode>(PhantomData<fn() -> C>);

/// Walks the source chain. Prints the top error on its own line, then each
/// source on a new line preceded by `(depth - 1)` repetitions of
/// [`Connectors::GAP`] followed by [`Connectors::LAST`].
///
/// A source whose message embeds `\n` is re-indented: continuation lines carry
/// `depth` repetitions of [`Connectors::GAP`], keeping them under the ladder
/// instead of spilling flush-left.
impl<E: Error + ?Sized, C: Connectors> Format<E> for Chain<C> {
    fn fmt(error: &E, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `E` may be unsized, so `&E` cannot coerce to `&dyn Error`; `&&E` can.
        for (depth, e) in sources(&error).enumerate() {
            match depth {
                0 => write!(f, "{e}")?,
                n => {
                    write!(f, "\n{}{}", Repeat(C::GAP, n - 1), C::LAST)?;
                    indented(f, Repeat(C::GAP, n), e)?;
                }
            }
        }
        Ok(())
    }
}

/// Prints the connector type (instantiated via [`Default`]) instead of
/// `Chain(PhantomData)`.
impl<C: fmt::Debug + Default> fmt::Debug for Chain<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Chain").field(&C::default()).finish()
    }
}
