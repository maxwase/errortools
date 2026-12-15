//! Aggregated, context-tagged errors from iterator/fold-style operations.

use core::{
    error::Error,
    fmt::{self, Debug, Display, Formatter},
};

use derive_where::derive_where;

use alloc::{vec, vec::Vec};

use crate::{
    AsDisplay, Empty, ErrorField, Format,
    with_context::{Colon, WithContext},
};

mod add;
mod iter;
mod node;
pub mod strategy;

pub use iter::{IntoIter, Iter, IterMut};
pub use node::{Node, Subgroup};
pub use strategy::{Bullets, Joined, List, Tree};

/// Zero or more context-tagged errors, arranged as a rose tree.
///
/// Each child is a [`Node`]: either a leaf [`WithContext`] pair or a labeled
/// sub-group (another `ManyErrors`). The three-variant split avoids heap
/// allocation until a second error arrives.
///
/// [`Display`] renders a shallow single-line summary (each error's own text, no
/// source chains). Source-walking shapes — [`Tree`], [`List`], [`Bullets`],
/// [`Joined`] — are available via the inherent helpers
/// [`tree`](ManyErrors::tree), [`list`](ManyErrors::list),
/// [`bullets`](ManyErrors::bullets), [`one_line`](ManyErrors::one_line), or
/// via [`formatted`](ManyErrors::formatted) for full generic control (e.g.
/// `Tree<Ascii, false>`).
///
/// # ⚠ Warning: the `FormatError` trait methods do NOT walk the aggregate
///
/// **[`FormatError::one_line`](crate::FormatError::one_line) and
/// [`FormatError::chain`](crate::FormatError::chain) walk [`Error::source`],
/// which is always `None` on a `ManyErrors`.** Through the trait (a generic
/// `E: Error` or a `dyn Error`) they render only the shallow `Display`
/// summary — the individual errors and their own source chains are invisible
/// to them.
///
/// On a concrete `ManyErrors` the inherent methods of the same names win at
/// the call site and render the aggregate deeply:
///
/// ```
/// # use errortools::ManyErrors;
/// # let errs: ManyErrors<&str, std::io::Error> = ManyErrors::default();
/// // One line: "2 errors: ctx: err1; ctx: err2"
/// println!("{}", errs.one_line());
///
/// // Hierarchical tree (walks each leaf's Error::source chain too);
/// // `chain()` is the same rendering as `tree()`:
/// println!("{}", errs.chain());
/// ```
///
/// To pick another shape or non-default generics (e.g.\ `Tree<Ascii, false>`)
/// use [`formatted`](ManyErrors::formatted).
///
/// # Embedding in an error enum
///
/// When an operation can fail on multiple items, the typical pattern is a
/// dedicated `Many` variant that holds the aggregate. Because
/// `Error::source` is always `None` on a `ManyErrors`, **do not add
/// `#[source]` or `#[from]`** — they are useless here. Instead, render the
/// full tree inline inside the variant message so that callers who call
/// `one_line()` / `chain()` on the *outer* error still see the whole picture:
///
/// ```rust
/// use errortools::ManyErrors;
/// use thiserror::Error;
///
/// #[derive(Debug, Error)]
/// enum ProcessError {
///     #[error("Invalid input: {0}")]
///     InvalidInput(String),
/// }
///
/// #[derive(Debug, Error)]
/// enum Error {
///     #[error("Single failure: {0}")]
///     One(#[source] ProcessError),
///
///     // No #[source] / #[from]: source() is always None on ManyErrors.
///     // The tree is rendered eagerly inside the message so chain() / one_line()
///     // on the *outer* Error still surface every failure.
///     #[error("Multiple failures:\n{}", .0.tree())]
///     Many(ManyErrors<String, Box<ProcessError>>),
/// }
/// ```
///
/// Calling `chain()` on an `Error::Many` value will print the `#[error]`
/// text — which already contains the rendered tree — and stop there (no
/// further `source()` walk). That is intentional: the tree is the trace.
///
/// # Customizing group rendering
/// Two independent levers:
/// - **Label decoration** — the group-label strategy `GF` is a label-only
///   [`Format<GC>`](crate::Format) (default [`AsDisplay`]).
///   Set it to wrap or restyle just the label; it composes with every built-in
///   shape, including [`tree`](ManyErrors::tree) (the label is re-indented under
///   the tree prefix). `GF` never sees the nested errors — laying those out is
///   the aggregate strategy's job, so a `GF` that rendered them would
///   double-render and break the layout.
/// - **Whole layout** — for full control over label, separators, and nesting,
///   implement [`Format<ManyErrors<…>>`](crate::Format) for your own marker
///   (exactly like [`Tree`]/[`List`]) and render
///   via [`formatted`](ManyErrors::formatted):
///
/// ```
/// use core::fmt::{self, Display, Formatter};
/// use errortools::{Format, ManyErrors, Node};
///
/// /// Renders each direct child on its own `"- "` line (shallow).
/// struct Dashed;
///
/// impl<C: Display, E: Display, GC: Display, F, GF> Format<ManyErrors<C, E, GC, F, GF>> for Dashed {
///     fn fmt(errors: &ManyErrors<C, E, GC, F, GF>, f: &mut Formatter<'_>) -> fmt::Result {
///         for node in errors {
///             match node {
///                 Node::Leaf(w) => writeln!(f, "- {}: {}", w.context, w.error)?,
///                 Node::Group(g) => writeln!(f, "- {} ({} nested)", g.context, g.errors.len())?,
///             }
///         }
///         Ok(())
///     }
/// }
///
/// let mut errs = ManyErrors::<&str, std::io::Error>::new();
/// errs.push("config", std::io::Error::other("missing"));
/// errs.push("network", std::io::Error::other("refused"));
/// assert_eq!(
///     errs.formatted::<Dashed>().to_string(),
///     "- config: missing\n- network: refused\n"
/// );
/// ```
///
/// All standard-trait impls are written manually so they do **not** add
/// `F: Trait` bounds (mirroring [`WithContext`]'s `PhantomData<fn() -> F>`).
///
/// # Context bounds
/// Rendering itself bounds neither `C` nor `GC`: leaves go through `F`, group
/// labels through `GF`, and those strategies decide what each context must
/// implement (the default [`Colon`]/[`AsDisplay`] need
/// [`Display`]; a path context works with
/// `PathColon` (requires `std`) and no `Display` at all).
/// Only putting a `ManyErrors` in an [`Error`] *position* (e.g. as a
/// `#[source]`) additionally requires `C: Debug` and `GC: Debug`, because
/// [`Error`] has `Debug` as a supertrait and the bound propagates through the
/// manual `Debug` impl.
///
/// # Example
/// ```
/// use errortools::ManyErrors;
/// use std::io;
///
/// let mut errs = ManyErrors::<&str, io::Error>::new();
/// assert!(errs.is_empty());
/// errs.push("step 1", io::Error::other("fail"));
/// assert_eq!(errs.len(), 1);
/// ```
#[derive_where(Clone, PartialEq, Eq, Hash; C, E, GC)]
#[derive_where(Default)]
pub enum ManyErrors<C, E, GC = C, F = Colon, GF = AsDisplay> {
    /// No errors recorded.
    #[derive_where(default)]
    None,
    /// Exactly one child.
    One(Node<C, E, GC, F, GF>),
    /// Two or more children.
    Many(Vec<Node<C, E, GC, F, GF>>),
}

