# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.5.0] - Unreleased

0.5 is a rewrite. The strategy now lives only in types you name where you render (`MainResult<T, E, Chain>`, `error.formatted::<Json>()`), never in the values you build. The upgrade table below maps every public 0.4 item.

### Changes that compile but print differently

Read these first: the compiler does not flag them.

- `WithContext`'s `Display` writes only the context. In 0.4 it wrote `context: error`. Code that prints a `WithContext` with `{}` now gets the context alone; use `one_line()` for the whole chain.
- `WithContext::source()` returns the wrapped error. In 0.4 it returned the wrapped error's source and skipped one level. Code that walks `source()` by hand now sees one more level. `OneLine` output is unchanged. `Chain` now puts the context and the wrapped error on separate lines.
- `ManyErrors::len()` counts every error in every group. In 0.4 it counted the direct children, so a group counted as 1.
- `ManyErrors` headers count every error in every group. In 0.4 they counted the direct children.
- A lone leaf now gets a header too: `1 error:`. In 0.4 it printed bare.
- `ManyErrors`'s `Display` is now the deep `Joined` line, with each leaf's whole chain. In 0.4 it was a shallow summary: each child's own message, with no sources.
- In `Tree` and `Joined`, each leaf prints its whole chain joined by `: ` on one row. In 0.4 `Tree` put each leaf source on its own `└─` row.
- `List` nests children by three spaces, not four. `Bullets` is unchanged.
- `Joined` escapes line breaks inside messages and labels as `\n` and `\r`. In 0.4 it wrote them as is.
- `OneLine` escapes line breaks inside messages as the two characters `\n` and `\r`. In 0.4 it wrote them as is.
- `errors.chain()` on a `ManyErrors` now resolves to `ErrorExt::chain`, which prints only the one-line summary, because `ManyErrors::source()` is `None`. In 0.4 the inherent `chain()` printed the tree. Use `errors.formatted::<Tree>()`.

### Changed

- The minimum supported Rust version is 1.100 (edition 2024).
- **Breaking:** `MainResult<E, F, T = ()>` is now `MainResult<T, E, F = OneLine>`. `T` comes first and has no default.
- **Breaking:** `FormatError` is renamed `ErrorExt`. Its renderers return `impl Display + Debug` instead of `FormattedRef`, and ignore formatter flags. `formatted::<F>()` checks `F: Format<Self>` at the call.
- **Breaking:** `WithContext<C, E, F>` loses its strategy parameter and is now `WithContext<C, E>`. `WithPath<C, E>` is now `WithPath<P, E>`, an alias of `WithContext<DisplayPath<P>, E>`.
- **Breaking:** `ResultExt::context` is renamed `with_context`, and the old closure form `with_context` is renamed `with_context_lazy`. `ResultExt` is sealed.
- **Breaking:** `ManyErrors<C, E, GC, F, GF>` is now `ManyErrors<E, L = !>`, an opaque struct. A leaf is any error `E`; put context on it with `WithContext`. `L` is the group label type; the default `!` means no groups. `Node<E, L>` is `Leaf(E)` or `Group(L, ManyErrors<E, L>)`.
- **Breaking:** `Chain<C: Connectors>` and `Tree<C, HEADER>` are now `Chain<G: Glyphs>` and `Tree<G: Glyphs>`. `Unicode` and `Ascii` implement `Glyphs`.
- **Breaking:** `OneLine` takes a separator parameter: `OneLine<S: Sep = ColonSpace>`.
- **Breaking:** `NewLine`, `Space` and `ColonSpace` are unit structs that implement `Sep`, not aliases of `Lit`.
- **Breaking:** `sources` takes `&(dyn Error + 'static)` and returns an iterator that is `Clone` and `FusedIterator`. Its items can be downcast. For a `?Sized` or borrowed error, use the new `walk`.
- **Breaking:** the `many_errors`, `separator` and `with_context` modules are private. Their items are exported at the crate root.

