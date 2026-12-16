# Formatting strategies

Read this when the built-in `OneLine` / `Chain` output is not what the task needs, or when a format type fails to compile.

A strategy is a type that implements `Format<T>`; it is named as a type parameter at the print site and never instantiated. Values carry no strategy. `Format<T>` puts no bound on `T`: each strategy declares what it needs (`OneLine`, `Chain` and `Pretty` need `T: Error`, `Suggestion` needs `T: Suggest`, `Tree` needs a `ManyErrors`). Formatter flags (width, fill, precision) are ignored by every strategy.

The examples use this error:

```rust
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("Failed to load config")]
    Config(#[source] ConfigError),   // ConfigError::Read(#[source] io::Error)
    #[error("Network down")]
    Network,
}
// impl Suggest for Error: Config => "Copy config.example.toml to config.toml"
```

## Built-in strategies

| Strategy | Output |
|---|---|
| `OneLine<S = ColonSpace>` | `Failed to load config: Failed to read file: disk full`; line breaks inside messages are escaped as `\n` |
| `Chain<G = Unicode>` | one source per line under `└─ `; `Chain<Ascii>` uses `` `- ``, `Chain<Auto>` picks by terminal |
| `Pretty` | byte-identical to std `Report::pretty(true)` (`Caused by:` block) |
| `Json` (feature `json`) | one JSON line: `{"error":"top","error.sources":["mid","root"]}` |
| `Suggestion` | the top-level error's hint only (see `suggestions.md`) |
| `AsDisplay` | the value's own `Display` |
| `Tree`, `List`, `Bullets`, `Joined` | `ManyErrors` shapes (see `many-errors.md`) |
| `Sep` types, `Empty`, `Then<S, R>` | separators, below |

```rust
use errortools::{Ascii, Chain, ErrorExt};

println!("{}", e.formatted::<Chain<Ascii>>());
```

```text
Failed to load config
`- Failed to read file
   `- disk full
```

`Chain` and `Tree` take their glyphs from a `Glyphs` impl, which returns a `&'static GlyphSet` with `branch`, `last`, `pipe` and `gap` strings. `Unicode`, `Ascii` and `Auto` implement it. Implement it on a unit type for other glyphs.

## Composing with tuples

A tuple of two to six strategies is a strategy: each element writes in order against the same value, and the tuple implements `Format<T>` exactly when every element does. Separators are strategies that ignore the value:

| Separator | Writes |
|---|---|
| `NewLine`, `Space`, `ColonSpace`, `SemicolonSpace` | `"\n"`, `" "`, `": "`, `"; "` |
| your own `impl Sep for X { const SEP: &'static str = " -> "; }` | any fixed string |
| `Empty` | nothing |
| `Then<S, R>` | `S` then `R`, but nothing at all when `R` writes nothing |

A `Sep` type also sets how `OneLine<S>` joins levels: `OneLine<SemicolonSpace>` prints `a; b; c`.

```rust
use errortools::{Chain, ErrorExt, NewLine, OneLine, Sep, Space, Suggestion, Then};

struct Bang;
impl Sep for Bang {
    const SEP: &'static str = "!";
}

type Report = (Chain, Then<NewLine, Suggestion>);
type Tagged = (Bang, Space, OneLine);

println!("{}", e.formatted::<Report>());
println!("{}", e.formatted::<Tagged>());
```

```text
Failed to load config
└─ Failed to read file
   └─ disk full
Copy config.example.toml to config.toml
! Failed to load config: Failed to read file: disk full
```

Put an optional trailing part behind `Then`. Tuple elements write unconditionally, so `(OneLine, NewLine, Suggestion)` renders `Error::Network` (no hint) as `"Network down\n"`, while `(OneLine, Then<NewLine, Suggestion>)` renders `"Network down"`. That second tuple is the alias `WithSuggestion<F = OneLine, S = NewLine>`.

## Custom `Format` impl

Write an impl when a tuple cannot express the layout. Walk the chain with `sources(&error)`, which yields the error and then each `source()`.

```rust
use core::{error::Error, fmt};
use errortools::{ErrorExt, Format, sources};

struct Arrow;

impl<E: Error + 'static> Format<E> for Arrow {
    fn fmt(error: &E, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, e) in sources(error).enumerate() {
            if i > 0 {
                f.write_str(" -> ")?;
            }
            write!(f, "{e}")?;
        }
        Ok(())
    }
}

// fn main() -> MainResult<(), Error, Arrow>
println!("{}", e.formatted::<Arrow>());
```

```text
Failed to load config -> Failed to read file -> disk full
```

`sources` takes `&(dyn Error + 'static)`, so the impl needs `E: 'static`. Do not write a `Format<&T>` forwarder; the borrowing helpers need only `Format<T>`.

## Wrappers

| Type | Holds | Comes from |
|---|---|---|
| `impl Display + Debug` (borrowed) | `&E` | `e.one_line()`, `e.chain()`, `e.pretty()`, `e.formatted::<F>()` (`ErrorExt`) |
| `Formatted<T, F = OneLine>` | `T` | `Formatted::<_, F>::new(value)`; `.inner()`, `.into_inner()` |
| `MainError<E, F = OneLine>` | `E` | `?` inside `fn main() -> MainResult<T, E, F>`; `.inner()`, `.into_inner()` |
| `exit::ExitError<E, F = OneLine>` | `E` and its exit code | `?` inside `fn main() -> ExitResult<T, E, F>` |

Use the borrowing helpers by default. Use `Formatted` when the rendered value has to own the value, for example to return `impl Display` from a function or to store it, or to format a non-error such as a `Suggest` type. It implements `Display` only when `F: Format<T>`, so a wrong pair is a compile error at the `{}` site, not at construction.

`MainResult<T, E, F>` is `Result<T, MainError<E, F>>`. `MainError` renders `E` through `F` for `Debug`, which is why the runtime's `Debug` print of a failed `main` shows the formatted chain. Its `From<S> where E: From<S>` impl is what lets `?` convert in one hop. Since it is generic over every source error, `MainError` cannot implement `Error` itself; it is a return type for `main`, not a value to nest in other errors.