/// [`ManyErrors`] with no per-error context: leaves render as the bare error and groups carry no label.
///
/// Build with [`push_error`](ManyErrors::push_error), or collect an iterator of `E`.
///
/// # Example
/// ```
/// use errortools::ErrorSet;
/// use std::io;
///
/// let mut errs = ErrorSet::<io::Error>::new();
/// errs.push_error(io::Error::other("missing"));
/// errs.push_error(io::Error::other("denied"));
/// assert_eq!(errs.to_string(), "2 errors: missing; denied");
///
/// let errs: ErrorSet<io::Error> = ["a", "b"].map(io::Error::other).into_iter().collect();
/// assert_eq!(errs.len(), 2);
/// ```
pub type ErrorSet<E, F = ErrorField, GF = Empty> = ManyErrors<(), E, (), F, GF>;

impl<E, GC, F, GF> ManyErrors<(), E, GC, F, GF> {
    /// Appends a leaf error with no context, promoting `None → One → Many`.
    ///
    /// Same as [`push((), error)`](Self::push).
    pub fn push_error(&mut self, error: E) {
        self.push((), error);
    }
}

// `Debug` stays manual: `Many` renders as a bare list (not a `Many(..)` tuple)
// and `None` prints as the bare string — custom output, not a std-shaped derive.
impl<C: Debug, E: Debug, GC: Debug, F, GF> Debug for ManyErrors<C, E, GC, F, GF> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => write!(f, "None"),
            Self::One(n) => f.debug_tuple("One").field(n).finish(),
            Self::Many(v) => f.debug_list().entries(v.iter()).finish(),
        }
    }
}

// --- Core API ---

impl<C, E, GC, F, GF> ManyErrors<C, E, GC, F, GF> {
    /// Creates an empty `ManyErrors`.
    pub const fn new() -> Self {
        Self::None
    }

    /// Returns `true` if no errors have been recorded.
    pub const fn is_empty(&self) -> bool {
        matches!(self, Self::None)
    }

    /// Returns the number of direct children (leaves + sub-groups).
    pub const fn len(&self) -> usize {
        match self {
            Self::None => 0,
            Self::One(_) => 1,
            Self::Many(v) => v.len(),
        }
    }

    /// Appends a leaf error with context, promoting `None → One → Many`.
    ///
    /// # Example
    /// ```
    /// use errortools::ManyErrors;
    ///
    /// let mut errs = ManyErrors::<&str, std::io::Error>::new();
    /// errs.push("step 1", std::io::Error::other("fail"));
    /// assert_eq!(errs.len(), 1);
    /// ```
    pub fn push(&mut self, context: C, error: E) {
        self.push_node(Node::Leaf(WithContext::new(context, error)));
    }

    /// Appends a leaf error with context if `option` is `Some`; no-op on `None`.
    ///
    /// # Example
    /// ```
    /// use errortools::ManyErrors;
    ///
    /// let mut errs = ManyErrors::<&str, std::io::Error>::new();
    /// errs.push_some("step 1", None);
    /// assert!(errs.is_empty());
    /// errs.push_some("step 2", Some(std::io::Error::other("fail")));
    /// assert_eq!(errs.len(), 1);
    /// ```
    pub fn push_some(&mut self, context: C, option: Option<E>) {
        if let Some(error) = option {
            self.push(context, error);
        }
    }

    /// Appends a leaf error if `result` is `Err`; no-op on `Ok`.
    ///
    /// Named version of `*self += (context, result)` for discoverability.
    ///
    /// # Example
    /// ```
    /// use errortools::ManyErrors;
    ///
    /// let mut errs = ManyErrors::<&str, std::io::Error>::new();
    /// errs.push_result("step 1", Ok::<(), _>(()));
    /// assert!(errs.is_empty());
    /// errs.push_result::<()>("step 2", Err(std::io::Error::other("fail")));
    /// assert_eq!(errs.len(), 1);
    /// ```
    pub fn push_result<T>(&mut self, context: C, result: Result<T, E>) {
        if let Err(error) = result {
            self.push(context, error);
        }
    }

