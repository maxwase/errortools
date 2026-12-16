# Upgrading from errortools 0.3 to 0.4

Read this when code written for 0.3 fails to compile, or when asked to bump the dependency. Bump `errortools = "0.4"` (needs Rust 1.100), fix the compile errors with the table, check the output changes below, then apply the simplifications.

The model change: values no longer carry a strategy. `WithContext` and `ManyErrors` lost their `F` and `GF` parameters, and the strategy is picked where the error is printed (`MainResult<T, E, F>`, `formatted::<F>()`, `Formatted<T, F>`). The same table is in the crate's `CHANGELOG.md`.

## Names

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

## Changes that compile but print differently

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

## Simplifications to apply while there

- `.map_err(|e| WithContext::new(c, e))?` becomes `.context(c)?`, and `.map_err(|e| WithContext::new(path, e))?` into a `WithPath` becomes `.with_path(path)?`.
- `.map_err(AppError::from)?` in `main` becomes `?`.
- Remove explicit pair-format annotations (`WithContext::<_, _, Colon>`, `ManyErrors::<C, E, GC, F, GF>`); there is no strategy parameter to infer any more.
- Replace hand-rolled `match` loops that pick an exit code with `impl exit::Exit for E` and `fn main() -> exit::ExitResult<T, E>`.
- Replace partition-then-check loops over results with `collect_all` or `partition_results`.