### Added

- `Pretty`: the layout of std `Report::pretty(true)`, byte for byte.
- `Json` (feature `json`) and `ErrorExt::serialize_chain` (feature `serde`): the chain as `{"error":"top","error.sources":["mid","root"]}`.
- `Glyphs`, `GlyphSet` and `Auto`: `Auto` picks Unicode or ASCII glyphs from the environment, once per process.
- `exit::{Exit, ExitResult, ExitError}`: return an error from `main` with your own exit code.
- `ErrorExt::{pretty, root_cause, find_source, contains}`.
- `ResultExt::{with_path, located, erase, unwrap_chain, expect_chain}` and `Located<E>`.
- `ManyErrors::{check, nodes, leaves, map, map_labels, detach_each}` and `ResultIteratorExt::{collect_all, partition_results}`.
- `Sep`, `SemicolonSpace`.
- `walk`: iterates over a chain like `sources`, for errors that are `?Sized` or not `'static`.
- `miette::Diagnostic` for `WithContext` and `ManyErrors` (feature `miette7`).
- Examples `cli`, `library`, `service` and `custom_strategy`. A test checks that the README shows their exact code and output.

### Removed

- **Breaking:** `Lit`, `ColonChar`, `Connectors`, `TreeConnectors`, `ErrorSet`, `Subgroup`, `ContextField`, `ErrorField`, `ContextPath`, `Colon`, `PathColon`, `DisplaySwapDebug`, `MainResultWithSuggestion`, `Display` for `MainError`, `Display` and `Error` for `Node` and `Subgroup`, `ManyErrors::into_group`, `push_some`, `err`, `map_err`, `map_context`, the `Add` and `AddAssign` impls on `ManyErrors`, `From<(C, E)>` for `WithContext`, `From<(C, Result<T, E>)>` for `ManyErrors`, `ErrorCount`, `LeafChain`, `NO_ERRORS`, `FormattedRef`, `Detached::new`, `Detached::with_source`, the `indent` module with `indented` and `Repeat`, the `HEADER` parameter of `Tree`, and every `with_formats` and `with_format` method.

### Upgrade table

