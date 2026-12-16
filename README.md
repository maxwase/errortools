# errortools

[![crates](https://img.shields.io/crates/v/errortools?style=for-the-badge)](https://crates.io/crates/errortools)
[![doc](https://img.shields.io/docsrs/errortools?style=for-the-badge)](https://docs.rs/errortools/latest/)

Render Rust error chains well, with no runtime configuration. You pick the layout with a type: `OneLine`, `Chain`, `Pretty`, `Json`, or a strategy of your own. The crate gives you the pieces to build good chains too: `WithContext` and `WithPath` to attach context, `ManyErrors` to collect every failure, and `MainResult` and `ExitResult` to print the chain from `main`.

Returning `Result` from `main` prints the error's `Debug` output:

<!-- output: std-main -->
```text
Error: Config(WithContext { context: "config/server.toml", error: Os { code: 2, kind: NotFound, message: "No such file or directory" } })
```

With errortools, `main` prints the whole chain instead:

<!-- output: errortools-main -->
```text
Error: cannot load config: config/server.toml: No such file or directory (os error 2)
```

The code blocks below are the [`examples/`](https://github.com/maxwase/errortools/tree/master/examples) programs. A test runs each one and checks that it prints exactly what this file shows.

## CLI: print the chain from `main`

A command-line tool wants a readable error and a meaningful exit code. Return `ExitResult` from `main`, pick the layout with the third type parameter, and implement `Exit` for your error. The crate defines no exit code constants; this example takes them from the `sysexits` crate. `with_path` attaches the file path to the I/O error, and `?` converts it into `CliError` through `#[from]`.

```toml
[dependencies]
errortools = "0.5"
sysexits = "0.13"
thiserror = "2"
```

<!-- example: cli -->
```rust
use std::{fs, io, path::Path};

use errortools::{
    Auto, Chain, ResultExt, WithPath,
    exit::{Exit, ExitResult},
};

#[derive(Debug, thiserror::Error)]
enum CliError {
    #[error("cannot load config")]
    Config(#[from] WithPath<&'static Path, io::Error>),
}

impl Exit for CliError {
    fn exit_code(&self) -> u8 {
        match self {
            Self::Config(_) => sysexits::ExitCode::Config.into(),
        }
    }
}

fn main() -> ExitResult<(), CliError, Chain<Auto>> {
    let path = Path::new("config/server.toml");
    let config = fs::read_to_string(path).with_path(path)?;
    println!("{config}");
    Ok(())
}
```

`cargo run --example cli` prints this to stderr and exits with code 78:

<!-- output: cli -->
```text
Error: cannot load config
└─ config/server.toml
   └─ No such file or directory (os error 2)
```

`Chain<Auto>` uses box-drawing glyphs when stderr supports Unicode, and ASCII glyphs (`` `- ``) otherwise. `Auto` reads the environment once per process. Use `Chain` (Unicode) or `Chain<Ascii>` to fix the glyphs.

Without exit codes, use `MainResult<T, E, F>`: it prints the same way and exits with code 1. `ExitError` exits the process when it is dropped on the main thread after it was rendered. To log an `ExitError` and keep running, log `error.inner()` instead.

`E` must implement `Error`, and std's `Box<dyn Error>` does not, so `MainResult<(), Box<dyn Error + Send + Sync>>` does not compile. Use a typed error, or return `MainResult<(), Detached>` and convert the box with `.map_err(|e| e.detach())?`.

The layout is fixed by the type. To choose it at runtime (for example with a `--json` flag), render with `formatted::<F>()` yourself and return `ExitCode`.

## Library: a typed error enum with paths

A library returns a typed error so that callers can match on it. Wrap each source in `WithPath` (or `WithContext`) and lift it into your enum with `#[from]`. Every level of the chain then has one job: your variant says what failed, the path says where, and the source says why.

```toml
[dependencies]
errortools = "0.5"
thiserror = "2"
```

<!-- example: library -->
```rust
use std::{
    fs, io,
    num::ParseIntError,
    path::{Path, PathBuf},
};

use errortools::{ErrorExt, ResultExt, WithPath};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read config")]
    Read(#[from] WithPath<PathBuf, io::Error>),
    #[error("invalid port")]
    Port(#[from] WithPath<PathBuf, ParseIntError>),
}

pub fn read_port(path: &Path) -> Result<u16, ConfigError> {
    let text = fs::read_to_string(path).with_path(path.to_owned())?;
    parse_port(path, &text)
}

pub fn parse_port(path: &Path, text: &str) -> Result<u16, ConfigError> {
    let port = text.trim().parse().with_path(path.to_owned())?;
    Ok(port)
}

fn main() {
    let path = Path::new("config/port");

    if let Err(error) = read_port(path) {
        println!("{}", error.one_line());
        if let Some(io_error) = error.find_source::<io::Error>() {
            println!("io error kind: {:?}", io_error.kind());
        }
    }

    if let Err(error) = parse_port(path, "80800") {
        println!("{}", error.chain());
    }
}
```

<!-- output: library -->
```text
cannot read config: config/port: No such file or directory (os error 2)
io error kind: NotFound
invalid port
└─ config/port
   └─ number too large to fit in target type
```

`WithContext` displays only its context and returns the wrapped error from `source()`, so each message appears once and every strategy sees each level. `find_source` and `contains` search the chain by type, and `root_cause` returns the last error in it.

## Service: collect every error, then log it

A service that validates input should report every problem at once, not only the first one. `ManyErrors` collects errors, nests them in labelled groups, and renders the whole tree. `check` records the error of a `Result` and returns the `Ok` value as an `Option`. `push_group` skips a group with no errors, so valid records leave no trace.

```toml
[dependencies]
errortools = { version = "0.5", features = ["json"] }
thiserror = "2"
```

<!-- example: service -->
```rust
use std::{
    net::{AddrParseError, IpAddr},
    num::ParseIntError,
};

use errortools::{ErrorExt, Json, ManyErrors, ResultExt, Tree, WithContext};

#[derive(Debug, thiserror::Error)]
enum Problem {
    #[error("must not be empty")]
    Empty,
    #[error("not an IP address")]
    Address(#[source] AddrParseError),
    #[error("not a port")]
    Port(#[source] ParseIntError),
}

type FieldError = WithContext<&'static str, Problem>;

struct HostRecord {
    name: &'static str,
    address: &'static str,
    port: &'static str,
}

const HOSTS: [HostRecord; 3] = [
    HostRecord {
        name: "web-1",
        address: "10.0.0.5",
        port: "8080",
    },
    HostRecord {
        name: "web-2",
        address: "10.0.0.300",
        port: "80a",
    },
    HostRecord {
        name: "",
        address: "10.0.1.7",
        port: "70000",
    },
];

fn validate(host: &HostRecord) -> ManyErrors<FieldError, String> {
    let mut errors = ManyErrors::default();

    if host.name.is_empty() {
        errors.push(WithContext::new("name", Problem::Empty));
    }
    errors.check(
        host.address
            .parse::<IpAddr>()
            .map_err(Problem::Address)
            .with_context("address"),
    );
    errors.check(
        host.port
            .parse::<u16>()
            .map_err(Problem::Port)
            .with_context("port"),
    );

    errors
}

fn main() {
    let mut errors = ManyErrors::default();
    for (index, host) in HOSTS.iter().enumerate() {
        errors.push_group(format!("host {index}"), validate(host));
    }

    println!("{}", errors.formatted::<Tree>());
    println!();
    println!("{}", errors.one_line());
    println!();
    for error in errors.leaves() {
        println!("{}", error.formatted::<Json>());
    }
}
```

<!-- output: service -->
```text
4 errors:
├─ host 1 (2 errors):
│  ├─ address: not an IP address: invalid IP address syntax
│  └─ port: not a port: invalid digit found in string
└─ host 2 (2 errors):
   ├─ name: must not be empty
   └─ port: not a port: number too large to fit in target type

4 errors: host 1 (2 errors: address: not an IP address: invalid IP address syntax; port: not a port: invalid digit found in string); host 2 (2 errors: name: must not be empty; port: not a port: number too large to fit in target type)

{"error":"address","error.sources":["not an IP address","invalid IP address syntax"]}
{"error":"port","error.sources":["not a port","invalid digit found in string"]}
{"error":"name","error.sources":["must not be empty"]}
{"error":"port","error.sources":["not a port","number too large to fit in target type"]}
```

`ManyErrors` has four layouts: `Tree`, `List` (numbered), `Bullets`, and `Joined`. Its `Display` is the `Joined` line, so `one_line()` and `{errors}` both give one line: line breaks in messages are escaped, other control characters are not. For structured logs, `Json` writes one error chain as one line of JSON. `Json` on a `ManyErrors` (alone or as a source) writes one message, its `Joined` line, so loop over `leaves()` as above, or over `nodes()` to keep the group labels. `collect_all` and `partition_results` collect an iterator of `Result`s into a `ManyErrors`.

The `ManyErrors` layouts do not print `Suggest` hints, and `ManyErrors` does not implement `Suggest`. To show hints, render the tree, then the hint of each leaf that has one:

```rust,ignore
eprintln!("Error: {}", errors.formatted::<Tree>());
for leaf in errors.leaves() {
    let hint = leaf.formatted::<Suggestion>().to_string();
    if !hint.is_empty() {
        eprintln!("help: {hint}");
    }
}
```

### Logging with `tracing`

`tracing` records error chains itself when you pass the error as a `&dyn Error` field. The `tracing-subscriber` text and JSON formatters then write the message and its sources. `Json` uses the same keys, `error` and `error.sources`. One difference: for an error with no source, `Json` writes `"error.sources":[]`, and `tracing` leaves the key out.

```rust,ignore
use std::error::Error;

use errortools::ErrorExt;

// Structured: the subscriber writes the message and every source.
tracing::warn!(error = &error as &dyn Error, "validation failed");

// Plain text: the whole chain in one string field.
tracing::warn!(error = %error.one_line(), "validation failed");
```

Pick one of the two per field. Both at once print the chain twice.

## Custom strategies

A strategy is a type that implements `Format<T>`. You rarely need to write one from scratch: implement `Sep` to change the separator of `OneLine`, or implement `Glyphs` to change the glyphs of `Chain` and `Tree`.

<!-- example: custom_strategy -->
```rust
use core::{error::Error, fmt};

use errortools::{Chain, ErrorExt, Format, GlyphSet, Glyphs, OneLine, Sep, walk};

/// Writes ` -> ` between messages.
struct Arrow;

impl Sep for Arrow {
    const SEP: &'static str = " -> ";
}

/// Draws the chain with `+` and `-`.
struct Plus;

impl Glyphs for Plus {
    fn get() -> &'static GlyphSet {
        &GlyphSet {
            branch: "+- ",
            last: "+- ",
            pipe: "|  ",
            gap: "   ",
        }
    }
}

/// Writes one numbered message per line.
struct Numbered;

impl<E: Error + ?Sized> Format<E> for Numbered {
    fn fmt(error: &E, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, message) in walk(&error).enumerate() {
            if index > 0 {
                f.write_str("\n")?;
            }
            write!(f, "{}. {message}", index + 1)?;
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
#[error("cannot start server")]
struct StartError(#[source] BindError);

#[derive(Debug, thiserror::Error)]
#[error("cannot bind 0.0.0.0:8080")]
struct BindError(#[source] std::io::Error);

fn main() {
    let error = StartError(BindError(std::io::Error::other("address in use")));

    println!("{}", error.formatted::<OneLine<Arrow>>());
    println!();
    println!("{}", error.formatted::<Chain<Plus>>());
    println!();
    println!("{}", error.formatted::<Numbered>());
}
```

<!-- output: custom_strategy -->
```text
cannot start server -> cannot bind 0.0.0.0:8080 -> address in use

cannot start server
+- cannot bind 0.0.0.0:8080
   +- address in use

1. cannot start server
2. cannot bind 0.0.0.0:8080
3. address in use
```

Strategies compose. A tuple of 2 to 6 strategies writes each one in turn, and `Then<S, R>` writes the separator `S` only when `R` writes something. `WithSuggestion` is `(OneLine, Then<NewLine, Suggestion>)`: the chain, then the hint from your `Suggest` impl on a new line, if there is one.

## Strategies

| Strategy | Formats | Output |
|---|---|---|
| `OneLine<S = ColonSpace>` | any error | `top: mid: root` on one line |
| `Chain<G = Unicode>` | any error | an indented ladder, one message per line |
| `Pretty` | any error | the layout of std `Report::pretty(true)` |
| `Json` | any error | `{"error":"top","error.sources":["mid","root"]}`. A `ManyErrors` renders as one message, its `Joined` line; loop over `leaves()` or `nodes()` for one line per leaf. |
| `Suggestion` | `E: Suggest` | the hint only. The `ManyErrors` layouts do not print hints. |
| `Tree<G = Unicode>`, `List`, `Bullets`, `Joined` | `ManyErrors` | a header with the error count, then every leaf |

Render with `error.one_line()`, `error.chain()`, `error.pretty()` or `error.formatted::<F>()` from `ErrorExt`. These borrow the error and work on `dyn Error` too. `Formatted<T, F>` owns the value instead. Every renderer ignores formatter flags such as width and fill.

## Works with anyhow, eyre and miette

Their report types deref to `dyn Error` (miette: `dyn Diagnostic`), so the `ErrorExt` methods that work on `dyn Error` work through a deref: `one_line`, `chain`, `pretty`, `formatted`, `detach` and `serialize_chain`.

```rust,ignore
eprintln!("{}", (*report).one_line());
```

`root_cause`, `find_source` and `contains` need a sized error, so they do not work on `dyn Error`. Walk the chain with `sources` instead:

```rust,ignore
let root = errortools::sources(&*report).last();
let io_error = errortools::sources(&*report).find_map(|e| e.downcast_ref::<io::Error>());
```

The explicit `*` matters for `chain()`: `anyhow::Error` and `eyre::Report` have an inherent `chain()` method that returns an iterator. With the `miette7` feature, `WithContext` and `ManyErrors` implement `miette::Diagnostic`.

`anyhow::Context` and the context traits of eyre and snafu also have a `with_context` method. With one of them and `ResultExt` both in scope, `result.with_context(c)` fails with E0034 at the call site. Importing either trait as `_` does not help. Call the method as a function instead:

```rust,ignore
let config = ResultExt::with_context(fs::read(path), "reading the config")?;
```

## Compared to std `Report`

std has an unstable `std::error::Report`. errortools matches its output on stable Rust:

- `OneLine` writes exactly what `Report` writes: `top: mid: root`. The one difference: `OneLine` escapes line breaks inside messages as `\n` and `\r`, so the output always stays on one line.
- `Pretty` writes exactly what `Report::pretty(true)` writes, byte for byte.

## Guarantees

Every strategy in the crate follows these rules, and the test suite checks them:

1. An error's `Display` writes only its own message. The one exception is `ManyErrors`, whose `Display` is the one-line summary of all its errors.
2. `source()` returns the next error. No wrapper skips a level: `WithContext::source()` returns the wrapped error. `ManyErrors::source()` returns `None`.
3. `OneLine` escapes `\n` and `\r` inside messages, so a message never breaks the line. A separator that you pick, such as `OneLine<NewLine>`, is written as is.
4. `Pretty` output is byte-identical to std `Report::pretty(true)`.
5. No data loss: every message in the chain, every collected error and every non-empty group label appears in the output of every strategy.
6. A `ManyErrors` header says `1 error` or `N errors`, where N counts every error in every group. `len()` returns the same N. An empty `ManyErrors` renders `no errors`.
7. Empty groups never render and never count.
8. In multi-line layouts, the continuation lines of a multi-line message line up under its first character, and no line ends in whitespace. `Pretty` follows std instead.
9. Every strategy ignores formatter flags (width, precision, fill).
10. `Auto` reads the environment once per process. Nothing else reads it.

The crate never writes ANSI escape codes.

## Features

| Feature | Default | Adds |
|---|---|---|
| `std` | yes | `MainResult`, `MainError`, `WithSuggestion`, `exit`, `with_path`, `WithPath`, `DisplayPath`, `Auto`. Implies `alloc`. |
| `alloc` | via `std` | `ManyErrors` and its layouts, `ResultIteratorExt`, `Detached`, `detach`, `erase`. |
| `serde` | no | `ErrorExt::serialize_chain`. |
| `json` | no | The `Json` strategy. Implies `serde` and `alloc`. |
| `miette7` | no | `miette::Diagnostic` for `WithContext` and `ManyErrors`. Implies `std`. |

With no features, the crate is `no_std` and keeps the chain strategies (`OneLine`, `Chain`, `Pretty`, `Suggestion`), `ErrorExt`, `WithContext`, `ResultExt` and `Suggest`. The `ManyErrors` strategies (`Tree`, `List`, `Bullets`, `Joined`) need `alloc`.

The minimum supported Rust version is 1.100.

## Upgrading from 0.4

0.5 is a rewrite. [CHANGELOG.md](CHANGELOG.md) has a table that maps every 0.4 item to its replacement, and lists the changes that compile but print something different.

## Skills

This repo is also a Claude Code plugin marketplace: add it with `maxwase/errortools`. It has four skills for Rust error handling:

| Name | Description |
|---|---|
| `rust-error-handling` | Routes to the other error-handling skills depending on the task. |
| `structured-error-handling` | Designing error types and source chains, `#[source]` vs `#[from]`, `map_err` conventions. |
| `using-errortools` | Using `MainResult`, `ErrorExt`, `WithContext`, `ManyErrors` and custom strategies. |
| `migrating-from-unstructured` | Moving from `anyhow` or scattered `unwrap`/`expect`/`Box<dyn Error>` to structured error types and `MainResult`. |

## Development

Run coverage with `cargo +nightly-2026-12-15 llvm-cov --workspace --all-features --doctests --fail-under-lines 90 --summary-only`. After removing a test target, run `cargo llvm-cov clean` (without `--workspace`) first, because stale test binaries in `target/llvm-cov-target` are otherwise included.
