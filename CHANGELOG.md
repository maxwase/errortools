# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.0] - Unreleased

0.4 is a rewrite. The strategy now lives only in types you name where you render (`MainResult<T, E, Chain>`, `error.formatted::<Json>()`), never in the values you build. The upgrade table below maps every public 0.3 item. The [upgrade guide](https://github.com/maxwase/errortools/blob/master/plugins/errortools/skills/using-errortools/references/upgrading-to-0.4.md) has the same table and output changes, plus simplifications to apply while upgrading.

### Changes that compile but print differently

Read these first: the compiler does not flag them.

- `WithContext`'s `Display` writes only the context. In 0.3 it wrote `context: error`. Code that prints a `WithContext` with `{}` now gets the context alone; use `one_line()` for the whole chain.
- `WithContext::source()` returns the wrapped error. In 0.3 it returned the wrapped error's source and skipped one level. Code that walks `source()` by hand now sees one more level. `OneLine` output is unchanged. `Chain` now puts the context and the wrapped error on separate lines.
- `ManyErrors::len()` counts every error in every group. In 0.3 it counted the direct children, so a group counted as 1.
- `ManyErrors` headers count every error in every group. In 0.3 they counted the direct children.
- A lone error now gets a header too: `1 error:`. In 0.3 it printed bare.
- `ManyErrors`'s `Display` is now the deep `Joined` line, with each leaf's whole chain. In 0.3 it was a shallow summary: each child's own message, with no sources. `errors.chain()` prints this line too.
- In `Tree`, each leaf prints its whole chain joined by `: ` on one row. In 0.3 `Tree` put each leaf source on its own `└─` row.
- `List` nests children by three spaces, not four, and lines up the continuation lines of a multi-line message under the message text. In 0.3 they were indented by two spaces. `Bullets` is unchanged.
- Empty groups never render and never count. In 0.3 an empty group printed `label: no errors` and counted as one error.
- `Joined` escapes line breaks inside messages and labels as `\n` and `\r`. In 0.3 it wrote them as is.
- `OneLine` escapes line breaks inside messages as the two characters `\n` and `\r`. In 0.3 it wrote them as is.
- `WithSuggestion` writes the separator only when the hint renders something. In 0.3 an error with no hint printed a trailing newline.

### Changed

- The minimum supported Rust version is 1.100 (edition 2024).
- **Breaking:** `MainResult<E, F = OneLine, T = ()>` is now `MainResult<T, E, F = OneLine>`. `T` comes first and has no default. It is `Result<T, MainError<E, F>>` instead of `Result<T, DisplaySwapDebug<Formatted<E, F>>>`.
- **Breaking:** `FormatError` is renamed `ErrorExt`. Its renderers return `impl Display + Debug` instead of `Formatted<&Self, F>`, and ignore formatter flags. `formatted::<F>()` checks `F: Format<Self>` at the call.
- **Breaking:** the free function `chain` is renamed `sources`. It takes `&(dyn Error + 'static)` and returns an iterator that is `Clone` and `FusedIterator`. Its items can be downcast. For a `?Sized` or borrowed error, use the new `walk`.
- **Breaking:** `WithContext<C, E, F>` loses its strategy parameter and is now `WithContext<C, E>`. `WithPath<C, E>` is now `WithPath<P, E>`, an alias of `WithContext<DisplayPath<P>, E>`.
- **Breaking:** `ManyErrors<C, E, GC, F, GF>` is now `ManyErrors<E, L = !>`, an opaque struct instead of an enum. A leaf is any error `E`; put context on it with `WithContext`. `L` is the group label type; the default `!` means no groups. `Node<E, L>` is `Leaf(E)` or `Group(L, ManyErrors<E, L>)`. `push` takes the leaf alone, `push_node` takes a `Node`, and `FromIterator` and `Extend` take `E`.
- **Breaking:** `Chain<C: Connectors>` and `Tree<Conn, HEADER>` are now `Chain<G: Glyphs>` and `Tree<G: Glyphs>`. `Unicode` and `Ascii` implement `Glyphs`.
- **Breaking:** `OneLine` takes a separator parameter: `OneLine<S: Sep = ColonSpace>`.
- **Breaking:** `WithSuggestion<F, Sep>` is `(F, Then<S, Suggestion>)` instead of an alias of `Add`.
- **Breaking:** `NewLine`, `Space` and `ColonSpace` are unit structs that implement `Sep`. `ColonSpace` is no longer an alias of `Add<ColonChar, Space>`.
- **Breaking:** the `many_errors`, `separator`, `with_context` and `path_display` modules are private. Their items are exported at the crate root.
- `Suggestion` formats any `E: Suggest`; the `E: Error` bound is gone.

### Added

- `Pretty`: the layout of std `Report::pretty(true)`, byte for byte.
- `Json` (feature `json`) and `ErrorExt::serialize_chain` (feature `serde`): the chain as `{"error":"top","error.sources":["mid","root"]}`.
- `Glyphs`, `GlyphSet` and `Auto`: `Auto` picks Unicode or ASCII glyphs from the environment, once per process.
- `MainError<E, F>`: the error half of `MainResult`. `From<S>` is implemented for every `S: Error` with `E: From<S>`, so `?` in `main` converts in one hop.
- `exit::{Exit, ExitResult, ExitError}`: return an error from `main` with your own exit code.
- `ErrorExt::{pretty, find_source}`.
- `ResultExt` (sealed) on `Result`: `context`, `with_context`, `with_path`, `located`, `erase`, `unwrap_chain`, `expect_chain`, and `Located<E>`.
- `ManyErrors::{check, nodes, leaves, map, map_labels}` and `ResultIteratorExt::{collect_all, partition_results}`.
- Tuple strategies: tuples of 2 to 6 `Format` strategies implement `Format` and run left to right against the same value, e.g. `(OneLine, NewLine, Suggestion)`.
- `Sep`, `SemicolonSpace` and `Then<S, R>`, which writes `S` and then `R`, but only when `R` renders something.
- `walk`: iterates over a chain like `sources`, for errors that are `?Sized` or not `'static`.
- `inner` and `into_inner` on `Formatted`, `MainError` and `DisplayPath`; `DisplayPath::new`.
- `Suggest` for `WithContext`, forwarding to the wrapped error.
- `#[diagnostic::on_unimplemented]` messages on `Format`, `Sep`, `Glyphs` and `Suggest`.
- `miette::Diagnostic` for `WithContext` and `ManyErrors` (feature `miette7`).
- `Serialize` and `Deserialize` for `ManyErrors` and `Node` (feature `serde`).
- Examples `cli`, `library`, `service` and `custom_strategy`. A test checks that the README shows their exact code and output.

### Removed

- **Breaking:** `Add<L, R>` and the `separator` aliases `WithSep`, `WithSpace`, `WithNewLine`, `WithColonSpace`. Use tuples.
- **Breaking:** the `impl_ref_format!` macro and the `Format<&T>` forwarders on the built-in strategies.
- **Breaking:** `ColonChar`, `Connectors`, `TreeConnectors` and the glyph consts on `Unicode` and `Ascii`.
- **Breaking:** `DisplaySwapDebug`, `MainResultWithSuggestion` and `FormatError::suggestion`.
- **Breaking:** `Colon`, `PathColon`, `ContextField`, `ErrorField`, `ContextPath`, `WithContextColon`, `WithContextPathColon`, `WithContext::with_format` and `From<(C, E)>` for `WithContext` and `Node`.
- **Breaking:** the `ManyErrors` variants `None`, `One` and `Many`; `Subgroup`; `Node::{is_leaf, as_leaf, as_group}`; `Display` and `Error` for `Node` and `Subgroup`; `ManyErrors::{push_some, push_result, into_group, iter, iter_mut, ok, err, map_err, map_context, tree, list, bullets, joined}` and the inherent `one_line` and `formatted`; `Iter`, `IterMut` and `IntoIter`; the `Add` and `AddAssign` impls on `ManyErrors`; `From<(C, Result<T, E>)>` for `ManyErrors`; `FromIterator` and `Extend` of pairs, `WithContext`, `Node` and `ControlFlow`.
- **Breaking:** `ErrorCount`, `LeafChain`, `NO_ERRORS`, the `indent` module with `indented` and `Repeat`, the `HEADER` parameter of `Tree`, and every `with_formats` method.

### Upgrade table

| 0.3 | 0.4 |
|---|---|
| `Format<E>` | `Format<T>` (same method) |
| `AsDisplay` | `AsDisplay` |
| `impl_ref_format!(MyFmt)`, `Format<&T>` on the built-in strategies | removed; implement `Format<T>` only. The renderers borrow the value |
| `chain(&dyn Error)` | `sources(&(dyn Error + 'static))`, whose items can be downcast; `walk(&(dyn Error + 'a))` for a `?Sized` or borrowed error |
| `FormatError` | `ErrorExt` |
| `FormatError::one_line()`, `FormatError::chain()` | `ErrorExt::one_line()`, `ErrorExt::chain()`; they return `impl Display + Debug` instead of `Formatted<&Self, F>` |
| `FormatError::suggestion()` | `error.formatted::<Suggestion>()` |
| `FormatError::formatted::<F>()` | `ErrorExt::formatted::<F>()` |
| `Formatted<E, F>`, `Formatted::new` | `Formatted<T, F>`, `new`; adds `inner` and `into_inner` |
| `OneLine` | `OneLine` (`OneLine<S = ColonSpace>`) |
| `Chain<C>` | `Chain<G>` |
| `Connectors` (`LAST`, `GAP`) | removed; implement `Glyphs` and return a `GlyphSet` (`last`, `gap`) |
| `TreeConnectors` (`BRANCH`, `VERT`) | removed; `GlyphSet` fields `branch`, `pipe` |
| `Unicode`, `Ascii` and their `BRANCH`, `VERT`, `LAST`, `GAP` consts | `Unicode`, `Ascii` (now `Glyphs`); read the glyphs with `Unicode::get()` (needs `use errortools::Glyphs`) |
| `indent` module, `indent::indented`, `indent::Repeat` | removed |
| `MainResult<E, F, T>` | `MainResult<T, E, F>` |
| `MainResult<E>` | `MainResult<(), E>` |
| `MainResultWithSuggestion<E, F, T>` | `MainResult<T, E, WithSuggestion<F>>` |
| `WithSuggestion<F, Sep>` | `WithSuggestion<F, S>` |
| `DisplaySwapDebug<T>`, `DisplaySwapDebug::new`, `From<T> for DisplaySwapDebug<T>` | removed; `MainError<E, F>` (`new`, `inner`, `into_inner`) renders through `F` |
| `DisplaySwapDebug<Formatted<E, F>>` | `MainError<E, F>` |
| `.map_err(AppError::from)?` in `main` | `?`; `MainError<E, F>` converts any error `S` with `E: From<S>` |
| `Add<L, R>` | `(L, R)` |
| `Add<Add<A, B>, C>` | `(A, B, C)` |
| `separator` module | private; use the crate-root exports |
| `separator::WithSep<L, Sep, R>` | `(L, Sep, R)` |
| `separator::WithSpace<L, R>`, `WithNewLine<L, R>`, `WithColonSpace<L, R>` | `(L, Space, R)`, `(L, NewLine, R)`, `(L, ColonSpace, R)` |
| `separator::NewLine`, `separator::Space`, `separator::Empty` | `NewLine`, `Space`, `Empty` at the crate root; `NewLine` and `Space` implement `Sep` |
| `separator::ColonSpace` (`Add<ColonChar, Space>`) | `ColonSpace`, a `Sep` struct |
| `separator::ColonChar` | removed; implement `Sep` with `const SEP: &'static str = ":"` |
| `Suggest`, `Suggestion` | `Suggest`, `Suggestion`; `Suggestion` needs only `E: Suggest` |
| `path_display` module, `path_display::DisplayPath<T>` | `DisplayPath<P>` at the crate root; adds `new`, `inner` and `into_inner` |
| `with_context` module | private; use the crate-root exports |
| `WithContext<C, E, F>`, fields `context`, `error`, `new` | `WithContext<C, E>`, same fields and `new` |
| `with_context::WithContextColon<C, E>` | `WithContext<C, E>` |
| `WithContext::with_format::<F>()` | removed; pick the strategy where you render |
| `From<(C, E)> for WithContext`, `(c, e).into()` | removed; `WithContext::new(c, e)` or `result.context(c)` |
| `.map_err(\|e\| WithContext::new(c, e))` | `.context(c)`, or `.with_context(\|\| c)` to build the context only on error (`ResultExt`) |
| `WithPath<C, E>`, `with_context::WithContextPathColon<C, E>` | `WithPath<P, E>`, an alias of `WithContext<DisplayPath<P>, E>`; build it with `result.with_path(path)` |
| `with_context::Colon`, `with_context::PathColon` | removed; `WithContext` and `WithPath` always render as `context: error` in `OneLine` |
| `with_context::ContextField`, `ErrorField`, `ContextPath` | removed |
| `many_errors` module, `many_errors::strategy` module | private; use the crate-root exports |
| `many_errors::{Ascii, Unicode, Connectors, TreeConnectors}` | `Ascii`, `Unicode` and `Glyphs` at the crate root |
| `ManyErrors<C, E>` | `ManyErrors<WithContext<C, E>>`; with groups, name the label type too: `ManyErrors<WithContext<C, E>, C>` |
| `ManyErrors<C, E, GC>` | `ManyErrors<WithContext<C, E>, GC>` |
| `ManyErrors<C, E, GC, F, GF>` | `ManyErrors<WithContext<C, E>, GC>`; pick the strategy where you render |
| `ManyErrors::{None, One, Many}` variants | removed; use `is_empty()`, `nodes()`, `leaves()` |
| `ManyErrors::new()` | `ManyErrors::new()` (no groups) or `ManyErrors::default()` |
| `ManyErrors::is_empty()` | `ManyErrors::is_empty()` |
| `ManyErrors::len()` | `ManyErrors::len()` (now counts every error in every group) |
| `push(context, error)` | `push(WithContext::new(context, error))` |
| `push_some(context, option)` | `if let Some(e) = option { errors.push(WithContext::new(context, e)) }` |
| `push_result(context, result)` | `check(result.context(context))` |
| `push_group(context, errors)` | `push_group(label, errors)` |
| `sub.into_group(label)` | removed; `let mut group = ManyErrors::default(); group.push_group(label, sub);` |
| `push_node(impl Into<Node>)` | `push_node(Node)` |
| `into_result(ok)` | `into_result(ok)` |
| `ok()` | `errors.is_empty()` (`.then_some(())` for the `Option`) |
| `err()` | `(!errors.is_empty()).then_some(errors)`, or `into_result(())` |
| `iter()`, `Iter` | `nodes()` (`slice::Iter`); `leaves()` for every error in every group |
| `iter_mut()`, `IterMut` | removed |
| `into_iter()`, `IntoIter` | `into_iter()` (`vec::IntoIter`) |
| `map_err(f)` (maps the error inside each leaf) | `map(\|e\| WithContext::new(e.context, f(e.error)))`; `map(f)` maps whole leaves |
| `map_context(f)` (maps each leaf context) | `map(\|e\| WithContext::new(f(e.context), e.error))`; `map_labels(f)` maps group labels, which 0.3 could not map |
| `with_formats::<F, GF>()` on `ManyErrors`, `Node` and `Subgroup` | removed; pick the strategy where you render |
| `tree()` | `formatted::<Tree>()` |
| `list()` | `formatted::<List>()` |
| `bullets()` | `formatted::<Bullets>()` |
| `joined()`, `one_line()` | `one_line()`, `to_string()` or `formatted::<Joined>()` |
| `formatted::<F>()` (inherent) | `ErrorExt::formatted::<F>()` |
| `a + b` (`Add<ManyErrors>`), `a += b` | removed; `b.into_iter().for_each(\|node\| a.push_node(node))` for a flat merge, or `a.push_group(label, b)` to keep a label |
| `a + (c, e)`, `a += (c, e)` | removed; `a.push(WithContext::new(c, e))` |
| `a + (c, r)`, `a += (c, r)` | removed; `a.check(r.context(c));` |
| `a + opt`, `a += opt` (`Add<Option<I>>`, `AddAssign<Option<I>>`) | removed; `if let Some(e) = opt { a.push(e) }` |
| `FromIterator` and `Extend` of `(C, E)`, `WithContext`, `Node`, `ControlFlow` | `FromIterator<E>` and `Extend<E>`; `collect_all` and `partition_results` for `Result`s |
| `From<(C, Result<T, E>)> for ManyErrors` | removed; `pairs.into_iter().map(\|(c, r)\| r.context(c)).collect_all::<Vec<_>>()` or `.partition_results()` |
| `Node<C, E, GC, F, GF>`, `Leaf(WithContext)`, `Group(Subgroup)` | `Node<E, L>`, `Leaf(E)`, `Group(L, ManyErrors<E, L>)` |
| `Node::{is_leaf, as_leaf, as_group}`, `From` impls into `Node` | removed; `match` on `Node::Leaf(e)` and `Node::Group(label, errors)` |
| `Display` and `Error` for `Node` and `Subgroup` | removed; `match` on `Node` and render the leaf, or iterate `leaves()` |
| `Subgroup`, `Subgroup::new`, fields `context` and `errors` | `Node::Group(label, errors)` |
| `Tree<Conn, HEADER>` | `Tree<G>`; no option to drop the header |
| `List`, `Bullets`, `Joined` | `List`, `Bullets`, `Joined` |
| `ErrorCount`, `LeafChain`, `NO_ERRORS` | removed |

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

[0.4.0]: https://github.com/maxwase/errortools/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/maxwase/errortools/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/maxwase/errortools/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/maxwase/errortools/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/maxwase/errortools/releases/tag/v0.1.0
