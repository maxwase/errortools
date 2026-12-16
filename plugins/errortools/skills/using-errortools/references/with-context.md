# Attaching context: `WithContext`

Read this for nesting context layers, paths, source locations, or picking a context type. The basic pattern is in `SKILL.md`; the design rule (context vs variant) is in `structured-error-handling`.

`WithContext<C, E>` has public fields `context` and `error`. Its `Display` writes only the context (`C: Display`), and `source()` returns `&self.error`. It carries no strategy: the print site decides, so `one_line()` gives `"<context>: <error>"` and `chain()` gives the context with the error one rung below. `ResultExt` adds to every `Result<T, E: Error>`:

```rust
fn with_context<C: Display>(self, context: C) -> Result<T, WithContext<C, E>>;
fn with_context_lazy<C: Display>(self, f: impl FnOnce() -> C) -> Result<T, WithContext<C, E>>;
fn with_path<P: AsRef<Path>>(self, path: P) -> Result<T, WithPath<P, E>>; // std
fn located(self) -> Result<T, Located<E>>;
```

Outside a `Result`, build one with `WithContext::new(context, error)`.

| Alias | Is | Context renders as |
|---|---|---|
| `WithPath<P, E>` (std) | `WithContext<DisplayPath<P>, E>` | `Path::display` |
| `Located<E>` | `WithContext<&'static Location<'static>, E>` | `file:line:column` of the `.located()` call |

`ResultExt` is sealed and implemented only for `Result`. It also has `erase()` (to `Arc<dyn Error + Send + Sync>`, for tests and prototypes), and `unwrap_chain()` / `expect_chain(msg)`, which panic with the whole chain on one line instead of the `Debug` dump.

## Fitting the target type

The context type is fixed by the call, so there is nothing to infer. Two compile errors still come up:

- `the trait From<WithContext<&str, io::Error>> is not implemented for Error`: the variant holds the pair as `#[source]`, not `#[from]`, or holds a different `C` (for example `String` vs `&'static str`). Add `.map_err(Error::Variant)`, change it to `#[from]`, or make the context type match the field.
- Two `#[from]` variants with the same pair type do not compile (conflicting `From` impls). Keep one `#[from]` and give the other `#[source]` plus `.map_err(Error::Variant)`.

## As the whole error type

When a function has one failure and the only thing to add is the offending value, an alias is enough:

```rust
use core::num::TryFromIntError;
use errortools::{ErrorExt, ResultExt, WithContext};

type IdError = WithContext<u32, TryFromIntError>;

fn narrow(value: u32) -> Result<u16, IdError> {
    u16::try_from(value).with_context(value)
}
// narrow(70_000).unwrap_err().one_line(): "70000: number too large to fit in target type"
```

Note that `{e}` on that error prints only `70000`. Render it with `.one_line()` or through `MainResult`.

## Nesting layers

Layers nest and read outside-in. Apply the innermost context first:

```rust
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("Failed to create file")]
    Create(#[source] WithPath<PathBuf, WithContext<usize, io::Error>>),
}

return Err(e).with_context(attempt).with_path(path.to_owned()).map_err(Error::Create);
```

```text
Failed to create file: no/such/dir/foo.txt: 3: No such file or directory (os error 2)
```

A bare number in a chain is hard to read. If the reader would not know what `3` means, give the context a `Display` newtype (`Attempt(3)` printing `attempt 3`) or make it a named field of a real variant.

## Changing how it renders

There is no per-pair format. The context is a normal chain level, so change the layout at the print site: `OneLine<SemicolonSpace>` joins every level with `"; "`, `Chain` puts each level on its own line, and a custom `Format<E>` (see `formatting.md`) can walk `sources()` any way it likes. To change only how the context itself reads, change its `Display`, for example with a newtype.

`WithContext` forwards `Suggest` to the wrapped error, so a hint survives the wrap.
