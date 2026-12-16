//! End-to-end tests for `MainResult`: run each binary and check its stderr and exit code.

use snapbox::{cmd::Command, str};

/// Exit code of `main` returning `Err`.
const FAILURE: i32 = 1;

/// 1. Run `main_one_line`, which fails to read a missing `app.toml`.
/// 2. Expect exit code 1 and the `OneLine` chain after `Error: `.
#[test]
fn main_one_line() {
    Command::new(snapbox::cmd::cargo_bin!("main_one_line"))
        .env("LANG", "C.UTF-8")
        .assert()
        .code(FAILURE)
        .stderr_eq(str![[r#"
Error: cannot load config: app.toml: No such file or directory (os error 2)

"#]]);
}

/// 1. Run `main_chain`, which returns a two-level error rendered with `Chain`.
/// 2. Expect exit code 1 and the `Chain` ladder after `Error: `.
#[test]
fn main_chain() {
    Command::new(snapbox::cmd::cargo_bin!("main_chain"))
        .env("LANG", "C.UTF-8")
        .assert()
        .code(FAILURE)
        .stderr_eq(str![[r#"
Error: cannot start server
└─ bind 0.0.0.0:8080
   └─ address in use

"#]]);
}

/// 1. Run `main_suggestion`, which returns an error with a hint rendered with `WithSuggestion`.
/// 2. Expect exit code 1, the error after `Error: `, and the hint on the next line.
#[test]
fn main_suggestion() {
    Command::new(snapbox::cmd::cargo_bin!("main_suggestion"))
        .env("LANG", "C.UTF-8")
        .assert()
        .code(FAILURE)
        .stderr_eq(str![[r#"
Error: port 8080 is in use
help: pass --port to pick another port

"#]]);
}

/// 1. Run `main_tree`, which returns a `ManyErrors` with one group rendered with `Tree`.
/// 2. Expect exit code 1 and the `Tree` after `Error: `.
#[test]
fn main_tree() {
    Command::new(snapbox::cmd::cargo_bin!("main_tree"))
        .env("LANG", "C.UTF-8")
        .assert()
        .code(FAILURE)
        .stderr_eq(str![[r#"
Error: 3 errors:
├─ us-east-1 (2 errors):
│  ├─ i-0a1: timed out
│  └─ i-0b2: refused
└─ eu-west-1: quota

"#]]);
}