| 0.4 | 0.5 |
|---|---|
| `Format<E>` | `Format<T>` (same method) |
| `AsDisplay` | `AsDisplay` |
| `sources(&dyn Error)` | `sources(&(dyn Error + 'static))`, whose items can be downcast; `walk(&(dyn Error + 'a))` for a `?Sized` or borrowed error |
| `FormatError` | `ErrorExt` |
| `FormatError::one_line()` | `ErrorExt::one_line()` |
| `FormatError::chain()` | `ErrorExt::chain()` |
| `FormatError::suggestion()` | `error.formatted::<Suggestion>()` |
| `FormatError::formatted::<F>()` | `ErrorExt::formatted::<F>()` |
| `FormatError::detach()` | `ErrorExt::detach()` |
| `Formatted<E, F>`, `new`, `inner`, `into_inner` | `Formatted<T, F>`, same methods |
| `FormattedRef<'a, E, F>`, `FormattedRef::new` | removed; the `ErrorExt` renderers return `impl Display + Debug`. In a signature, write `impl Display + '_`, or own the value with `Formatted<E, F>` |
| `OneLine` | `OneLine` (`OneLine<S = ColonSpace>`) |
| `Chain<C>` | `Chain<G>` |
| `Connectors` (`LAST`, `GAP`) | removed; implement `Glyphs` and return a `GlyphSet` (`last`, `gap`) |
| `TreeConnectors` (`BRANCH`, `VERT`) | removed; `GlyphSet` fields `branch`, `pipe` |
| `Unicode`, `Ascii` | `Unicode`, `Ascii` (now `Glyphs`) |
| `Detached`, `message`, `cause` | `Detached`, same methods |
| `Detached::new`, `Detached::with_source` | removed; use `error.detach()` |
| `indent` module, `indent::indented`, `indent::Repeat` | removed |
| `MainResult<E, F, T>` | `MainResult<T, E, F>` |
| `MainResult<E>` | `MainResult<(), E>` |
| `MainResultWithSuggestion<E, F, T>` | `MainResult<T, E, WithSuggestion<F>>` |
| `MainError<E, F>`, `new`, `inner`, `into_inner` | `MainError<E, F>`, same methods |
| `Display` for `MainError` | removed; `MainError` implements only `Debug`. Use `{:?}`, or `error.inner().formatted::<F>()` |
| `WithSuggestion<F, Sep>` | `WithSuggestion<F, S>` |
| `DisplaySwapDebug<T>`, `new`, `inner`, `into_inner` | removed; `MainError<E, F>` renders through `F` |
| `many_errors` module | private; use the crate-root exports |
| `many_errors::{Iter, IterMut, IntoIter}`, `ManyErrors::iter()` | `ManyErrors::nodes()` (`slice::Iter`); `IntoIterator` yields `vec::IntoIter` |
| `ManyErrors::iter_mut()` | removed |
| `ManyErrors<C, E>` | `ManyErrors<WithContext<C, E>>` |
| `ManyErrors<C, E, GC>` | `ManyErrors<WithContext<C, E>, GC>` |
| `ManyErrors::{None, One, Many}` variants | removed; use `is_empty()`, `nodes()`, `leaves()` |
| `ErrorSet<E>` | `ManyErrors<E>` |
| `ManyErrors::new()` | `ManyErrors::new()` (no groups) or `ManyErrors::default()` |
| `ManyErrors::is_empty()` | `ManyErrors::is_empty()` |
| `ManyErrors::len()` | `ManyErrors::len()` (now counts every error in every group) |
| `push_error(error)` | `push(error)` |
| `push(context, error)` | `push(WithContext::new(context, error))` |
| `push_some(context, option)` | `if let Some(e) = option { errors.push(WithContext::new(context, e)) }` |
| `push_result(context, result)` | `check(result.with_context(context))` |
| `push_group(context, errors)` | `push_group(label, errors)` |
| `sub.into_group(label)` | removed; `let mut group = ManyErrors::default(); group.push_group(label, sub);` |
| `push_node(impl Into<Node>)` | `push_node(Node)` |
| `into_result(ok)` | `into_result(ok)` |
| `err()` | `(!errors.is_empty()).then_some(errors)`, or `into_result(())` |
| `map_err(f)` (maps the error inside each leaf) | `map(\|e\| WithContext::new(e.context, f(e.error)))`; `map(f)` maps whole leaves |
| `map_context(f)` (maps each leaf context) | `map(\|e\| WithContext::new(f(e.context), e.error))`; `map_labels(f)` maps group labels, which 0.4 could not map |
| `ManyErrors::collect_results(pairs)` | `pairs.into_iter().map(\|(c, r)\| r.with_context(c)).collect_all::<Vec<_>>()` |
| `with_formats::<F, GF>()` | removed |
| `tree()`, `chain()` | `formatted::<Tree>()` |
| `list()` | `formatted::<List>()` |
| `bullets()` | `formatted::<Bullets>()` |
| `one_line()` | `one_line()`, `to_string()` or `formatted::<Joined>()` |
| `detach()` | `detach()`; `detach_each()` keeps the structure |
| `formatted::<F>()` (inherent) | `ErrorExt::formatted::<F>()` |
| `a + b` (`Add<ManyErrors>`), `a += b` | removed; `b.into_iter().for_each(\|node\| a.push_node(node))` for a flat merge, or `a.push_group(label, b)` to keep a label |
| `a + (c, e)`, `a += (c, e)` | removed; `a.push(WithContext::new(c, e))` |
| `a + (c, r)`, `a += (c, r)` | removed; `a.check(r.with_context(c));` |
| `a + opt`, `a += opt` (`Add<Option<I>>`, `AddAssign<Option<I>>`) | removed; `if let Some(e) = opt { a.push(e) }` |
| `FromIterator` and `Extend` of `(C, E)`, `(C, Result)`, `WithContext`, `Node`, `ControlFlow` | `FromIterator<E>` and `Extend<E>`; `collect_all` and `partition_results` for `Result`s |
| `From<(C, Result<T, E>)> for ManyErrors` | removed; `pairs.into_iter().map(\|(c, r)\| r.with_context(c)).collect_all::<Vec<_>>()` or `.partition_results()` |
| `Node<C, E, GC, F, GF>`, `Leaf(WithContext)`, `Group(Subgroup)` | `Node<E, L>`, `Leaf(E)`, `Group(L, ManyErrors<E, L>)` |
| `Node::{is_leaf, as_leaf, as_group}`, `From` impls into `Node` | removed; `match` on `Node::Leaf(e)` and `Node::Group(label, errors)` |
| `Display` and `Error` for `Node` and `Subgroup` | removed; `match` on `Node` and render the leaf, or iterate `leaves()` |
| `Subgroup`, `Subgroup::new`, fields `context` and `errors` | `Node::Group(label, errors)` |
| `Tree<C, HEADER>` | `Tree<G>`; no option to drop the header |
| `List`, `Bullets`, `Joined` | `List`, `Bullets`, `Joined` |
| `many_errors::strategy` module, `ErrorCount`, `LeafChain`, `NO_ERRORS` | removed |
| `DisplayPath<T>`, `new`, `inner`, `into_inner` | `DisplayPath<P>`, same methods |
| `separator` module | private; use the crate-root exports |
| `Lit<A, B>` | removed; implement `Sep` |
| `ColonChar` | removed; implement `Sep` with `const SEP: &'static str = ":"` |
| `NewLine`, `Space`, `ColonSpace` | `NewLine`, `Space`, `ColonSpace` (now `Sep` structs) |
| `Empty` | `Empty` |
| `Then<Sep, R>` | `Then<S, R>` |
| tuple strategies `(A, B)` to `(A, B, C, D, E, F)` | unchanged |
| `Suggest`, `Suggestion` | `Suggest`, `Suggestion` |
| `with_context` module | private; use the crate-root exports |
| `WithContext<C, E, F>`, fields `context`, `error`, `new` | `WithContext<C, E>`, same fields and `new` |
| `WithContext::with_format::<F>()` | removed; pick the strategy where you render |
| `From<(C, E)> for WithContext`, `(c, e).into()` | removed; `WithContext::new(c, e)` or `with_context` |
| `WithPath<C, E>` | `WithPath<P, E>`; build it with `result.with_path(path)` |
| `ContextField`, `ErrorField`, `ContextPath` | removed |
| `Colon`, `PathColon` | removed; `WithContext` and `WithPath` always render as `context: error` in `OneLine` |
| `ResultExt::context(c)` | `ResultExt::with_context(c)`. 0.5 needs `E: Error` and `C: Display`, so `Result<_, String>` no longer works. `anyhow::Context` and the context traits of eyre and snafu also have `with_context`: with one of them in scope too, the call fails with E0034, so write `ResultExt::with_context(result, c)`. |
| `ResultExt::with_context(\|\| c)` | `ResultExt::with_context_lazy(\|\| c)` |