    /// Appends a named sub-group of errors.
    ///
    /// # Example
    /// ```
    /// use errortools::ManyErrors;
    /// use std::io;
    ///
    /// let mut inner = ManyErrors::<&str, io::Error>::new();
    /// inner.push("a", io::Error::other("x"));
    ///
    /// let mut outer = ManyErrors::new();
    /// outer.push_group("region", inner);
    /// assert_eq!(outer.len(), 1);
    ///
    /// // An empty aggregate adds nothing.
    /// outer.push_group("quiet", ManyErrors::new());
    /// assert_eq!(outer.len(), 1);
    /// ```
    pub fn push_group(&mut self, context: GC, errors: Self) {
        self.push_node(Node::Group(Subgroup::new(context, errors)));
    }

    /// Wraps `self` as a named sub-group inside a fresh `ManyErrors`.
    ///
    /// Builder-style complement to [`push_group`](Self::push_group): instead of
    /// attaching a child to an existing parent, this creates the parent and
    /// returns it. Empty `self` stays empty: no group is created.
    ///
    /// # Example
    /// ```
    /// use errortools::ManyErrors;
    ///
    /// let mut inner = ManyErrors::<&str, std::io::Error>::new();
    /// inner.push("a", std::io::Error::other("x"));
    ///
    /// let outer = inner.into_group("region");
    /// assert_eq!(outer.len(), 1); // one group node
    /// ```
    pub fn into_group(self, context: GC) -> Self {
        let mut outer = Self::None;
        outer.push_group(context, self);
        outer
    }

    /// Appends a child [`Node`] directly, promoting `None → One → Many`.
    ///
    /// Accepts anything convertible into a [`Node`]: a `(C, E)` pair, a
    /// [`WithContext`], a [`Subgroup`], or a `Node` itself — the general form
    /// behind [`push`](Self::push) / [`push_group`](Self::push_group).
    ///
    /// A group with no errors is skipped, so it never counts as a failure.
    pub fn push_node(&mut self, node: impl Into<Node<C, E, GC, F, GF>>) {
        let node = node.into();
        if matches!(&node, Node::Group(g) if g.errors.is_empty()) {
            return;
        }
        let prev = core::mem::take(self);
        *self = match prev {
            Self::None => Self::One(node),
            Self::One(first) => Self::Many(vec![first, node]),
            Self::Many(mut v) => {
                v.push(node);
                Self::Many(v)
            }
        };
    }

    /// Returns `Ok(ok)` if no errors were recorded, otherwise `Err(self)`.
    ///
    /// # Example
    /// ```
    /// use errortools::ManyErrors;
    ///
    /// let errs = ManyErrors::<&str, std::io::Error>::new();
    /// assert!(errs.into_result(42).is_ok());
    /// ```
    pub fn into_result<T>(self, ok: T) -> Result<T, Self> {
        match self {
            Self::None => Ok(ok),
            _ => Err(self),
        }
    }

    /// Returns `Some(self)` if errors were recorded, `None` if empty.
    ///
    /// Mirrors [`Result::err`]: preserves the errors and discards the success
    /// signal. Useful when you want to handle errors only when present, without
    /// needing a success value (compare [`into_result`](Self::into_result));
    /// to only test for success use [`is_empty`](Self::is_empty).
    ///
    /// # Example
    /// ```
    /// use errortools::ManyErrors;
    ///
    /// let ok = ManyErrors::<&str, std::io::Error>::new();
    /// assert!(ok.err().is_none());
    ///
    /// let mut errs = ManyErrors::<&str, std::io::Error>::new();
    /// errs.push("step", std::io::Error::other("fail"));
    /// assert!(errs.err().is_some());
    /// ```
    pub fn err(self) -> Option<Self> {
        match self {
            Self::None => None,
            other => Some(other),
        }
    }

    /// Transforms every leaf error by applying `f`, returning a new
    /// `ManyErrors` with the same context and group structure.
    ///
    /// Mirrors [`Result::map_err`]. The leaf and group-label strategies (`F`,
    /// `GF`) and the group contexts (`GC`) are kept; to change the strategies
    /// use [`with_formats`](Self::with_formats).
    ///
    /// # Example
    /// ```
    /// use errortools::ManyErrors;
    ///
    /// let mut errs = ManyErrors::<&str, i32>::new();
    /// errs.push("a", 1);
    /// errs.push("b", 2);
    /// let mapped = errs.map_err(|n| n.to_string());
    /// assert_eq!(mapped.len(), 2);
    /// ```
    pub fn map_err<E2>(self, mut f: impl FnMut(E) -> E2) -> ManyErrors<C, E2, GC, F, GF> {
        map_err_many(self, &mut f)
    }

    /// Transforms every leaf context by applying `f`, returning a new
    /// `ManyErrors` with the same error and group-context structure.
    ///
    /// Mirrors [`Result::map`] (the "non-error" half of the pair). Only leaf
    /// contexts (`C`) are mapped; group labels (`GC`) and the strategies (`F`,
    /// `GF`) are kept.
    ///
    /// # Example
    /// ```
    /// use errortools::ManyErrors;
    ///
    /// let mut errs = ManyErrors::<&str, std::io::Error>::new();
    /// errs.push("config", std::io::Error::other("missing"));
    /// let mapped = errs.map_context(|ctx| format!("step:{ctx}"));
    /// assert_eq!(mapped.len(), 1);
    /// ```
    pub fn map_context<C2>(self, mut f: impl FnMut(C) -> C2) -> ManyErrors<C2, E, GC, F, GF> {
        map_context_many(self, &mut f)
    }

