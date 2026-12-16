# Upgrading from errortools 0.4 to 0.5

Read this when code written for 0.4 fails to compile, or when asked to bump the dependency. Bump `errortools = "0.5"` (needs Rust 1.100), fix the compile errors with the tables, then apply the simplifications below.

The model change: values no longer carry a strategy. Wrappers lost their `F` parameters, and the strategy is picked where the error is printed (`MainResult<T, E, F>`, `formatted::<F>()`, `Formatted<T, F>`).

## Names

| 0.4 | 0.5 |
|---|---|
| the 0.4 extension trait with `one_line()` / `chain()` / `formatted()` | `use errortools::ErrorExt` (same `one_line`, `chain`, `formatted`; adds `pretty`, `root_cause`, `find_source`, `contains`) |
| the 0.4 borrowed wrapper type returned by those methods, in a signature | `impl Display + '_`, or own the value with `Formatted<E, F>` |
| `e.suggestion()` | `e.formatted::<Suggestion>()` |
| `MainResult<E>`, `MainResult<E, F, T>` | `MainResult<(), E>`, `MainResult<T, E, F>` (success type first) |
| `MainResultWithSuggestion<E>` | `MainResult<(), E, WithSuggestion>` |
| `WithSuggestion<F, Sep>` | `WithSuggestion<F, S>` (unchanged shape) |
| `ResultExt::context(c)` | `.with_context(c)` |
| `ResultExt::with_context(\|\| c)` (closure) | `.with_context_lazy(\|\| c)` |
| `ResultExt::context(path)` into `WithPath` | `.with_path(path)` |
| `WithContext<C, E, F>` | `WithContext<C, E>` |
| `WithPath<C, E>` (= `WithContext<C, E, PathColon>`) | `WithPath<P, E>` (= `WithContext<DisplayPath<P>, E>`) |
| `w.with_format::<F>()`, the pair strategies (`PathColon` and friends), `ErrorField`, `ContextPath` | removed; pick the layout at the print site |
| the `Lit` char-literal separator, `ColonChar` | `impl Sep for X { const SEP: &'static str = "->"; }` |
| `Connectors`, `TreeConnectors` | `Glyphs` returning a `&'static GlyphSet` |
| `Tree<G, false>` (no header) | removed; the header is always written |
| `ManyErrors<C, E, GC, F, GF>` | `ManyErrors<E, L = !>` with leaves `WithContext<C, E>` |
| the 0.4 no-context alias for `ManyErrors` | `ManyErrors<E>` |
| `push(c, e)` | `push(WithContext::new(c, e))` |
| `push_error(e)` | `push(e)` |
| `push_result(c, r)` | `check(r.with_context(c))` |
| `push_some(c, opt)` | `if let Some(e) = opt { errors.push(WithContext::new(c, e)) }` |
| `ManyErrors::collect_results(pairs)` | `iter.map(\|(c, r)\| r.with_context(c)).collect_all()` (`ResultIteratorExt`) |
| `.err()` | `(!errors.is_empty()).then_some(errors)` or `into_result(())` |
| `a + b`, `a += (c, r)` | removed; push into one aggregate, `a.push_group(label, b)`, or `a.check(r.with_context(c))` |
| `map_err(f)`, `map_context(f)` | `map(f)`, `map_labels(f)` |
| the 0.4 method that switched leaf and label strategies | removed; pick the shape at the print site |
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
- `List` and `Bullets` nest by three spaces, not four.
- `OneLine` escapes line breaks inside messages as `\n`.

## Simplifications to apply while there

- `.map_err(|e| WithPath::new(path, e))` becomes `.with_path(path)`, with `?` alone when the target variant is `#[from]`.
- Remove explicit pair-format annotations (a third `WithContext` type argument) and `type annotations needed` workarounds; nothing is inferred any more.
- Replace hand-rolled `match` loops that pick an exit code with `impl Exit`.
- Replace partition-then-check loops over results with `collect_all` or `partition_results`.