## [0.4.0] - 2026-11-13

### Added

- Tuple strategies: tuples of 2 to 6 `Format` strategies implement `Format` and run left to right against the same value, e.g. `(OneLine, NewLine, Suggestion)` or `(ContextField, ColonSpace, ErrorField)`.
- `separator::Lit<const A: char, const B: char>`: writes one or two fixed characters, e.g. `Lit<'-', '>'>` writes `->`. `NewLine`, `Space`, `ColonChar` and `ColonSpace` are aliases of it.
- `separator::Then<Sep, R>`: writes `Sep` and then `R`, but only when `R` renders something.
- `FormattedRef<'a, E, F>`: the borrowing twin of `Formatted`. Its `Display` needs only `F: Format<E>`, and `E` may be unsized (`dyn Error`).
- `MainError<E, F>`: the error half of `MainResult`. `From<S>` is implemented for every `S: Error` with `E: From<S>`, so `?` in `main` converts `E` itself and any error `E` has a `From` impl for, in one hop.
- `ResultExt::{context, with_context}` on `Result`: tags the error with a context value and yields a `WithContext`. The format strategy is inferred from the `From` target at the `?` or from the return type.
- `Detached` (requires `alloc`): an owned, cloneable, `Send + Sync + 'static` snapshot of an error chain, taken with `FormatError::detach()` or built with `Detached::new` and `Detached::with_source`. It implements `Error` and renders through every strategy like the original.
- `ManyErrors::collect_results`: splits `(context, Result)` pairs into `Ok(Vec<T>)` or the aggregate of every failure.
- `ManyErrors`: `FromIterator` and `Extend` accept `(C, Result<T, E>)`; `Ok` items are skipped.
- `ManyErrors::detach()`: inherent method that snapshots the deep one-line rendering, shadowing the shallow `FormatError::detach()`. `errs.map_err(|e| e.detach())` keeps the structure instead.
- `ManyErrors::chain()`: inherent method, same rendering as `tree()`. Together with the inherent `one_line()` it shadows the shallow `FormatError` method of the same name on a concrete `ManyErrors`.
- `inner()` and `into_inner()` on `Formatted`, `MainError`, `DisplaySwapDebug` and `DisplayPath`.
- `DisplayPath::new`, a `const fn` constructor next to the existing `From` impl.
- `#[diagnostic::on_unimplemented]` messages on `Format`, `Suggest`, `Connectors` and `TreeConnectors` that name the strategy and the value type.
- Crate-root exports for the types used in signatures: `Lit`, `Then`, `NewLine`, `Space`, `ColonChar`, `ColonSpace`, `Empty`, `ContextField`, `ErrorField`, `ContextPath`, `WithPath`, `ResultExt`, `ErrorCount`, `LeafChain`.
- `ErrorSet<E>`: alias of `ManyErrors<(), E, (), ErrorField, Empty>` for errors with no context. Leaves render as the bare error, groups carry no label. Build it with `push_error`, or collect or extend from an iterator of `E` (`FromIterator<E>` and `Extend<E>` hold for any `ManyErrors<(), E, ..>`).
- Static assertions that the wrappers are `Send + Sync` whatever the strategy type.