    /// Splits `(context, result)` pairs into all the `Ok` values, in order,
    /// or the aggregate of every failure.
    ///
    /// Returns `Ok` only when nothing failed (an empty input gives an empty
    /// `Vec`). The whole input is consumed either way, so no failure is
    /// dropped. Fits the output of `futures::future::join_all` or a drained
    /// `tokio::task::JoinSet`, tagged with whatever identifies each task.
    ///
    /// # Example
    /// ```
    /// use errortools::ManyErrors;
    ///
    /// let parse = |s: &'static str| (s, s.parse::<u8>());
    ///
    /// let values = ManyErrors::<_, _>::collect_results(["1", "2"].map(parse));
    /// assert_eq!(values.unwrap(), [1, 2]);
    ///
    /// let errs = ManyErrors::<_, _>::collect_results(["1", "x", "999"].map(parse)).unwrap_err();
    /// assert_eq!(errs.len(), 2);
    /// ```
    pub fn collect_results<T>(
        results: impl IntoIterator<Item = (C, Result<T, E>)>,
    ) -> Result<Vec<T>, Self> {
        let mut values = Vec::new();
        let mut errors = Self::None;
        for (context, result) in results {
            match result {
                Ok(value) => values.push(value),
                Err(error) => errors.push(context, error),
            }
        }
        errors.into_result(values)
    }

    /// Switches the leaf strategy `F` and group-label strategy `GF` without
    /// touching the stored values, rebuilding the tree recursively (O(n), one
    /// new box per group). The aggregate counterpart of
    /// [`WithContext::with_format`].
    pub fn with_formats<NewF, NewGF>(self) -> ManyErrors<C, E, GC, NewF, NewGF>
    where
        NewF: Format<WithContext<C, E, NewF>>,
        NewGF: Format<GC>,
    {
        match self {
            Self::None => ManyErrors::None,
            Self::One(node) => ManyErrors::One(node.with_formats()),
            Self::Many(nodes) => {
                ManyErrors::Many(nodes.into_iter().map(Node::with_formats).collect())
            }
        }
    }
}

// --- Inherent formatting helpers (no turbofish needed for common shapes) ---

impl<C, E, GC, F, GF> ManyErrors<C, E, GC, F, GF> {
    /// Renders as a branching Unicode tree with a count header, walking each leaf's source chain.
    pub fn tree(&self) -> crate::FormattedRef<'_, Self, Tree> {
        crate::FormattedRef::new(self)
    }

    /// Renders as a numbered list. Nested groups are indented and restart at `1.`.
    pub fn list(&self) -> crate::FormattedRef<'_, Self, List> {
        crate::FormattedRef::new(self)
    }

    /// Renders as a bulleted list with `•` markers.
    pub fn bullets(&self) -> crate::FormattedRef<'_, Self, Bullets> {
        crate::FormattedRef::new(self)
    }

    /// Renders on a single line: `;`-separated siblings, parens around groups,
    /// walking each leaf's source chain.
    ///
    /// # Shadowing [`FormatError::one_line`](crate::FormatError::one_line)
    ///
    /// The trait method uses [`OneLine`](crate::OneLine), which walks
    /// [`Error::source`] — but `ManyErrors::source` is always `None`, so it
    /// would only emit the shallow [`Display`] summary. This inherent method
    /// wins at the call site and produces a meaningful aggregate rendering
    /// instead. The trait method remains reachable as
    /// `FormatError::one_line(&errs)` if the `OneLine` behavior is needed.
    pub fn one_line(&self) -> crate::FormattedRef<'_, Self, Joined> {
        crate::FormattedRef::new(self)
    }

    /// Renders as a branching Unicode tree, exactly like [`tree`](Self::tree).
    ///
    /// # Shadowing [`FormatError::chain`](crate::FormatError::chain)
    ///
    /// The trait method uses [`Chain`](crate::Chain), which walks
    /// [`Error::source`] and so would only emit the shallow [`Display`]
    /// summary. This inherent method wins at the call site and renders the
    /// aggregate deeply; the trait method remains reachable as
    /// `FormatError::chain(&errs)`.
    pub fn chain(&self) -> crate::FormattedRef<'_, Self, Tree> {
        self.tree()
    }

    /// Snapshots the whole aggregate into one owned [`Detached`](crate::Detached)
    /// whose message is the deep [`one_line`](Self::one_line) rendering.
    ///
    /// A `Detached` is a linear chain, so the tree structure is flattened into
    /// that one line. To keep the structure and still get owned, cloneable
    /// leaves, detach each leaf instead: `errs.map_err(|e| e.detach())`.
    ///
    /// # Shadowing [`FormatError::detach`](crate::FormatError::detach)
    ///
    /// The trait method walks [`Error::source`], which is always `None` here,
    /// so it would keep only the shallow [`Display`] summary and drop every
    /// leaf's source chain. This inherent method wins at the call site.
    pub fn detach(&self) -> crate::Detached
    where
        Joined: Format<Self>,
    {
        crate::Detached::new(alloc::string::ToString::to_string(&self.one_line()))
    }

    /// Wraps `self` for rendering with an arbitrary aggregate [`Format`]
    /// strategy `F2` — the escape hatch behind [`tree`](Self::tree)/
    /// [`list`](Self::list)/… for custom markers or non-default generics
    /// (e.g. `Tree<Ascii, false>`).
    ///
    /// # This is not [`FormatError::formatted`](crate::FormatError::formatted)
    ///
    /// The trait method comes from the blanket `impl FormatError for E: Error`,
    /// so calling it requires `ManyErrors: Error` — which drags in `C: Debug`
    /// and `GC: Debug` (the [`Error`] supertrait), even though no strategy
    /// needs them to render. This inherent method is completely unbounded
    /// (and `const`): wrapping always works; whether the combination can
    /// actually print is decided by `F2`'s own [`Format`] bounds at the
    /// `Display` call site.
    ///
    /// At a call site the inherent method always wins over the trait method,
    /// and when both apply they produce the identical
    /// [`FormattedRef`](crate::FormattedRef) value — so there is nothing to choose:
    /// `errs.formatted::<F2>()` just also compiles for aggregates that aren't
    /// errors themselves (a non-`Debug` context type, for example). The trait
    /// method remains reachable as `FormatError::formatted(&errs)` if you need
    /// to prove the `Error` bound.
    pub const fn formatted<F2>(&self) -> crate::FormattedRef<'_, Self, F2> {
        crate::FormattedRef::new(self)
    }
}

