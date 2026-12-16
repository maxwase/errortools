//! End-to-end tests for `ExitResult`: run each binary and check its output and exit code.

use snapbox::{cmd::Command, str};

/// `sysexits::ExitCode::Config`.
const CONFIG: i32 = 78;
/// The exit code of a Rust process that panics in `main`.
const PANIC: i32 = 101;

/// 1. Run `exit_code`, which returns a config error through `ExitResult`.
/// 2. Expect exit code 78 and the `OneLine` chain after `Error: `.
#[test]
fn exit_code() {
    Command::new(snapbox::cmd::cargo_bin!("exit_code"))
        .env("LANG", "C.UTF-8")
        .assert()
        .code(CONFIG)
        .stderr_eq(str![[r#"
Error: failed to read config: file missing

"#]]);
}

/// 1. Run `exit_unwrap`, which calls `unwrap` on an `ExitResult` error.
/// 2. Expect exit code 101 and the `unwrap` panic message on stderr.
#[test]
fn exit_unwrap() {
    let assert = Command::new(snapbox::cmd::cargo_bin!("exit_unwrap"))
        .env("LANG", "C.UTF-8")
        .assert()
        .code(PANIC);

    let stderr = String::from_utf8_lossy(&assert.get_output().stderr);
    assert!(
        stderr.contains("called `Result::unwrap()` on an `Err` value"),
        "stderr: {stderr}"
    );
}

/// 1. Run `exit_log_drop`, which logs an `ExitError` with `{:?}`, drops it, then prints `continued`.
/// 2. Expect exit code 78, the logged chain on stderr, and empty stdout.
#[test]
fn exit_log_drop() {
    Command::new(snapbox::cmd::cargo_bin!("exit_log_drop"))
        .env("LANG", "C.UTF-8")
        .assert()
        .code(CONFIG)
        .stderr_eq(str![[r#"
failed to read config: file missing

"#]])
        .stdout_eq("");
}

/// 1. Run `exit_default`, whose error type has an empty `Exit` impl.
/// 2. Expect exit code 1.
#[test]
fn exit_default() {
    Command::new(snapbox::cmd::cargo_bin!("exit_default"))
        .env("LANG", "C.UTF-8")
        .assert()
        .code(1);
}

/// 1. Run `exit_unrendered_drop`, which drops an unrendered `ExitError` on the main thread, then prints `continued`.
/// 2. Expect exit code 0 and `continued` on stdout.
#[test]
fn exit_unrendered_drop() {
    Command::new(snapbox::cmd::cargo_bin!("exit_unrendered_drop"))
        .env("LANG", "C.UTF-8")
        .assert()
        .code(0)
        .stdout_eq(str![[r#"
continued

"#]]);
}