### Changed

- **Breaking:** `FormatError::{one_line, chain, suggestion, formatted}` and the `ManyErrors` helpers (`tree`, `list`, `bullets`, `one_line`, `formatted`) return `FormattedRef<'_, Self, F>` instead of `Formatted<&Self, F>`. Code that only displays the result is unaffected.
- **Breaking:** `MainResult<E, F, T>` is `Result<T, MainError<E, F>>` instead of `Result<T, DisplaySwapDebug<Formatted<E, F>>>`. The same change applies to `MainResultWithSuggestion`.
- **Breaking:** `WithSuggestion<F, Sep>` is `(F, Then<Sep, Suggestion>)`. An error whose hint renders empty no longer prints a trailing separator.
- **Breaking:** `with_context::Colon` and `with_context::PathColon` are tuples: `(ContextField, ColonSpace, ErrorField)` and `(ContextPath, ColonSpace, ErrorField)`.
- **Breaking:** `NewLine`, `Space`, `ColonChar` and `ColonSpace` are type aliases of `Lit` instead of separate structs.
- **Breaking:** the free function `chain()` is renamed `sources()`, so it no longer shares a name with `FormatError::chain()` and the `Chain` strategy.
- **Breaking:** `ManyErrors::map_err` and `ManyErrors::map_context` keep the `F` and `GF` format parameters instead of resetting them to the defaults.
- **Breaking:** `Iter`, `IterMut` and `IntoIter` are no longer exported at the crate root; they stay under `many_errors`.
- **Breaking:** `path_display` is a private module; `DisplayPath` is exported at the crate root only. `many_errors` no longer re-exports `Ascii`, `Unicode`, `Connectors` and `TreeConnectors`.
- A group label that renders empty (e.g. `GF = Empty`) no longer leaves a stray `" "` or `": "` before the group's errors, in `Display` and in every aggregate strategy.
- **Breaking:** `push_group`, `into_group`, `push_node` and `FromIterator`/`Extend` of `Node` skip a group with no errors, so a sub-aggregate that collected nothing no longer counts as a failure. `into_group` on an empty aggregate returns an empty aggregate.
- `List` and `Bullets` re-indent multiline content to the column right after the row marker, so continuation lines align under the text of `1. `, `10. ` and `• ` rows.
- Tuple strategies render each element through a fresh formatter: width, precision and fill flags of the outer formatter no longer pad or truncate every field separately.
- `Suggestion` formats any `E: Suggest`; the `E: Error` bound is gone.
- The `Error` impls and rendering of `WithContext`, `ManyErrors`, `Node` and `Subgroup` no longer require `E: 'static`.
- `DisplaySwapDebug::new` is a `const fn`, like the constructors of the other wrappers. `Formatted`, `FormattedRef`, `MainError`, `DisplaySwapDebug` and `WithContext` are `#[must_use]`.
- `itertools` is a dev-dependency only. The crate's single runtime dependency is `derive-where`.

