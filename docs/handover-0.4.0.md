# Handover: errortools 0.4.0 rewrite

Last updated 2026-12-16. Written for coding agents who pick up the release.

## 1. TL;DR

- This release is a full rewrite of errortools with no backward compatibility. It ships as **0.4.0**, measured against the published **0.3.1** (branch `master`, tag `v0.3.1`).
- An earlier 0.4.0 was prepared on branch `v0.4` (PR #7, closed as superseded) and never published. The rewrite is built on top of it, but all docs and the upgrade guide measure from 0.3.1, not from that unshipped 0.4.
- The release branch is `v0.5` (the name is historical; `Cargo.toml` says `version = "0.4.0"`). It is pushed to `origin/v0.5`, with PR #9 to `master`.
- Code, tests, docs, CHANGELOG, upgrade guide and plugin skills are done and reviewed. Local results: all-features 170, alloc 121, alloc+serde 125, core-only 72 tests passing; coverage about 96.7% lines with doctests.
- CI triggers only on pull requests and pushes to `master`, so its first run on `v0.5` is PR #9. Check every job there and fix whatever it finds.
- The miette integration was moved out of this release. Branch `miette` = `v0.5` plus one restore commit (`ba42511`, feature `miette7`); `v0.5` is merged into it to keep it current.
- Left to do: get CI green on PR #9, owner calls on the open items in section 5, merge to `master`, tag `v0.4.0`, publish. The tonic integration (PR #8, closed) is not ported.

## 2. Current state

### Branches

| Branch | Holds | Status |
|---|---|---|
| `master` | 0.3.1, the published version (tag `v0.3.1`) | Main branch. PR target. |
| `v0.4` | The unshipped 0.4.0 (PR #7): tuple strategies, `Lit`, `FormattedRef`, `MainError`, `ResultExt`, `Detached`, `ErrorSet`. 14 commits over `master`. | PR #7 closed as superseded by #9; branch kept. Local `v0.4` is 3 commits ahead of `origin/v0.4` (`3c4647b`, `0d185e2`, `15ae2b1`); all three are in `v0.5`. |
| `v0.5` | The rewrite, released as 0.4.0. Branched from `v0.4` at `15ae2b1`, 75 commits on top (89 over `master`), counting this handover. | Pushed. PR #9 to `master`. Release branch. |
| `miette` | `v0.5` plus `ba42511` "feat: restore the miette integration (feature miette7)". Its diff is the exact inverse of `e932e5f`. | Pushed. Kept up to date by merging `v0.5` into it (no force push). |
| `tonic-workspace` (remote only) | Cargo workspace plus `errortools-tonic` 0.1.0 (errors to `tonic::Status` and back), built on an early `v0.4` commit (`55a22a2`). | PR #8 closed; branch kept. Not ported to the rewrite. |
| `error-handling-skill`, `many-errors`, `many-errors-add` | Old feature branches (PRs #1, #5, #6). | Merged into `master`. Safe to delete. |
| `add-suggestion`, `add-with-context` (remote only) | Old feature branches (PRs #4, #3). | Merged into `master`. |
| `if-not-empty` (remote only) | `IfNonEmpty` experiment at version 0.1.0. | Never merged. Stale. |

Tags: `v0.1.0`, `v0.2.0`, `v0.3.0`, `v0.3.1`. There is no `v0.4.0` tag yet.

### Version and toolchain

- `Cargo.toml`: `version = "0.4.0"`, `edition = "2024"`, `rust-version = "1.100"`. `plugins/errortools/.claude-plugin/plugin.json` is also `0.4.0`.
- [rust-toolchain.toml](../rust-toolchain.toml) pins `channel = "1.100"`. The machine's `stable` is older (1.96). Never pass `+stable`.
- `nightly-2026-12-15` is used for three things only: `cargo public-api`, the docs.rs docs build (`--cfg docsrs`) and coverage.
- `cargo-public-api` is pinned to 0.53.0. It has no `--toolchain` flag, so run it as `cargo +nightly-2026-12-15 public-api`.
- `cargo-llvm-cov` 0.8.7 in CI. `cargo-insta` 1.48 locally.

### Feature flags

| Feature | Default | Adds |
|---|---|---|
| `std` | yes | `MainResult`, `MainError`, `WithSuggestion`, `exit`, `with_path`, `WithPath`, `DisplayPath`, `Auto`. Implies `alloc`. |
| `alloc` | via `std` | `ManyErrors` and its layouts, `ResultIteratorExt`, `erase`. |
| `serde` | no | `ErrorExt::serialize_chain`; `Serialize`/`Deserialize` for `ManyErrors` and `Node` (with `alloc`). Turns on `serde/unstable`; needs serde >= 1.0.230. |
| `json` | no | The `Json` strategy. Implies `serde` and `alloc`. |

With no features the crate is `no_std` and keeps the chain strategies, `ErrorExt`, `WithContext`, `ResultExt` and `Suggest`. Runtime deps: `derive-where`, `thiserror` (no default features), `supports-unicode` (std), optional `serde`/`serde_json`. `sysexits` is a dev-dependency only.

### Public API

```text
errortools
├─ Format<T: ?Sized>, AsDisplay, Formatted<T, F = OneLine>
├─ Sep, ColonSpace, SemicolonSpace, NewLine, Space; Empty; Then<S, R>; tuples (A, B) .. (A, .., F)
├─ sources(&(dyn Error + 'static)), walk(&(dyn Error + 'a))   iterators: Clone + FusedIterator
├─ ErrorExt (blanket on E: Error + ?Sized): one_line, chain, pretty, formatted, find_source, serialize_chain (serde)
├─ strategies: OneLine<S: Sep = ColonSpace>, Chain<G: Glyphs = Unicode>, Pretty, Json (json), Suggestion
├─ Glyphs, GlyphSet, Unicode, Ascii, Auto (std)
├─ WithContext<C, E>, WithPath<P, E> (std), DisplayPath<P> (std), Located<E>
├─ ResultExt (sealed): context, with_context, with_path (std), located, erase (alloc), unwrap_chain, expect_chain
├─ Suggest
├─ ManyErrors<E, L = !>, Node<E, L>; Tree<G = Unicode>, List, Bullets, Joined          (alloc)
├─ Serialize, Deserialize for ManyErrors, Node                                         (serde)
├─ ResultIteratorExt (sealed): collect_all, partition_results                          (alloc)
├─ MainResult<T, E, F = OneLine>, MainError<E, F>, WithSuggestion<F = OneLine, S = NewLine>   (std)
└─ exit::{Exit, ExitResult<T, E, F = OneLine>, ExitError<E, F>}                        (std)
```

[public-api.txt](../public-api.txt) is the checked-in snapshot. CI fails if it drifts.

For comparison, 0.3.1 (`git show master:src/lib.rs`) exported `Format<E>`, `AsDisplay`, `chain`, `FormatError`, `Formatted`, `OneLine`, `Chain<C>`, `Connectors`/`TreeConnectors`, `Add` plus the `separator` module, `MainResult<E, F, T>`, `MainResultWithSuggestion`, `DisplaySwapDebug`, public `indent`, `with_context`, `many_errors` and `path_display` modules, `Suggest`/`Suggestion`, and `ManyErrors<C, E, GC, F, GF>` as an enum.

### Tests and how to run them

| Suite | Where | Run |
|---|---|---|
| Unit tests | `#[cfg(test)] mod tests` at the bottom of each `src/` file | `cargo test` |
| Golden snapshots (insta) | [tests/golden.rs](../tests/golden.rs), 82 files in `tests/snapshots/`; fixtures in [tests/common/mod.rs](../tests/common/mod.rs) | Run inside `cargo test`. To review changes: `cargo insta test`, then read every `.snap` against the laws before accepting. CI has no separate insta job; with `CI=true`, insta fails instead of writing. |
| Proptest laws | [tests/laws.rs](../tests/laws.rs) | `cargo test --test laws` |
| trybuild UI | [tests/ui.rs](../tests/ui.rs), `tests/ui/{pass,pass_alloc,fail}` | `cargo test --test ui` with **default features only**. Regenerate `.stderr` with `TRYBUILD=overwrite cargo test --test ui`, then read each file. |
| README check | [tests/readme.rs](../tests/readme.rs) runs each example and compares code and output with the README blocks | `cargo test --test readme` |
| Other integration tests | `tests/{context,ext,many,serde}.rs` | `cargo test` |
| End to end | Package `errortools-e2e` in [tests/e2e](../tests/e2e) (workspace member, `publish = false`): 9 bins (`main_*`, `exit_*`) checked with snapbox for exact stderr and exit code | `cargo test -p errortools-e2e` |

Feature sets to run before any commit:

```sh
cargo test --workspace --all-features                      # 170 passed
cargo test --no-default-features --features alloc          # 121 passed
cargo test --no-default-features --features alloc,serde    # 125 passed
cargo test --no-default-features                           # 72 passed
cargo test --no-default-features --features serde
cargo test -p errortools-e2e
cargo test --test ui
cargo clippy --workspace --all-targets --all-features -- -D warnings   # repeat per feature set
cargo build --target thumbv7em-none-eabihf --no-default-features --features alloc
RUSTDOCFLAGS="--cfg docsrs -D warnings" cargo +nightly-2026-12-15 doc --all-features --no-deps
cargo +nightly-2026-12-15 public-api --simplified --all-features > public-api.txt && git diff --exit-code public-api.txt
```

`cargo test --no-default-features` does not prove `no_std`: dev-dependencies unify features into test builds. The thumbv7em build and `cargo build --lib --no-default-features` are the real proof.

### Coverage

```sh
cargo llvm-cov clean    # no --workspace
cargo +nightly-2026-12-15 llvm-cov --workspace --all-features --doctests --fail-under-lines 90 --summary-only
```

Last result: about 96.7% lines with doctests (96.67% after the owner wave A; the miette removal deleted code and tests together). Gotcha: `cargo llvm-cov clean --workspace` keeps old test binaries in `target/llvm-cov-target`. After a test target is removed, those stale binaries still count and skew the number (one run showed old 0.4 binaries mixed in). Run `cargo llvm-cov clean` without `--workspace` first. `--doctests` needs the nightly.

### CI jobs

[.github/workflows/ci.yml](../.github/workflows/ci.yml) runs on pull requests, pushes to `master`, `workflow_dispatch` and `workflow_call`. It sets `permissions: contents: read`, a `concurrency` group and `RUSTFLAGS=-D warnings`. All jobs run on `ubuntu-24.04-arm`.

| Job | Does |
|---|---|
| `fmt` | `cargo fmt --all --check` on 1.100 |
| `doc` | `cargo doc --all-features --no-deps` with `-D warnings` on 1.100 |
| `docsrs` | the same with `--cfg docsrs` on `nightly-2026-12-15` |
| `check` | clippy and test on `--all-features`, `alloc`, none, `serde`, `alloc,serde` |
| `rust-version` | `cargo check` on 1.100 for four feature sets |
| `no_std` | thumbv7em build for none, `alloc`, `serde`, `alloc,serde` |
| `e2e` | `cargo test -p errortools-e2e` |
| `examples` | runs `cli` (expects exit 78), `library`, `service --features json`, `custom_strategy` (exit 0), stdin closed |
| `trybuild` | `cargo test --test ui` on 1.100, default features |
| `coverage` | the llvm-cov command above, floor 90% lines |
| `public-api` | regenerates `public-api.txt` and fails on a diff |

[.github/workflows/release.yml](../.github/workflows/release.yml) runs on a published GitHub release: it calls CI, checks that the tag matches the `Cargo.toml` version, then runs `cargo publish --locked`.

## 3. Ground research: problems in the previous versions

Before the rewrite, eight parallel reviews of the `v0.4` branch produced a list of 81 problems. The IDs below come from that list. Most also exist in 0.3.1; a few are 0.4-only (A6, C9, C14, A15, `Lit`, `FormattedRef`, `ErrorSet`). The root causes were: strategy type parameters lived on error values (`WithContext<C, E, F>`, `ManyErrors<C, E, GC, F, GF>`), `WithContext::source()` skipped the wrapped error, the API grew by accretion, and no laws or golden tests stopped regressions.

### Rendering bugs (C)

| ID | Problem | Fix |
|---|---|---|
| C1 | Deep `ManyErrors` output only through the concrete type; through `Arc`, `&dyn Error`, `#[source]` or `MainResult` every leaf lost its cause | `Display` for `ManyErrors` is the deep `Joined` line; e2e bin `main_tree` |
| C2, C3 | Header counted direct children; `ErrorCount(1)` printed `1 errors` | Header and `len()` count leaves recursively; `1 error`/`N errors`; law L6 |
| C4 | `OneLine` could print several lines | `OneLine` and `Joined` escape `\n`/`\r` in messages (L3) |
| C5 | Public enum variants and `IterMut` built states the builders forbid (`Many(vec![])` was `Err`) | Opaque `struct ManyErrors(Vec<Node>)`; `push_group` skips empty groups |
| C6 | Trailing whitespace on blank and continuation lines | Internal `lines` writers (`TrimEnd`, `Indented`) and law L8 |
| C7 | Empty message left a dangling `": "` | Kept as `top: : root` on purpose, for byte parity with std `Report` (L3) |
| C8, C9, C10 | Single-child, empty-label and List groups rendered differently per strategy | Shared row layout in `src/many/strategy/rows.rs`; `L = !` default; List aligns by marker width |
| C11, C14 | `Tree<_, HEADER>` half-worked; `Lit` used NUL as a sentinel | `HEADER` and `Lit` removed |
| C12, C13 | Formatter flags ignored silently; `Empty`/`Then` not lawful under flags | L9 documented; one `pub(crate)` helper `compose::isolated` drops flags everywhere |

### API design (A)

| ID | Problem | Fix |
|---|---|---|
| A1 | `WithContext::source()` skipped the wrapped error, so `downcast_ref::<io::Error>()` stopped matching after adding context | `source() = Some(&self.error)` (L2) |
| A2 | `sources()` items could not be downcast | `sources` yields `&(dyn Error + 'static)`, `Clone + FusedIterator`; `walk` for borrowed errors |
| A4, A7, A9 | Strategy generics on values: inference failures (E0282), five type parameters, strategy part of type identity | Strategies live only at print sites; `ManyErrors<E, L = !>`; `ManyErrors::new()` infers |
| A5 | Method names clash with `anyhow::Context` | Decided not to matter (section 4) |
| A6, A14, A19 | Ambiguous `FromIterator` impls; narrow `collect_results`; 22 overload impls | Only `FromIterator<E>`/`Extend<E>`; `check`, `collect_all`, `partition_results`; `Add` impls removed |
| A10 | No exit-code control | Opt-in `exit::{Exit, ExitResult, ExitError}`. Partly closed: std's `Error: ` prefix stays |
| A11 | `Suggest` not forwarded through `WithContext` | Forwarded |
| A13 | `context(c: C)` took exactly `C` | `C: Display`, `P: AsRef<Path>` |
| A15, A16, A29, A30 | `ErrorSet`, storage-form equality, `with_formats`, `DisplaySwapDebug` | Removed or replaced by a single `Vec<Node>` form |
| A21, A23, A24, A25 | `Debug` bound trap, missing `#[must_use]`, `Lit` cap, no `Then` dual | `Formatted: Debug` needs only `F: Format<T>`; `#[must_use]` added; `Sep::SEP: &str`; `Then` plus label handling |
| A27 | No miette `Diagnostic` | Built, then moved to branch `miette` |
| A31, A32, A33 | Parameter order, unsealed `ResultExt` without `E: Error`, uneven derives | `<E, L>`/`<T, F>` order; sealed `ResultExt<T, E: Error>`; uniform derives |
| A17, A18, A22 | Iterator traits, collection basics, name overlaps | Partly closed: `nodes()` is `slice::Iter`, no `clear`/`retain`/`get`; `Suggest::fmt` and `ErrorExt::chain` can still overlap |
| A3, A8, A12 | `Box<dyn Error>` inputs; runtime strategy config; nesting `MainError`s | Out of scope by owner rule |
| A20, A26 | Uniform tree levels; no ASCII Bullets | Deferred |

### Ecosystem, tests, CI, structure, docs

| IDs | Problem | Fix |
|---|---|---|
| Q1 | No story against std `Report` | `Pretty` is byte-identical to `Report::pretty(true)`; README section |
| Q2 | No backtrace or location | `located()` adds `Location`; backtraces wait for `Error::provide` |
| Q3 | No `bail!`/string errors | Out of scope (Error-only inputs) |
| Q4 | Proc-macro runtime deps | Accepted: deps are fine when they shrink our code |
| Q5 | No tracing guidance | README service section |
| T1, T2, T5, T6, T9 | Missing scenario headers, weak asserts, tests of the obvious, brittle `Debug` pins | Test style rules (section 7), exact asserts, `static_assertions` |
| T3, T8 | Headline `main` path untested; no cross-strategy table | e2e package; golden table fixtures x strategies; `tests/readme.rs` |
| T4, T7 | Coverage holes; messy `max_custom.rs` | New suites; file removed |
| I1, I2 | No `rust-version`, no bare-metal no_std check | `rust-version` and `no_std` jobs |
| I3, I4 | CI gaps; docs.rs config | Partly closed: examples, coverage, permissions, concurrency added; no OS matrix, semver or minimal-versions; `tests/**` still not packaged |
| I5 | clippy pedantic | Deferred |
| S1 to S4 | Duplicated header logic, 1253-line module, near-duplicate helpers | Module split into `compose/`, `context/`, `many/`, `strategy/`; shared `rows.rs` |
| D1 to D11 | False README claims, stale skills and manifest version, missing silent changes in the upgrade guide, overclaims | README rewritten around scenarios and checked by a test; skills rewritten; manifest bumped; CHANGELOG lists silent changes |

### Changes that compile but print differently (0.3.1 to 0.4.0)

These were measured by running probe crates on 0.3.1 and on the current code. They are in the CHANGELOG and the upgrade guide, word for word.

- `WithContext`'s `Display` writes only the context. 0.3 wrote `context: error`.
- `WithContext::source()` returns the wrapped error. 0.3 skipped one level. `OneLine` output is unchanged; `Chain` now puts context and wrapped error on separate lines.
- `ManyErrors::len()` and headers count every error in every group. 0.3 counted direct children.
- A lone error now gets a `1 error:` header. 0.3 printed it bare.
- `ManyErrors`'s `Display` (and `errors.chain()`) is the deep `Joined` line. 0.3 printed a shallow summary.
- `Tree` prints each leaf's whole chain joined by `: ` on one row. 0.3 put each source on its own `└─` row.
- `List` nests by three spaces, not four, and aligns continuation lines under the text. `Bullets` is unchanged.
- Empty groups never render and never count. 0.3 printed `label: no errors` and counted it.
- `OneLine` and `Joined` escape line breaks as the two characters `\n` and `\r`.
- `WithSuggestion` writes the separator only when the hint is non-empty. 0.3 printed a trailing newline.

## 4. What was done and why

### Design

- **Strategies are zero-sized types chosen at the print site.** `MainResult<T, E, Chain>`, `error.formatted::<Json>()`, `Formatted<T, F>`. Error values carry no strategy, so types downcast and match the same way whatever the printer.
- **`Format<T>::fmt(value: &T, f)` has no `self`.** Configuration is static through types. No runtime style values, no global hooks. Glyph choice at runtime goes through `Auto`, which reads the environment once per process.
- **Inputs are `E: core::error::Error` only.** No `String`, `&str` or `()` errors. Contexts and labels are any `fmt::Display`. `Box<dyn Error>` is not an input; the docs show `.map_err(Arc::<dyn Error + Send + Sync>::from)` or a wrapper error with a `#[source] Box<..>` field.
- **`WithContext<C, E>`** is a thiserror struct: `Display` is the context, `source()` is the wrapped error. `WithPath<P, E>` and `Located<E>` are aliases.
- **`ManyErrors<E, L = !>`** is an opaque `Vec<Node<E, L>>`. `!` (stable on 1.100) as the default label means "no groups". `len()` counts leaves recursively. Empty groups are dropped on push and on deserialize.
- **`sources` and `walk`.** `sources` yields downcastable `'static` items. `walk` is the non-`'static` twin, made public so custom strategies can walk borrowed and `?Sized` errors.
- **`Json` and `Pretty`.** `Json` writes `{"error":"top","error.sources":[..]}` on one line, matching `tracing`'s keys. `Pretty` copies std `Report::pretty(true)` byte for byte.
- **Exit module.** `ExitError` exits with its code from `Drop`, only after it was rendered, only on the thread named `main`, and never while panicking. The module doc warns that logging it with `{:?}` and dropping it exits the process.
- **`ResultExt` and `ResultIteratorExt` are sealed** and require `E: Error`.
- Every public item has a rustdoc example with checked output. `#![cfg_attr(docsrs, feature(doc_cfg))]` gives docs.rs feature badges.

### Laws

| # | Law |
|---|---|
| L1 | A type's `Display` writes only its own message. Exception: `ManyErrors`, whose `Display` is the `Joined` line. |
| L2 | `source()` returns the next error. No wrapper skips a level. `ManyErrors::source()` is `None`. |
| L3 | `OneLine` output never contains `\n` or `\r` from message text. Without line breaks it equals std `Report`: `a: b: c`. |
| L4 | `Pretty` is byte-identical to std `Report::pretty(true)`. |
| L5 | No data loss: every message, leaf and non-empty label appears in every strategy. |
| L6 | Header says `1 error` or `N errors`, N = recursive leaf count = `len()`. Empty renders `no errors`. |
| L7 | Empty groups never render and never count. |
| L8 | Multi-line strategies align continuation lines under the message text; no line ends in whitespace. |
| L9 | Formatter flags are ignored by every strategy. |
| L10 | `Auto` reads the environment once per process. Nothing else reads it. |

### Owner decisions and reasons

| Decision | Reason |
|---|---|
| No backward compatibility; latest stable Rust (1.100) | Std-quality crate; modern features (`!`, `use<..>`, `fmt::from_fn`) remove code |
| No proc macros in the public API, no `fn run()` wrapper | Pure types; `fn main() -> MainResult<..>` is the entry point |
| Never add `Send`/`Sync` bounds (except `erase`) | Follow std; auto traits propagate |
| Runtime deps are fine when they shrink our code | `derive-where`, `thiserror`, `supports-unicode`, `serde_json`. `indenter` was tried and dropped because it skips the prefix on blank lines |
| Exit codes are opt-in (`exit` module), not in `MainResult` | Most programs only need code 1 |
| No `static-format` crate split; no `Lit`/separator algebra | Past problems came from accretion |
| **2026-12-16:** method names `context(c)` and `with_context(\|\| c)`, like anyhow | The crate replaces anyhow rather than living next to it, so the clash with `anyhow::Context` does not matter, and migration keeps the same call sites |
| **2026-12-16:** `Serialize`/`Deserialize` for `ManyErrors`/`Node` behind `serde`, using `serde/unstable` for the `!` label impls (serde >= 1.0.230) | Collections must travel in any serde format. "Error-only inputs" limits what you build, not what you serialize. `Json` stays for log lines |
| **2026-12-16:** `root_cause` and `contains` removed, `find_source` kept | No API that duplicates `sources`: root is `sources(&e).last()`, contains is `find_source().is_some()`. A downcast walk is not a one-word std call |
| **2026-12-16:** `Detached` (with `detach`, `detach_each`) removed | The `serde-error` crate covers owned, serializable chains; `Arc<E>` covers cheap clones |
| **2026-12-16:** ships as 0.4.0 | The earlier 0.4.0 was never published; users upgrade from 0.3.1 |
| **2026-12-16:** miette moved to its own branch | Out of this release; restore with one commit |
| **2026-12-16:** one iterator in `serialize_chain` instead of `walk(..).skip(1)` | Take the top with `next()` from the same iterator |

## 5. Rulings and open questions

### Rulings made without the owner that are still live

| Ruling | Cost if wrong |
|---|---|
| `rust-toolchain.toml` pins 1.100 | Delete one file |
| R1: `Chain`, `Tree`, `List`, `Bullets` treat `\r\n` as one break and trim trailing whitespace; `Pretty` is exempt from L8 because L4 wins | Goldens for CRLF and blank-line fixtures change |
| R8: no `indenter`; own `strategy::lines` writers | About 100 lines of own code to keep |
| R10: L3 covers message text only; a separator the user picks (`OneLine<NewLine>`) is written as is | One doc line |
| R12: trybuild runs only on default features, because `on_unimplemented` lists vary by feature set | UI cases unrun under `--all-features` |
| R13: in `Tree`/`List`/`Bullets` a leaf is its chain joined by `: `, line breaks kept and aligned; only `Joined` escapes | Tree goldens for multi-line leaves flip |
| `walk` is public | One extra public fn |
| `Json` writes `"error.sources":[]` when there are no sources | Shape change for log consumers |
| Nesting an unlabelled `ManyErrors` into a labelled one uses `map_labels(\|never\| never)`; no `From` impl | One `From` impl later |
| No `Exit` forwarding through `WithContext` | One 3-line impl |
| Hand-written `Deserialize` for `ManyErrors` drops empty groups (keeps L7) | Derive instead |
| `Json` and `serialize_chain` kept next to `Serialize` | Drop one strategy |
| `WithSuggestion` stays std-only (it lives in `main_result.rs`); no_std users spell `(F, Then<NewLine, Suggestion>)` | Discoverability only |
| `Box<dyn Error>` as `MainResult` error is rejected and documented | Users moving off anyhow hit E0277 first |
| `tests/**` stays out of the Cargo `include` | Packagers cannot run tests from the tarball |
| public-api and docs jobs pinned to `nightly-2026-12-15` | Manual bump later |
| `ci.yml` concurrency group kept although `release.yml` calls it | A release run could cancel if someone adds the same group to `release.yml` |
| README sentence about the repo's plugin marketplace stays | One sentence |
| CI hardening deferred: action SHA pinning, OS matrix, semver checks, minimal-versions | Follow-up work |

### Open items

- **`serde/unstable` risk.** Cargo unifies features, so every crate that enables `errortools/serde` also enables `serde/unstable`. Today it only adds the `!` impls and builds on stable. If a future serde puts a `#![feature]` behind `unstable` again (serde before 1.0.230 did), downstream stable builds break. Fallback: replace the `L = !` default with a crate-local uninhabited enum and drop `serde/unstable`.
- **CI's first run is PR #9.** No job had run on GitHub before it, including the new coverage job.
- **`v0.4.0` tag.** Create it at release. The CHANGELOG compare link `v0.3.1...v0.4.0` is broken until then. `release.yml` checks that the tag matches the version.
- **Upgrade guide links 404 until merge.** CHANGELOG and README link to `blob/master/.../upgrading-to-0.4.md` with absolute URLs (relative links break on crates.io). They resolve once `v0.5` is merged into `master`.
- **README "Works with anyhow, eyre and miette" section kept.** It describes deref on miette's `Report` to `dyn Diagnostic`, which needs no errortools feature. Owner may drop the word miette; if so, put the edit in the miette removal commit so the `miette` branch revert stays clean.
- **`find_source` kept.** It needs `Self: Sized + 'static`, so it does not work through `dyn Error` derefs (the README says so and points to `sources(..).find_map(..)`). Owner may still remove it.
- **Tonic integration not ported.** PR #8 targeted the old 0.4 API and is closed; its branch `tonic-workspace` is kept. Porting it to the rewrite is the owner's call.
- **Release gate minors never ruled:** `GlyphSet` has public fields and no `#[non_exhaustive]` (adding a glyph later is breaking); `ExitError` has no `into_inner` and accepts exit code 0; no borrowing `Formatted` for non-error values; no README note that thiserror `#[error("ctx: {0}")]` plus `#[source]` prints the message twice; only `\n`/`\r` are escaped, other control characters pass through (README narrowed its claim).
- **Deferred by plan:** Q2 backtraces (wait for `Error::provide`), A20 per-level tree types, A26 ASCII glyphs for `List`/`Bullets`, I5 clippy pedantic.
- **`release.yml` installs `dtolnay/rust-toolchain@stable`.** `rust-toolchain.toml` should override it to 1.100 when `cargo` runs. Unverified; check on the first publish.
- **On branch `miette` only:** `WithContext` does not forward `diagnostic_source`; `ManyErrors` as a `Diagnostic` prints each leaf twice (Joined header plus `related`), documented and not fixed.

## 6. Learnings

### Process

- **Set up CI and coverage before feature work.** The coverage job came last and has still not run on CI. CI itself never ran on the branch because it triggers only on PRs and `master`.
- **Verify every name the plan proposes next to popular traits.** The plan renamed `.context` to `with_context` to avoid anyhow, but `anyhow::Context` also has `with_context`, so the clash only moved. Compile a probe with the competing trait in scope before freezing a name.
- **Do the foundations task first.** Shared pieces (`Format`, `Glyphs`, fixtures, the flag-isolation helper) must land before parallel tracks start, or every track merges fixes back.
- **Review the API sketch against user personas and the README before coding.** The release gate (a beginner and an expert reviewer) found 12 Major issues that a persona pass on the sketch would have found earlier: hints dropped by collection layouts, `Json` flattening `ManyErrors`, `Box<dyn Error>` in `MainResult`, an upgrade table written against an unpublished version.
- **Give every deferred item an owner.** Queued minors from one review wave were lost before the next; "deferred" with no owner means "dropped".
- **Don't stretch one decision into another.** The earlier "no `Serialize` for `ManyErrors`" came from over-applying "Error-only inputs". That rule is about what you build, not what you serialize. The owner reversed it.
- **Check what an unpublished version means before naming the next one.** The work was planned as 0.5.0 on top of a 0.4.0 that never shipped. The upgrade guide had to be rewritten from 0.3.1 and the version renumbered.
- **Verify numbers a subagent reports.** One report said "163 passed" for both alloc and core-only; the real counts were 121 and 72. Rerun the command yourself before you write a number down.
- **An upgrade guide must spell the old names.** A grep gate for removed names has to exclude the upgrade guide.
- **A brief can name APIs that do not exist** (one asked for `chain::<Pretty>()`; the real spelling is `formatted::<Pretty>()` or `.pretty()`). Implementers should check names against code and list each mismatch.
- **Parallel worktree tracks collide on shared files** (`lib.rs`, `tests/golden.rs`, `tests/laws.rs`, fixtures). Have tracks append new tests at the end of a file and merge often.
- **Keep the optional feature in one isolated commit** (`e932e5f` for miette). The `miette` branch is then a one-command revert.

### Technical

- **zsh does not word-split `$var`** in `for f in $var`. Use `${=var}`, or write the loop in bash.
- **Stale llvm-cov binaries.** `cargo llvm-cov clean --workspace` leaves old test binaries; use `cargo llvm-cov clean`.
- **serde's `unstable` feature builds on stable** now that `!` is stable, but only from serde 1.0.230. Older serde and serde_core 1.0.229 still had `feature(never_type)` behind it.
- **trybuild runs only with default features.** rustc lists every `Format` impl in E0277, so one `.stderr` cannot match all feature sets.
- **`cargo public-api` must run on the pinned nightly** (`cargo +nightly-2026-12-15 public-api`). An unpinned nightly can fail CI with no code change. cargo-public-api 0.53.0 has no `--toolchain` flag.
- **Check what a dependency really does before adopting it.** `indenter` skips the prefix on blank lines, which breaks byte parity with std and the no-trailing-whitespace rule.
- **Dev-dependencies unify features,** so `cargo test --no-default-features` builds a std crate. Prove no_std with a bare-metal target build.
- **The `Sep` blanket impl needs `#[diagnostic::do_not_recommend]`,** or a missing `Format` impl suggests implementing `Sep`.
- **`serde(default-features = false)` matters for no_std:** the default features of `serde`/`serde_json` pull in std.
- **`ExitError` exits from `Drop`.** Guard with `thread::panicking()`, or an `unwrap()` that panics exits with the error's code instead of 101.
- **`#[must_use]` on a method returning a `#[must_use]` type** triggers clippy `double_must_use`.
- **`cargo run --example` in CI** needs stdin closed (`</dev/null`) for examples that could read it.
- **Insta with `CI=true`** fails on a changed snapshot instead of writing a `.snap.new`.
- One clippy run on `alloc` failed once and passed on three reruns. The cause is unknown; rerun before you chase it.

## 7. How to continue

### Next steps

1. Watch every CI job on PR #9, coverage included, and fix failures in separate commits.
2. Get owner calls on the open items in section 5: `serde/unstable`, the README miette wording, `find_source`, porting the tonic integration, the unruled gate minors.
3. Keep `miette` current by merging `v0.5` into it after each change (force pushes are off limits). Its restore commit `ba42511` must stay the exact inverse of `e932e5f`. Its release (for example as an additive 0.4.x feature) is the owner's call.
4. Merge to `master`. Confirm the `blob/master` links resolve.
5. Tag `v0.4.0` and publish a GitHub release; `release.yml` runs CI and `cargo publish --locked`.
6. Decide whether to port the tonic integration (closed PR #8). Delete the merged feature branches if the owner agrees.

### Conventions a contributor must follow

- **Test headers:** each test has a `///` header that states the scenario as flat steps, numbered (`/// 1. Build X`) when there is more than one. Imperative, active voice. Never explain why, never tell history, no em dashes.
- **Table tests:** near-identical cases go in one test as a `[TestCase; N]` array (not `vec![]`) of a `TestCase` struct with a `name` field. Loop with `for test_case in test_cases` and put `"Test case: {}", test_case.name` on every assertion.
- **Constants:** repeated literals become named consts at the top of the file or test. A literal used once stays inline.
- **No tests of the obvious** (trivial getters, const values) and no tests of a dependency's own behavior. Assert exact output, not `contains`.
- Unit tests go in `#[cfg(test)] mod tests` at the end of each file; integration tests in `tests/`.
- **Doc comments** state what the code does. No backstory, no justification.
- **Markdown** is not hard-wrapped: one paragraph or list item per line.
- **Code:** iterators over indexing, no `unwrap`/`expect` outside tests and doc examples, no sentinel defaults, converters take ownership. Run `cargo fmt` and clippy with `-D warnings` before each commit.
- **Snapshots:** never accept a snapshot without reading it against the laws.
- **Public API changes:** regenerate `public-api.txt` with the pinned command in the same commit, and update CHANGELOG, README, the upgrade guide and the skills together.
- **Commits:** one commit per logical change, conventional-commit style (`feat:`, `fix:`, `docs:`, `refactor!:` for breaking).

### Reference material

| What | Where |
|---|---|
| Changelog, silent changes, full 0.3 to 0.4 upgrade table | [CHANGELOG.md](../CHANGELOG.md) |
| Upgrade guide with simplifications | [plugins/errortools/skills/using-errortools/references/upgrading-to-0.4.md](../plugins/errortools/skills/using-errortools/references/upgrading-to-0.4.md) |
| Scenarios (CLI, library, service, custom strategy), guarantees, features | [README.md](../README.md), checked by [tests/readme.rs](../tests/readme.rs) against [examples/](../examples) |
| Crate overview and per-item docs | [src/lib.rs](../src/lib.rs) and rustdoc |
| Plugin skills | [plugins/errortools/skills/](../plugins/errortools/skills) |
| Public API snapshot | [public-api.txt](../public-api.txt) |
| CI and release | [.github/workflows/ci.yml](../.github/workflows/ci.yml), [.github/workflows/release.yml](../.github/workflows/release.yml) |
| The 0.3.1 code | `git show master:<path>`, for example `git show master:src/lib.rs` |
| The unshipped 0.4 code | `git show v0.4:<path>` |