/// Renders a shallow, single-line summary: `"N errors: child1; child2; …"`,
/// each child's own text only (no source chains). This is the Rust-convention
/// error message; for source-walking shapes use [`tree`](ManyErrors::tree),
/// [`one_line`](ManyErrors::one_line), [`list`](ManyErrors::list), or
/// [`bullets`](ManyErrors::bullets).
impl<C, E, GC, F, GF> Display for ManyErrors<C, E, GC, F, GF>
where
    E: Error,
    F: Format<WithContext<C, E, F>>,
    GF: Format<GC>,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        <strategy::Summary as Format<Self>>::fmt(self, f)
    }
}

impl<C, E, GC, F, GF> Error for ManyErrors<C, E, GC, F, GF>
where
    C: Debug,
    GC: Debug,
    E: Error,
    F: Format<WithContext<C, E, F>>,
    GF: Format<GC>,
{
    /// Always `None`: an aggregate of independent sibling errors has no single
    /// linear cause, so it exposes nothing through [`Error::source`]. Inspect
    /// the children directly, or render the full chains via a strategy
    /// ([`tree`](Self::tree), [`one_line`](Self::one_line), …).
    ///
    /// Consequently, a `ManyErrors` buried in another error's source chain
    /// (e.g. as a `#[source]`) renders as one shallow [`Display`] line under
    /// chain-walking strategies like [`OneLine`](crate::OneLine) /
    /// [`Chain`](crate::Chain), and the walk stops there — a generic strategy
    /// cannot see branches through `dyn Error`. To render an aggregate's
    /// children deeply, lift it into a [`push_group`](Self::push_group) of an
    /// outer `ManyErrors` instead of chaining it as a source.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }
}

// --- map_err / map_context helpers ---
// Free functions so Subgroup (in node.rs) does not need access to a private
// method on ManyErrors; WithContext and Subgroup fields are all `pub`.

fn map_err_node<C, E, GC, F, GF, E2>(
    node: Node<C, E, GC, F, GF>,
    f: &mut impl FnMut(E) -> E2,
) -> Node<C, E2, GC, F, GF> {
    match node {
        Node::Leaf(w) => Node::Leaf(WithContext::new(w.context, f(w.error))),
        Node::Group(g) => Node::Group(Subgroup::new(g.context, map_err_many(*g.errors, f))),
    }
}

fn map_err_many<C, E, GC, F, GF, E2>(
    me: ManyErrors<C, E, GC, F, GF>,
    f: &mut impl FnMut(E) -> E2,
) -> ManyErrors<C, E2, GC, F, GF> {
    match me {
        ManyErrors::None => ManyErrors::None,
        ManyErrors::One(n) => ManyErrors::One(map_err_node(n, f)),
        ManyErrors::Many(v) => {
            let mut out = Vec::with_capacity(v.len());
            for n in v {
                out.push(map_err_node(n, f));
            }
            ManyErrors::Many(out)
        }
    }
}

fn map_context_node<C, E, GC, F, GF, C2>(
    node: Node<C, E, GC, F, GF>,
    f: &mut impl FnMut(C) -> C2,
) -> Node<C2, E, GC, F, GF> {
    match node {
        Node::Leaf(w) => Node::Leaf(WithContext::new(f(w.context), w.error)),
        Node::Group(g) => Node::Group(Subgroup::new(g.context, map_context_many(*g.errors, f))),
    }
}

fn map_context_many<C, E, GC, F, GF, C2>(
    me: ManyErrors<C, E, GC, F, GF>,
    f: &mut impl FnMut(C) -> C2,
) -> ManyErrors<C2, E, GC, F, GF> {
    match me {
        ManyErrors::None => ManyErrors::None,
        ManyErrors::One(n) => ManyErrors::One(map_context_node(n, f)),
        ManyErrors::Many(v) => {
            let mut out = Vec::with_capacity(v.len());
            for n in v {
                out.push(map_context_node(n, f));
            }
            ManyErrors::Many(out)
        }
    }
}