### Removed

- **Breaking:** `Add<L, R>` and the `separator` aliases `WithSep`, `WithSpace`, `WithNewLine`, `WithColonSpace`. Use tuples.
- **Breaking:** the `impl_ref_format!` macro and the `Format<&T>` forwarders on the built-in strategies. `FormattedRef` makes them unnecessary.
- **Breaking:** `From<E> for DisplaySwapDebug<Formatted<E, F>>`. `MainError` carries the `?` conversion now.
- **Breaking:** `with_context::WithContextColon` and `with_context::WithContextPathColon`.
- **Breaking:** `ManyErrors::joined()` and `ManyErrors::ok()`.

### Migration

| 0.3 | 0.4 |
|---|---|
| `Add<L, R>` | `(L, R)` |
| `Add<Add<A, B>, C>` | `(A, B, C)` |
| `WithSep<L, Sep, R>` | `(L, Sep, R)` |
| `WithSpace<L, R>` | `(L, Space, R)` |
| `WithNewLine<L, R>` | `(L, NewLine, R)` |
| `WithColonSpace<L, R>` | `(L, ColonSpace, R)` |
| `impl_ref_format!(MyFmt)` | delete it; implement `Format<T>` only |
| `impl Format<&T> for MyFmt` | delete it; implement `Format<T>` only |
| `Formatted<&E, F>` as a return type of the borrowing helpers | `FormattedRef<'_, E, F>` |
| `DisplaySwapDebug<Formatted<E, F>>` | `MainError<E, F>` |
| `DisplaySwapDebug::from(Formatted::new(e))` | `MainError::new(e)` |
| `.map_err(AppError::from)?` in `main` | `?` |
| `.map_err(\|e\| WithContext::new(ctx, e))` | `.context(ctx)` |
| `WithContextColon<C, E>` | `WithContext<C, E>` |
| `WithContextPathColon<C, E>` | `WithPath<C, E>` |
| `errortools::chain(&error)` | `errortools::sources(&error)` |
| `errs.joined()` | `errs.one_line()` |
| `errs.ok()` | `errs.is_empty()` (`.then_some(())` for the `Option`) |
| `errortools::{Iter, IterMut, IntoIter}` | `errortools::many_errors::{Iter, IterMut, IntoIter}` |
| `errortools::path_display::DisplayPath` | `errortools::DisplayPath` |
| `errortools::many_errors::{Ascii, Unicode, Connectors, TreeConnectors}` | `errortools::{Ascii, Unicode, Connectors, TreeConnectors}` |
| `impl<E: Error + Suggest> Format<E>` bound copied from `Suggestion` | `E: Suggest` is enough |

