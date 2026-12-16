# Upgrading from errortools 0.4 to 0.5

Read this when code written for 0.4 fails to compile, or when asked to bump the dependency. Bump `errortools = "0.5"` (needs Rust 1.100), fix the compile errors with the tables, then apply the simplifications below.

The model change: values no longer carry a strategy. Wrappers lost their `F` parameters, and the strategy is picked where the error is printed (`MainResult<T, E, F>`, `formatted::<F>()`, `Formatted<T, F>`).

## Names

| 0.4 | 0.5 |
|---|---|
| `use errortools::FormatError` | `use errortools::ErrorExt` (same `one_line`, `chain`, `formatted`; adds `pretty`, `root_cause`, `find_source`, `contains`) |
| `FormattedRef<'_, E, F>` in a signature | `impl Display + '_`, or own the value with `Formatted<E, F>` |
| `e.suggestion()` | `e.formatted::<Suggestion>()` |
| `MainResult<E>`, `MainResult<E, F, T>` | `MainResult<(), E>`, `MainResult<T, E, F>` (success type first) |
| `MainResultWithSuggestion<E>` | `MainResult<(), E, WithSuggestion>` |
| `WithSuggestion<F, Sep>` | `WithSuggestion<F, S>` (unchanged shape) |
| `.context(c)` | `.with_context(c)`. 0.5 needs `E: Error` and `C: Display`, so `Result<_, String>` no longer works. With `anyhow::Context` (or the context traits of eyre or snafu) also in scope, `.with_context(c)` fails with E0034; call `ResultExt::with_context(result, c)` instead. Importing the other trait as `_` does not help. |
| `.with_context(\|\| c)` (closure) | `.with_context_lazy(\|\| c)` |
| `.context(path)` into `WithPath` | `.with_path(path)` |
| `WithContext<C, E, F>` | `WithContext<C, E>` |
| `WithPath<C, E>` (= `WithContext<C, E, PathColon>`) | `WithPath<P, E>` (= `WithContext<DisplayPath<P>, E>`) |
| `w.with_format::<F>()`, `Colon`, `PathColon`, `ContextField`, `ErrorField`, `ContextPath` | removed; pick the layout at the print site |
| `Lit<'-', '>'>`, `ColonChar` | `impl Sep for X { const SEP: &'static str = "->"; }` |
| `Connectors`, `TreeConnectors` | `Glyphs` returning a `&'static GlyphSet` |
| `Tree<G, false>` (no header) | removed; the header is always written |
| `ManyErrors<C, E, GC, F, GF>` | `ManyErrors<E, L = !>` with leaves `WithContext<C, E>` |
| `ErrorSet<E>` | `ManyErrors<E>` |
| `push(c, e)` | `push(WithContext::new(c, e))` |
| `push_error(e)` | `push(e)` |
| `push_result(c, r)` | `check(r.with_context(c))` |
| `push_some(c, opt)` | `if let Some(e) = opt { errors.push(WithContext::new(c, e)) }` |
| `ManyErrors::collect_results(pairs)` | `pairs.into_iter().map(\|(c, r)\| r.with_context(c)).collect_all::<Vec<_>>()` (`ResultIteratorExt`) |
| `.err()` | `(!errors.is_empty()).then_some(errors)` or `into_result(())` |
| `a + b` | `b.into_iter().for_each(\|node\| a.push_node(node))` (flat merge); `a.push_group(label, b)` to keep a label |
| `a += (c, r)` | `a.check(r.with_context(c));` |
| `Add<Option<I>>` (`a + opt`) | `if let Some(e) = opt { a.push(e) }` |
| `From<(C, Result<T, E>)>` / collecting `(c, result)` pairs into `ManyErrors` | `pairs.into_iter().map(\|(c, r)\| r.with_context(c)).collect_all::<Vec<_>>()` or `.partition_results()` |
| `Subgroup` | `Node::Group(label, errors)` |
| `sub.into_group(l)` | `let mut g = ManyErrors::default(); g.push_group(l, sub);` |
| `Node::is_leaf`, `as_leaf`, `as_group` | removed; `match` on `Node::Leaf(e)` / `Node::Group(label, errors)` |
| `From<(C, E)> for WithContext`, `(c, e).into()` | `WithContext::new(c, e)` |
| `DisplaySwapDebug` | removed; `MainError<E, F>` renders through `F` |
| `sources(&e)` on any error | `sources` takes `&(dyn Error + 'static)` and yields `'static` items for downcasting; for `?Sized` or borrowed errors use `errortools::walk(error: &(dyn Error + 'a))` |
| `map_err(f)` (maps the error inside each leaf) | `map(\|e\| WithContext::new(e.context, f(e.error)))` |
| `map_context(f)` (maps each leaf context) | `map(\|e\| WithContext::new(f(e.context), e.error))`; `map_labels(f)` maps group labels, which 0.4 could not map |
| `with_formats::<F, GF>()` | removed; pick the shape at the print site |
| `errs.tree()`, `errs.chain()` | `errs.formatted::<Tree>()` |
| `errs.list()`, `errs.bullets()` | `errs.formatted::<List>()`, `errs.formatted::<Bullets>()` |
| `errs.one_line()` | `errs.to_string()` or `errs.formatted::<Joined>()` |
| `Node::Group(g)` with `g.context`, `g.errors` | `Node::Group(label, errors)` |
| `errortools::many_errors::{Iter, IterMut, IntoIter}` | `errs.nodes()`, `errs.leaves()`, `IntoIterator` |
| `ErrorCount`, `LeafChain`, `NO_ERRORS`, `indent::*`, `Repeat` | removed; write the text directly |
| `Detached::new(msg).with_source(..)` | removed; `Detached` comes only from `e.detach()` |
| exit code other than 1 | `impl exit::Exit for E` + `fn main() -> exit::ExitResult<T, E>` |

## Behaviour changes that compile silently

- `WithContext`'s `Display` is now the context only, and `source()` is the wrapped error. `{w}` used to print `"<context>: <error>"`; now use `w.one_line()`. Chains still render the same text.
- `ManyErrors::len()` counts leaves recursively, not direct children. Headers match it.
- Each leaf in `Tree` and `Joined` prints its whole chain joined by `": "`; `Tree` no longer puts leaf sources on their own `└─` rows.
- `List` nests by three spaces, not four. `Bullets` is unchanged (top rows indent by 2, children nest by 2).
- `ManyErrors`'s `Display` is now the deep `Joined` line (each leaf's full chain); 0.4 printed the shallow summary.
- A lone leaf now gets a `1 error:` header; 0.4 printed it bare.
- `Joined` escapes `\n` inside messages and labels; 0.4 passed it through.
- `OneLine` escapes line breaks inside messages as `\n`.

## Simplifications to apply while there

- `.map_err(|e| WithPath::new(path, e))` becomes `.with_path(path)`, with `?` alone when the target variant is `#[from]`.
- Remove explicit pair-format annotations (`WithContext::<_, _, Colon>`) and `type annotations needed` workarounds; nothing is inferred any more.
- Replace hand-rolled `match` loops that pick an exit code with `impl Exit`.
- Replace partition-then-check loops over results with `collect_all` or `partition_results`.
