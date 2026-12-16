---
name: using-errortools
description: >
  How to use the errortools crate (0.4) to report, tag, aggregate and transport
  Rust errors. Use whenever a task involves returning errors from main
  (including async main), exit codes, attaching a path / ID / attempt to an
  error with context, logging an error chain, collecting failures from a
  batch or a set of tasks, sending an error across a thread, task or channel,
  "did you mean" hints, custom error formats, or upgrading errortools 0.3 code.
  Trigger on: MainResult, MainError, ExitResult, Exit, ResultExt,
  .context(, .with_context(, .with_path(, .located(, WithContext,
  WithPath, Located, ErrorExt, one_line(), chain(), pretty(), formatted(),
  ManyErrors, collect_all, partition_results, Format trait,
  OneLine, Chain, Pretty, Json, Tree, Joined, Auto, Suggest, Suggestion,
  WithSuggestion, Then, sources() -- even
  when only one is mentioned. See structured-error-handling for designing the
  error types themselves.
---

# using-errortools

The runtime surface of `errortools` 0.4. Error type design (`#[source]` vs `#[from]`, message wording) is in `structured-error-handling`. Everything named here is exported from the crate root unless a module path is shown.

Values carry no strategy. The strategy is a type picked where the error is printed: `MainResult<T, E, F>`, `error.formatted::<F>()`, or `Formatted<T, F>`.

| Need | Reach for |
|---|---|
| Report an error from `main` | `MainResult<T, E, F = OneLine>` |
| Report and exit with a chosen code | `exit::{Exit, ExitResult}` |
| Attach a path, ID or attempt to an error | `.context(c)?` / `.with_context(\|\| c)?` / `.with_path(p)?` (`ResultExt`) producing `WithContext<C, E>` / `WithPath<P, E>` |
| Print a chain where you cannot return it | `ErrorExt`: `.one_line()`, `.chain()`, `.pretty()`, `.formatted::<F>()` |
| Move an error across a thread, task or channel | the typed error if it is `Send + 'static`; else `Arc<E>` or `serde_error::Error::new(&e)` |
| Report every failure of a batch | `ManyErrors<E, L = !>`, `collect_all` / `partition_results` (`ResultIteratorExt`) |
| Show a recovery hint | `Suggest` + `MainResult<T, E, WithSuggestion>` |
| House format | a tuple of strategies, or `impl Format<E>` |

| Detail | File |
|---|---|
| Strategies, tuples, `Then`, separators, custom `Format`, `Formatted` | `references/formatting.md` |
| `WithContext` nesting, paths, `Located`, choosing context types | `references/with-context.md` |
| `ManyErrors` building, groups, render shapes, custom shapes | `references/many-errors.md` |
| `Suggest` hints | `references/suggestions.md` |
| 0.3 code that no longer compiles | `references/upgrading-to-0.4.md` |

## `main` returns `MainResult`

`fn main() -> Result<(), E>` prints the error with `Debug`. `MainResult` prints it through a format strategy instead and exits with code 1. `?` converts any error `S` with `E: From<S>` in one hop, so `main` needs no `map_err` for errors the application error has a `#[from]` for.

```rust
use errortools::{MainResult, ResultExt, WithPath};
use std::{fs, io};

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("Failed to load config")]
    Config(#[from] WithPath<&'static str, io::Error>),
}

fn main() -> MainResult<(), Error> {
    let path = "missing.toml";
    let _config = fs::read_to_string(path).with_path(path)?;
    Ok(())
}
```

```text
Error: Failed to load config: missing.toml: No such file or directory (os error 2)
```

- The first parameter is the success type, as in `Result`: `MainResult<ExitCode, Error>`.
- The third picks the strategy for the whole program: `MainResult<(), Error, Chain>` prints the indented ladder, `MainResult<(), Error, Pretty>` the std `Report` layout. No call site changes.
- Async works with any runtime: `#[tokio::main] async fn main() -> MainResult<(), Error>`.
- Keep `exit` and `panic!` out of business logic. Return `Result` up to `main` so destructors run and there is one place that reports.

### Exit codes: `ExitResult`

`MainResult` always exits with 1. For other codes, implement `exit::Exit` on the error and return `exit::ExitResult<T, E, F = OneLine>`. The default `exit_code` is 1, so only variants with a special code need an arm. The crate ships no code constants; `sysexits` has them.

```rust
use errortools::exit::{Exit, ExitResult};

impl Exit for Error {
    fn exit_code(&self) -> u8 {
        match self {
            Self::Config(_) => 78, // EX_CONFIG
        }
    }
}

fn main() -> ExitResult<(), Error> {
    // ...
    Ok(())
}
```

The process exits when the rendered `ExitError` is dropped on the main thread. Do not log an `ExitError` with `{:?}` yourself; log `e.inner()`.

## Attaching context: `.context(..)?`

A path, record ID or attempt number that callers will not `match` on belongs in a `WithContext`, not in a new variant. `ResultExt` adds to every `Result<T, E: Error>`:

| Call | Produces | Use when |
|---|---|---|
| `.context(c)` | `WithContext<C, E>` | `c` is cheap (`&str`, a number, a copied ID) |
| `.with_context(\|\| c)` | `WithContext<C, E>` | building `c` allocates; it runs only on failure |
| `.with_path(p)` | `WithPath<P, E>` | the context is a `Path`/`PathBuf`, which has no `Display` |
| `.located()` | `Located<E>` | tag the caller's `file:line:column` |

`C` is any `Display`. `WithContext`'s `Display` is the context only and its `source()` is the wrapped error, so the context is its own level in every rendering: `one_line()` prints `"<context>: <error>"` and `chain()` puts the error one rung below.

```rust
#[derive(Debug, thiserror::Error)]
enum Error {
    // One operation yields this pair type: #[from], so `?` is enough.
    #[error("Failed to open input")]
    Open(#[from] WithPath<PathBuf, io::Error>),
    // A second operation with the same pair type: name the variant.
    #[error("Failed to open output")]
    OpenOutput(#[source] WithPath<PathBuf, io::Error>),
}

let i = File::open(input).with_path(input.to_owned())?;
let o = File::open(output).with_path(output.to_owned()).map_err(Error::OpenOutput)?;
```

```text
Failed to open input: in.txt: No such file or directory (os error 2)
```

`with_path` takes any `P: AsRef<Path>`, so a borrowed `&Path` works when the error does not outlive it. Nesting and the choice of context type are in `references/with-context.md`.

## Logging where you cannot return

Inside a retry loop or an event handler the error cannot propagate. Render it with `ErrorExt` (implemented for every `Error`, including `dyn Error`) instead of walking `source()` by hand, and only there: an error that can be returned should be.

```rust
use errortools::ErrorExt;

if let Err(e) = do_thing() {
    tracing::error!("do_thing failed: {}", e.one_line()); // a: b: c
    eprintln!("{}", e.chain());                           // indented ladder
}
```

These borrow the error, so it stays usable afterwards. `ErrorExt` also has `find_source::<T>()` for inspecting a chain; it needs a sized `'static` error (not `dyn Error` behind a borrow).

## Crossing a thread, task or channel

When the error type is already `Send + 'static`, send it as is and keep the types. For a cheap `Clone` of a typed error, wrap it in `Arc<E>`. When the error is not `Send`, not `Clone`, or not `'static`, take an owned copy with the `serde-error` crate: `serde_error::Error::new(&error)` captures the message of every level. The copy is `Clone + Send + Sync + 'static`, implements `Serialize` and `Deserialize`, and is itself an `Error` whose `source()` returns the next captured level, so it renders like the original and fits a `#[source]` field.

```rust
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("Worker failed")]
    Worker(#[source] serde_error::Error),
    #[error("Failed to join worker")]
    Join(#[source] tokio::task::JoinError),
}

let worker = tokio::spawn(async { "x".parse::<u32>().map_err(|e| serde_error::Error::new(&JobError(e))) });
worker.await.map_err(Error::Join)?.map_err(Error::Worker)?;
```

```text
Error: Worker failed: Failed to parse job: invalid digit found in string
```

The copy keeps text only, so the receiver cannot `match` on variants.

## Batches: `ManyErrors`

Do not stop at the first failure of independent items and do not skip failures. `collect_all` (`ResultIteratorExt`) consumes an iterator of `Result`s and returns every `Ok` value or every error. Tag each item with `context` first, so the leaves say which item failed.

```rust
use errortools::{ErrorExt, ManyErrors, ResultExt, ResultIteratorExt, Tree, WithContext};

#[derive(Debug, thiserror::Error)]
enum Error {
    // No #[source]: an aggregate has no single cause. Render it in the message.
    #[error("Deploy failed:\n{}", .0.formatted::<Tree>())]
    Deploy(ManyErrors<WithContext<&'static str, DeployError>>),
}

fn deploy_all(hosts: &[&'static str]) -> Result<Vec<u32>, Error> {
    hosts
        .iter()
        .map(|&h| deploy(h).context(h))
        .collect_all()
        .map_err(Error::Deploy)
}
```

```text
Deploy failed:
2 errors:
├─ i-0b2: Failed to upload artifact: disk full
└─ i-0c3: Connection refused
```

`partition_results()` returns `(oks, errors)` when the successes are kept either way. Shapes (`Tree`, `List`, `Bullets`, `Joined`), groups and building by hand are in `references/many-errors.md`.

## Choosing a format

| Output | Strategy |
|---|---|
| CLI default, structured logs | `OneLine`: `a: b: c`, one greppable line |
| Interactive terminal, deep chains | `Chain` (`Chain<Ascii>` without box glyphs, `Chain<Auto>` to pick by terminal) |
| Same layout as std `Report::pretty(true)` | `Pretty` |
| Error plus hint | `WithSuggestion<F = OneLine, S = NewLine>` |
| Aggregate | `Tree` multi-line, `Joined` single line (also its `Display`) |
| House style | a tuple such as `(Chain, Then<NewLine, Suggestion>)`, or `impl Format<E>` |

Define a house format once as a `type` alias and name it in `MainResult` and `formatted::<F>()`, so the style changes in one place.

## Pitfalls

- Printing a source inside its parent's message (`#[error("Read failed: {0}")]` with `#[source]`) prints it twice under every strategy.
- `{e}` on any error prints the top message only. On a `WithContext` that is the context alone. Use `.one_line()` or `.chain()` when the chain is wanted.
- `ManyErrors::source()` is `None`. Behind `dyn Error` or as a `#[source]`, a chain renderer shows only its one-line `Joined` summary, never the multi-line `Tree`. Embed it in the variant message as above when a terminal should see the tree.
- `ColonSpace` and friends are separators (`Sep`), not error strategies. `OneLine<SemicolonSpace>` joins levels with `"; "`.
- An unsupported strategy and value pair fails where the error is formatted, with a message such as "`Y` has no suggestion to render". Fix the strategy or add the missing impl; do not reach for `to_string()` workarounds.