## [0.3.1] - 2026-06-25

### Added

- `core::ops::Add` and `AddAssign` on `ManyErrors` for another `ManyErrors`, a `(C, E)` pair, a `(C, Result<T, E>)` pair (`Ok` is skipped), and an `Option` of any of those (`None` is skipped).
- `ManyErrors::push_some` and `ManyErrors::push_result`: push a leaf only for `Some` / `Err`.
- `ManyErrors::into_group`: wraps the aggregate as a labeled sub-group of a new `ManyErrors`.
- `ManyErrors::ok` and `ManyErrors::err`: `Option` views of the aggregate, mirroring `Result::ok` / `Result::err`.
- `ManyErrors::map_err` and `ManyErrors::map_context`: map every leaf error or leaf context, groups included.
- `ManyErrors::one_line()`: inherent method that renders like `joined()` and shadows the shallow `FormatError::one_line`.
- `From<(C, Result<T, E>)> for ManyErrors`.

### Changed

- `ManyErrors` docs: a warning that `FormatError::one_line` / `FormatError::chain` do not walk the aggregate, and the recommended way to embed a `ManyErrors` in an error enum.

## [0.3.0] - 2026-06-23

### Added

- `ManyErrors<C, E, GC, F, GF>` (requires `alloc`) -- aggregates context-tagged errors as a rose tree. Costs nothing until needed: `None` while empty, one inline slot for the first error, a `Vec` only from the second. Implements `Error`, `Add`, `FromIterator`, and `Extend` for `Node`, `WithContext`, `(C, E)`, and `ControlFlow` pairs. `into_result(ok)` converts to `Ok`/`Err` in one call.
- `Node<C, E, GC, F, GF>` and `Subgroup<C, E, GC, F, GF>` (requires `alloc`) -- the two child variants of `ManyErrors`: leaf `WithContext` pairs and labeled sub-groups.
- `Iter`, `IterMut`, `IntoIter` (requires `alloc`) -- iterator types over the direct children of a `ManyErrors`, returned by `iter()`, `iter_mut()`, and `into_iter()`.
- `Tree<Conn, HEADER>`, `List`, `Bullets`, `Joined` (requires `alloc`) -- aggregate rendering strategies. `Tree` draws a branching Unicode tree walking each leaf's source chain. `List` renders a numbered outline. `Bullets` uses `•` markers. `Joined` serializes to a single `;`-separated line. All are available via inherent helpers (`errs.tree()`, etc.) and via `errs.formatted::<F>()` for full generic control.
- `Connectors` / `TreeConnectors` traits with the `Unicode` and `Ascii` glyph sets, shared by `Chain` and the aggregate `Tree` (so `Chain<Ascii>` and `Tree<Ascii>` look consistent).

### Changed

- **Breaking:** `Tree<M, I>` (the per-error source-chain ladder) renamed to `Chain<C>`. The type-parameter API changed too: the old `Marker + Indent` pair is replaced by a single `Connectors` impl (e.g. `Chain<Ascii>`). The `Tree` name is now used for the `ManyErrors` aggregate branching renderer.
- **Breaking:** `FormatError::tree()` renamed to `FormatError::chain()`, matching the `Tree` → `Chain` strategy rename.
- **Breaking:** the `separator::Colon` tag (added in 0.2.0) renamed to `separator::ColonChar`, to avoid colliding with the `with_context::Colon` *pair* strategy -- a misimport between the two would compile but render each leaf as a bare `":"`.

## [0.2.0] - 2026-05-17

### Added

- `WithContext<C, E, F>` -- tag any error with a context value (path, attempt number, etc.). `Colon` is the default strategy; `PathColon` handles
  `Path`/`PathBuf` directly without a newtype. `WithPath<C, E>` aliases the path case. The wrapper's `Error::source` skips its inner error so chain walkers don't print it twice.