/// Converts `(context, Ok(_))` into an empty `ManyErrors` and
/// `(context, Err(e))` into a single-leaf `ManyErrors`.
impl<C, E, GC, F, GF, T> From<(C, Result<T, E>)> for ManyErrors<C, E, GC, F, GF> {
    fn from((context, result): (C, Result<T, E>)) -> Self {
        match result {
            Ok(_) => Self::None,
            Err(error) => {
                let mut me = Self::None;
                me.push(context, error);
                me
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::tests::{Inner, Mid, WcArrow};

    // --- push / push_group / variants ---

    #[test]
    fn test_new_is_none() {
        let e = ManyErrors::<&str, Inner>::new();
        assert!(matches!(e, ManyErrors::None));
        assert!(e.is_empty());
        assert_eq!(e.len(), 0);
    }

    #[test]
    fn test_push_none_to_one() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        assert!(matches!(e, ManyErrors::One(_)));
        assert_eq!(e.len(), 1);
    }

    #[test]
    fn test_push_one_to_many() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        e.push("b", Inner::A);
        assert!(matches!(e, ManyErrors::Many(_)));
        assert_eq!(e.len(), 2);
    }

    #[test]
    fn test_push_many_grows() {
        let mut e = ManyErrors::<u32, Inner, &str>::new();
        for i in 0..5u32 {
            e.push(i, Inner::A);
        }
        assert_eq!(e.len(), 5);
    }

    #[test]
    fn test_push_group() {
        let mut inner = ManyErrors::<&str, Inner>::new();
        inner.push("x", Inner::A);
        inner.push("y", Inner::B);

        let mut outer = ManyErrors::<&str, Inner>::new();
        outer.push_group("region", inner);
        assert_eq!(outer.len(), 1);
        assert!(matches!(outer, ManyErrors::One(Node::Group(_))));
    }

    // --- ErrorSet ---

    /// Pushes two context-less errors into an `ErrorSet` and checks every renderer shows only the error text, with no separator or empty context.
    #[test]
    fn test_error_set_renders_bare_errors() {
        let mut errs = ErrorSet::<Inner>::new();
        errs.push_error(Inner::A);
        errs.push_error(Inner::B);
        assert_eq!(errs.to_string(), "2 errors: InnerA; InnerB");
        assert_eq!(errs.tree().to_string(), "2 errors:\n├─ InnerA\n└─ InnerB");
        assert_eq!(errs.list().to_string(), "2 errors:\n1. InnerA\n2. InnerB");
        assert_eq!(
            errs.bullets().to_string(),
            "2 errors:\n  • InnerA\n  • InnerB"
        );
    }

    /// Pushes one error into an `ErrorSet`; the output is that error alone, with no count header.
    #[test]
    fn test_error_set_single_leaf_no_header() {
        let mut errs = ErrorSet::<Inner>::new();
        errs.push_error(Inner::A);
        assert_eq!(errs.to_string(), "InnerA");
    }

    /// Pushes two `Mid` errors; `Display` shows each leaf's own text and `one_line()` walks each leaf's source chain.
    #[test]
    fn test_error_set_one_line_walks_sources() {
        let mut errs = ErrorSet::<Mid>::new();
        errs.push_error(Mid::Inner(Inner::A));
        errs.push_error(Mid::Inner(Inner::B));
        assert_eq!(errs.to_string(), "2 errors: mid; mid");
        assert_eq!(
            errs.one_line().to_string(),
            "2 errors: mid: InnerA; mid: InnerB"
        );
    }

    /// Nests unlabeled sub-groups (two children, one child, none) in an `ErrorSet` and renders every strategy; no group line starts with a stray space or `": "`.
    #[test]
    fn test_error_set_unlabeled_groups() {
        let mut two = ErrorSet::<Inner>::new();
        two.extend([Inner::A, Inner::B]);
        let mut one = ErrorSet::<Inner>::new();
        one.push_error(Inner::B);
        // The empty group is built from the variants directly: builders skip it.
        let errs: ErrorSet<Inner> = ManyErrors::Many(vec![
            Node::Group(Subgroup::new((), two)),
            Node::Group(Subgroup::new((), one)),
            Node::Group(Subgroup::new((), ErrorSet::new())),
        ]);

        assert_eq!(
            errs.to_string(),
            "3 errors: (2 errors: InnerA; InnerB); (InnerB); (no errors)"
        );
        assert_eq!(
            errs.one_line().to_string(),
            "3 errors: (2 errors: InnerA; InnerB); (InnerB); (no errors)"
        );
        assert_eq!(
            errs.tree().to_string(),
            "3 errors:\n├─ (2 errors):\n│  ├─ InnerA\n│  └─ InnerB\n├─ InnerB\n└─ no errors"
        );
        assert_eq!(
            errs.list().to_string(),
            "3 errors:\n1. (2 errors):\n    1. InnerA\n    2. InnerB\n2. InnerB\n3. no errors"
        );
    }

    /// Collects a plain iterator of errors into an `ErrorSet`; each item becomes a leaf.
    #[test]
    fn test_error_set_from_iter() {
        let errs: ErrorSet<Inner> = [Inner::A, Inner::B].into_iter().collect();
        assert_eq!(errs.to_string(), "2 errors: InnerA; InnerB");
    }

    #[test]
    fn test_push_leaf_and_group() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("leaf", Inner::A);
        let mut sub = ManyErrors::new();
        sub.push("sub-leaf", Inner::B);
        e.push_group("group", sub);
        assert_eq!(e.len(), 2);
    }

    // --- into_result ---

    #[test]
    fn test_into_result_none_ok() {
        let e = ManyErrors::<&str, Inner>::new();
        assert_eq!(e.into_result(42), Ok(42));
    }

