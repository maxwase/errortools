# Aggregating failures: `ManyErrors`

Read this when building an aggregate by hand, grouping failures, picking a render shape, or writing a custom shape. The default pattern (`collect_all` plus a variant that renders the tree) is in `SKILL.md`. Needs the `alloc` feature.

`ManyErrors<E, L = !>` is a list of nodes: a `Node::Leaf(E)` is one error, a `Node::Group(L, ManyErrors<E, L>)` is a label over a nested aggregate. The default `L = !` means "no groups". Leaves carry no context of their own: when each failure needs a tag, make the leaf type a `WithContext<C, E>` (or `WithPath<P, E>`). The aggregate carries no strategy; the print site picks the shape.

## Building

| Call | Effect |
|---|---|
| `iter.collect_all::<B>()` (`ResultIteratorExt`) | `Result<B, ManyErrors<E>>`: every `Ok` value, or every error; consumes all input |
| `iter.partition_results::<B>()` | `(B, ManyErrors<E>)`: keep the successes and the failures |
| `errors.into_iter().collect::<ManyErrors<_>>()`, `extend` | from plain errors |
| `ManyErrors::new()` / `default()` | empty; `new` is for `L = !`, `default` for any `L` |
| `push(e)` | append one leaf |
| `check(result)` | `Some(ok)`, or push the error and return `None` |
| `push_group(label, sub)` | nest an aggregate under a label; an empty `sub` never renders or counts |
| `push_node(node)` | append a `Node` |
| `into_result(ok)` | `Ok(ok)` when empty, else `Err(self)` |
| `is_empty()`, `len()` | `len` counts leaves recursively through groups |
| `map(f)`, `map_labels(f)` | convert every leaf error or group label |
| `map(\|e\| serde_error::Error::new(&e))` | owned `Clone + Send + Sync + 'static` leaves from the `serde-error` crate, for sending across threads; `map_labels(\|l\| l.to_string())` owns the labels |

```rust
use errortools::{ManyErrors, ResultExt, ResultIteratorExt, WithContext};

fn check_ports(ports: &[&'static str]) -> Result<Vec<u16>, Error> {
    ports
        .iter()
        .map(|&p| p.parse::<u16>().context(p))
        .collect_all()
        .map_err(Error::Ports)
}
// Error::Ports(ManyErrors<WithContext<&'static str, ParseIntError>>)
```

Grouping:

```rust
let mut east = ManyErrors::default();
east.push(WithContext::new("i-0b2", DeployError::Upload(io::Error::other("disk full"))));
east.push(WithContext::new("i-0c3", DeployError::Refused));

let mut all: ManyErrors<WithContext<&str, DeployError>, &str> = ManyErrors::default();
all.push_group("us-east-1", east);
all.push(WithContext::new("eu-west-1", DeployError::Refused));
```

Group labels are any `L: Display`. For `Path` contexts use `WithPath<PathBuf, E>` leaves; labels still need `Display`, so use `&str`, `String` or `DisplayPath<PathBuf>` for `L`.

## Rendering

Render through `formatted::<Shape>()` (`ErrorExt`) or `Formatted<_, Shape>`. Every leaf prints its whole chain joined by `": "`. For `all` above:

`all.formatted::<Tree>()` (`Tree<Ascii>` for ASCII glyphs):

```text
3 errors:
├─ us-east-1 (2 errors):
│  ├─ i-0b2: Failed to upload artifact: disk full
│  └─ i-0c3: Connection refused
└─ eu-west-1: Connection refused
```

`all.formatted::<List>()` (`Bullets` is a `•` outline that indents top rows by 2 and nests children by 2):

```text
3 errors:
1. us-east-1 (2 errors):
   1. i-0b2: Failed to upload artifact: disk full
   2. i-0c3: Connection refused
2. eu-west-1: Connection refused
```

`all.formatted::<Joined>()`, which is also `{all}` (`Display`):

```text
3 errors: us-east-1 (2 errors: i-0b2: Failed to upload artifact: disk full; i-0c3: Connection refused); eu-west-1: Connection refused
```

The header counts leaves, not top-level nodes. An empty aggregate renders `no errors`. Multi-line messages stay aligned under the leaf text in `Tree`, `List` and `Bullets`; `Joined` escapes them.

## Where the deep rendering is lost

`ManyErrors` implements `Error` (when `E: Error`, `L: Display + Debug`) with `source()` always `None`, since siblings have no single cause. Consequences:

- Through `dyn Error`, a generic `E: Error`, or as a `#[source]` of another error, only its `Display` (the `Joined` line) is visible.
- So do not mark the field `#[source]` or `#[from]` when the tree is wanted. Render it in the variant message: `#[error("Deploy failed:\n{}", .0.formatted::<Tree>())]` for terminals, `#[error("Bad ports: {0}")]` for one-line logs.
- To nest one aggregate inside another, use `push_group`, not a source chain.

## Serialization

With the `serde` feature, `ManyErrors<E, L>` implements `Serialize` and `Deserialize` when `E` and `L` do: a sequence of nodes, each `{"leaf": e}` or `{"group": [label, nodes]}`. Use it to send the structure over the wire. For std errors that are not serde types, map the leaves first with `map(|e| serde_error::Error::new(&e))` or `map(|e| e.to_string())`. For log lines, use `Json` or `serialize_chain` instead: they render any chain as messages. TOML needs a struct around the collection; URL-encoded forms cannot hold it.

## Children

`nodes()` (and iterating `&errors`) yields `&Node<E, L>`; `leaves()` yields every `&E` depth-first. Match `Node::Leaf(e)` and `Node::Group(label, sub)`. Each leaf is an `Error`, so `e.one_line()` works.

## Custom shapes

Implement `Format<ManyErrors<E, L>>` on a unit type and render through `errors.formatted::<Shape>()`. Build it from `len()`, `nodes()` and `leaves()`.

```rust
use core::{error::Error, fmt};
use errortools::{ErrorExt, Format, ManyErrors};

struct Arrows;

impl<E: Error + 'static, L> Format<ManyErrors<E, L>> for Arrows {
    fn fmt(errors: &ManyErrors<E, L>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if errors.is_empty() {
            return f.write_str("no errors");
        }
        write!(f, "{} ->", errors.len())?;
        for (i, leaf) in errors.leaves().enumerate() {
            let sep = if i == 0 { " " } else { "; " };
            write!(f, "{sep}{}", leaf.one_line())?;
        }
        Ok(())
    }
}
// all.formatted::<Arrows>(): "3 -> i-0b2: Failed to upload artifact: disk full; i-0c3: Connection refused; eu-west-1: Connection refused"
```

To restyle only group labels, give `L` a `Display` newtype.