- `Suggest` trait for per-variant "Did you mean..." hints, and the `Suggestion` `Format` strategy that renders them. `error.suggestion()` prints the top-level hint via `Display`. Default `Suggest::fmt` writes nothing, so types only implement it for variants that have a hint.
- `DisplayPath` wrapper in the `path_display` module -- drops `&Path`/`PathBuf` into any `Display` context.
- `T` generic on `MainResult<E, F, T = ()>` so `main` can return `ExitCode` or any `Termination` type.
- `Add<L, R>` -- type-level combinator that runs two `Format` strategies in sequence. Compose with the new `separator` module (`NewLine`, `Space`, `Empty`, `Colon`, `ColonSpace`) to build strategies like `Add<Add<OneLine, NewLine>, Suggestion>` without writing a new impl. Bounds compose automatically -- using `Suggestion` in the chain still requires `E: Suggest`.
- `WithSep<L, Sep, R>` alias -- sugar for `Add<Add<L, Sep>, R>` so the separator reads in the middle. Plus pre-baked variants in `separator`: `WithSpace<L, R>`, `WithNewLine<L, R>`, `WithColonSpace<L, R>`.
- `with_context::ContextField`, `ErrorField`, and `ContextPath` (std-only) -- `Format` extractor strategies that read fields of `WithContext`. Compose with separators to build custom pair strategies, e.g. `WithSep<ContextField, Space, ErrorField>` for a space-delimited pair.

### Changed

- **Breaking:** `Format` is now `Format<E: ?Sized>` (the `E: Error` bound on the trait is gone). Strategies that walk the source chain still need `E: Error` and declare it themselves. The motivation: composing strategies through non-error types (e.g. `WithContext`) required dropping the trait-level `Error` bound. Existing impls keep working -- the bound just moves from the trait to each impl that needs it.
- **Breaking:** `with_context::Colon` and `with_context::PathColon` are now `type` aliases over `Add` rather than dedicated structs: `Colon = Add<Add<ContextField, ColonSpace>, ErrorField>`. The `WithContext::<_, _, Colon>` / `WithContextColon` / `WithPath` surface is unchanged; only code that named the strategies as `struct Colon;` (e.g. an explicit `impl ContextFormat for Colon`) is affected.
- **Breaking:** `WithContext`'s `Display`, `Error`, and `with_format` bounds switched from `F: ContextFormat<C, E>` to `F: Format<WithContext<C, E, F>>`.

### Removed

- **Breaking:** `FormatOneLine` type alias. Use `Formatted<E, OneLine>`.
- **Breaking:** `with_context::ContextFormat<C, E>` trait. Custom pair strategies now `impl<C, E, F> Format<WithContext<C, E, F>> for MyFmt` and pull fields off `&WithContext` directly. The pre-composed `Colon` / `PathColon` aliases cover the previous defaults.

## [0.1.0] - 2025-01-01

### Added

- `MainResult<E, F>` -- drop-in `Result` for `fn main` that prints errors via
  `Display` (and the full source chain) instead of `Debug`.
- `OneLine` format -- joins the error chain with `": "`.
- `Tree<M, I>` format -- multi-line indented tree, marker and indent
  customizable via any `Display + Default` types.
- `Format` trait + `chain()` iterator for writing custom strategies.
- `FormatError` extension trait (`one_line()`, `tree()`, `formatted::<F>()`)
  on any `Error`, including `&dyn Error`.
- `DisplaySwapDebug<E>` wrapper that swaps `Debug`/`Display`.
- `no_std` support via `default-features = false`.

[0.5.0]: https://github.com/maxwase/errortools/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/maxwase/errortools/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/maxwase/errortools/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/maxwase/errortools/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/maxwase/errortools/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/maxwase/errortools/releases/tag/v0.1.0