    #[test]
    fn test_into_result_one_err() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        assert!(e.into_result(()).is_err());
    }

    #[test]
    fn test_into_result_many_err() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        e.push("b", Inner::A);
        assert!(e.into_result(()).is_err());
    }

    // --- Error::source ---

    #[test]
    fn test_source_none() {
        let e = ManyErrors::<&str, Inner>::new();
        assert!(e.source().is_none());
    }

    #[test]
    fn test_source_one_leaf_is_none() {
        // An aggregate has no single linear cause, even with one leaf.
        let mut e = ManyErrors::<&str, Mid>::new();
        e.push("ctx", Mid::Inner(Inner::A));
        assert!(e.source().is_none());
    }

    #[test]
    fn test_source_one_group_is_none() {
        let mut e = ManyErrors::<&str, Inner>::new();
        let mut sub = ManyErrors::new();
        sub.push("x", Inner::A);
        e.push_group("g", sub);
        assert!(e.source().is_none());
    }

    #[test]
    fn test_source_many_is_none() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        e.push("b", Inner::A);
        assert!(e.source().is_none());
    }

    // --- Debug (custom: `None` bare, `One(..)` tuple, `Many` bare list) ---

    #[test]
    fn test_debug_none() {
        let e = ManyErrors::<&str, Inner>::new();
        assert_eq!(format!("{e:?}"), "None");
    }

    #[test]
    fn test_debug_one_is_tuple() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("ctx", Inner::A);
        assert_eq!(
            format!("{e:?}"),
            r#"One(Leaf(WithContext { context: "ctx", error: A, .. }))"#
        );
    }

    #[test]
    fn test_debug_many_is_bare_list() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        e.push("b", Inner::B);
        // Bare list, not a `Many(..)` tuple wrapper.
        assert_eq!(
            format!("{e:?}"),
            r#"[Leaf(WithContext { context: "a", error: A, .. }), Leaf(WithContext { context: "b", error: B, .. })]"#
        );
    }

    // --- with_formats ---

    #[test]
    fn test_with_formats_none_stays_none() {
        let e = ManyErrors::<&str, Inner>::new();
        let swapped: ManyErrors<&str, Inner, &str, WcArrow> = e.with_formats();
        assert!(matches!(swapped, ManyErrors::None));
    }

    // --- Display (Summary: shallow, single-line, no source chains) ---

    #[test]
    fn test_display_empty() {
        let e = ManyErrors::<&str, Inner>::new();
        assert_eq!(e.to_string(), "no errors");
    }

    #[test]
    fn test_display_single_leaf_no_header() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("ctx", Inner::A);
        // Single item: no count header
        assert_eq!(e.to_string(), "ctx: InnerA");
    }

    #[test]
    fn test_display_two_leaves() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        e.push("b", Inner::B);
        assert_eq!(e.to_string(), "2 errors: a: InnerA; b: InnerB");
    }

    /// The inherent `detach` keeps the leaf source chains; mapping the leaves
    /// keeps the structure as well.
    #[test]
    fn test_detach_keeps_leaf_chains() {
        let mut e = ManyErrors::<&str, Mid>::new();
        e.push("a", Mid::Inner(Inner::A));
        e.push("b", Mid::Inner(Inner::B));
        let deep = "2 errors: a: mid: InnerA; b: mid: InnerB";
        assert_eq!(e.one_line().to_string(), deep);

        let detached = e.detach();
        assert_eq!(detached.message(), deep);
        assert!(detached.cause().is_none());

        let mapped = e.map_err(|error| crate::FormatError::detach(&error));
        assert_eq!(mapped.one_line().to_string(), deep);
    }

    /// Default Display does not walk a leaf's source chain.
    #[test]
    fn test_display_does_not_walk_source() {
        let mut e = ManyErrors::<&str, Mid>::new();
        e.push("a", Mid::Inner(Inner::A));
        e.push("b", Mid::Inner(Inner::B));
        let s = e.to_string();
        assert_eq!(s, "2 errors: a: mid; b: mid");
        assert!(!s.contains("InnerA"), "source must not be walked: {s}");
    }

    #[test]
    fn test_display_nested_group() {
        let mut inner = ManyErrors::<&str, Inner>::new();
        inner.push("x", Inner::A);
        inner.push("y", Inner::B);

        let mut outer = ManyErrors::<&str, Inner>::new();
        outer.push("leaf", Inner::A);
        outer.push_group("region", inner);

        assert_eq!(
            outer.to_string(),
            "2 errors: leaf: InnerA; region (2 errors: x: InnerA; y: InnerB)"
        );
    }

    #[test]
    fn test_one_line_single_leaf_walks_chain() {
        let mut e = ManyErrors::<&str, Mid>::new();
        e.push("ctx", Mid::Inner(Inner::A));
        assert_eq!(e.one_line().to_string(), "ctx: mid: InnerA");
    }

    /// `one_line()` walks leaf chains; `FormatError::one_line` stops at Display.
    #[test]
    fn test_one_line_shadows_format_error_trait() {
        use crate::FormatError;
        let mut e = ManyErrors::<&str, Mid>::new();
        e.push("a", Mid::Inner(Inner::A));
        e.push("b", Mid::Inner(Inner::B));
        // inherent: walks chains
        assert_eq!(
            e.one_line().to_string(),
            "2 errors: a: mid: InnerA; b: mid: InnerB"
        );
        // trait (shallow): stops at ManyErrors::source() = None
        assert_eq!(
            FormatError::one_line(&e).to_string(),
            "2 errors: a: mid; b: mid"
        );
    }

    /// `chain()` is the `Tree` rendering; `FormatError::chain` stops at Display.
    #[test]
    fn test_chain_shadows_format_error_trait() {
        use crate::FormatError;
        let mut inner = ManyErrors::<&str, Mid>::new();
        inner.push("x", Mid::Inner(Inner::A));
        inner.push("y", Mid::Inner(Inner::B));
        let mut e = ManyErrors::<&str, Mid>::new();
        e.push("leaf", Mid::Inner(Inner::A));
        e.push_group("region", inner);

        let deep = e.chain().to_string();
        assert_eq!(deep, e.tree().to_string());
        assert!(
            deep.contains("InnerB"),
            "leaf chains must be walked: {deep}"
        );

        let shallow = FormatError::chain(&e).to_string();
        assert_eq!(
            shallow,
            "2 errors: leaf: mid; region (2 errors: x: mid; y: mid)"
        );
        assert_ne!(deep, shallow);
    }

    // --- err ---

    #[test]
    fn test_err_empty_is_none() {
        let e = ManyErrors::<&str, Inner>::new();
        assert!(e.err().is_none());
    }

    #[test]
    fn test_err_with_errors_is_some() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        let errs = e.err().expect("should be Some");
        assert_eq!(errs.len(), 1);
    }

    // --- map_err ---

    #[test]
    fn test_map_err_none_stays_none() {
        let e = ManyErrors::<&str, Inner>::new();
        let mapped: ManyErrors<&str, String> = e.map_err(|err| err.to_string());
        assert!(mapped.is_empty());
    }

    #[test]
    fn test_map_err_transforms_leaves() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        e.push("b", Inner::B);
        // Map Inner → Mid to stay within Error-implementing types.
        let mapped = e.map_err(Mid::Inner);
        assert_eq!(mapped.len(), 2);
        assert_eq!(mapped.to_string(), "2 errors: a: mid; b: mid");
    }

    #[test]
    fn test_map_err_recurses_into_groups() {
        let mut inner = ManyErrors::<&str, Inner>::new();
        inner.push("x", Inner::A);

        let mut outer = ManyErrors::<&str, Inner>::new();
        outer.push("leaf", Inner::B);
        outer.push_group("region", inner);

        let mapped = outer.map_err(Mid::Inner);
        assert_eq!(mapped.len(), 2);
        // Group structure preserved, errors replaced.
        assert_eq!(mapped.to_string(), "2 errors: leaf: mid; region (x: mid)");
    }

    /// Group-label strategy for the `F`/`GF` preservation tests.
    struct Bracket;
    impl<T: Display + ?Sized> Format<T> for Bracket {
        fn fmt(label: &T, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "[{label}]")
        }
    }

    /// A leaf under `WcArrow` and a group labeled through `Bracket`.
    fn custom_formats() -> ManyErrors<&'static str, Inner, &'static str, WcArrow, Bracket> {
        let mut inner = ManyErrors::new();
        inner.push("x", Inner::A);
        let mut outer = ManyErrors::new();
        outer.push("leaf", Inner::B);
        outer.push_group("region", inner);
        outer
    }

    #[test]
    fn test_custom_formats_fixture_is_not_default() {
        let custom = custom_formats();
        assert_eq!(
            custom.to_string(),
            "2 errors: leaf -> InnerB; [region] (x -> InnerA)"
        );
        let default: ManyErrors<&str, Inner> = custom.with_formats();
        assert_eq!(
            default.to_string(),
            "2 errors: leaf: InnerB; region (x: InnerA)"
        );
    }

    /// Fails to compile (annotation) and fails the assertion (unannotated
    /// call) if `map_err` resets `F`/`GF` to the defaults.
    #[test]
    fn test_map_err_keeps_formats() {
        let mapped: ManyErrors<&str, Mid, &str, WcArrow, Bracket> =
            custom_formats().map_err(Mid::Inner);
        assert_eq!(
            mapped.to_string(),
            "2 errors: leaf -> mid; [region] (x -> mid)"
        );
        assert_eq!(
            custom_formats().map_err(Mid::Inner).to_string(),
            "2 errors: leaf -> mid; [region] (x -> mid)"
        );
    }

    // --- map_context ---

    /// Fails to compile (annotation) and fails the assertion (unannotated
    /// call) if `map_context` resets `F`/`GF` to the defaults.
    #[test]
    fn test_map_context_keeps_formats() {
        let mapped: ManyErrors<String, Inner, &str, WcArrow, Bracket> =
            custom_formats().map_context(|ctx| ctx.to_uppercase());
        assert_eq!(
            mapped.to_string(),
            "2 errors: LEAF -> InnerB; [region] (X -> InnerA)"
        );
        assert_eq!(
            custom_formats().map_context(str::len).to_string(),
            "2 errors: 4 -> InnerB; [region] (1 -> InnerA)"
        );
    }

    #[test]
    fn test_map_context_none_stays_none() {
        let e = ManyErrors::<&str, Inner>::new();
        // GC stays &str (unchanged); only leaf C changes.
        let mapped: ManyErrors<String, Inner, &str> = e.map_context(|ctx| ctx.to_uppercase());
        assert!(mapped.is_empty());
    }

    #[test]
    fn test_map_context_transforms_leaves() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        e.push("b", Inner::B);
        let mapped = e.map_context(|ctx| ctx.to_uppercase());
        assert_eq!(mapped.len(), 2);
        assert_eq!(mapped.to_string(), "2 errors: A: InnerA; B: InnerB");
    }

    #[test]
    fn test_map_context_recurses_into_groups_leaves_only() {
        let mut inner = ManyErrors::<&str, Inner>::new();
        inner.push("x", Inner::A);

        let mut outer = ManyErrors::<&str, Inner>::new();
        outer.push("leaf", Inner::B);
        outer.push_group("region", inner);

        let mapped = outer.map_context(|ctx| ctx.to_uppercase());
        // group label "region" (GC) unchanged; leaf contexts uppercased
        assert_eq!(
            mapped.to_string(),
            "2 errors: LEAF: InnerB; region (X: InnerA)"
        );
    }

    // --- collect_results ---

    #[test]
    fn test_collect_results_all_ok_keeps_order() {
        let results = [("a", Ok::<_, Inner>(1)), ("b", Ok(2)), ("c", Ok(3))];
        assert_eq!(
            ManyErrors::<_, _>::collect_results(results),
            Ok(vec![1, 2, 3])
        );
    }

    #[test]
    fn test_collect_results_some_failing_aggregates_every_failure() {
        let results = [
            ("a", Ok(1)),
            ("b", Err(Inner::A)),
            ("c", Ok(3)),
            ("d", Err(Inner::B)),
        ];
        let errs = ManyErrors::<_, _>::collect_results(results).unwrap_err();
        assert_eq!(errs.to_string(), "2 errors: b: InnerA; d: InnerB");
    }

    #[test]
    fn test_collect_results_empty_input_is_ok_empty() {
        let results: [(&str, Result<u8, Inner>); 0] = [];
        assert_eq!(ManyErrors::<_, _>::collect_results(results), Ok(vec![]));
    }

    // --- From<(C, Result<T, E>)> ---

    #[test]
    fn test_from_result_err_produces_one_leaf() {
        let e: ManyErrors<&str, Inner> = ("ctx", Err::<(), _>(Inner::A)).into();
        assert_eq!(e.len(), 1);
    }

    #[test]
    fn test_from_result_ok_produces_empty() {
        let e: ManyErrors<&str, Inner> = ("ctx", Ok::<(), Inner>(())).into();
        assert!(e.is_empty());
    }
}
