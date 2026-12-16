//! Keeps README.md and `examples/` in sync: runs each example and compares its code and output with the README blocks after `<!-- example: NAME -->` and `<!-- output: NAME -->`.
#![cfg(all(feature = "std", unix))]

use std::{fs, io, path::Path, process::Command};

use errortools::{MainError, ResultExt, WithPath};
use snapbox::assert_data_eq;

const README: &str = include_str!("../README.md");

/// Exit code of a successful run.
const SUCCESS: i32 = 0;

/// The output stream an example writes to.
#[derive(Clone, Copy, Debug)]
enum Stream {
    Stdout,
    Stderr,
}

/// Returns the lines of the first fenced block after `marker`, each ending in `\n`.
fn fenced_block_after(marker: &str) -> String {
    let mut lines = README.lines().skip_while(|line| *line != marker).skip(1);

    let fence = lines
        .next()
        .unwrap_or_else(|| panic!("no `{marker}` in README.md"));
    assert!(
        fence.starts_with("```"),
        "`{marker}` is not followed by a fence"
    );

    lines
        .take_while(|line| !line.starts_with("```"))
        .map(|line| format!("{line}\n"))
        .collect()
}

/// Returns the source of `examples/{name}.rs` without its leading `//!` header and the blank line after it.
fn example_body(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(format!("{name}.rs"));
    let source = fs::read_to_string(&path).unwrap();

    source
        .lines()
        .skip_while(|line| line.starts_with("//!"))
        .skip_while(|line| line.is_empty())
        .map(|line| format!("{line}\n"))
        .collect()
}

/// Runs `examples/{name}.rs` with its output piped.
///
/// `Auto` selects Unicode glyphs when stderr is piped, whatever the environment says. The locale and terminal variables are still pinned, so that a change to `Auto`'s detection shows up as a failure here, not as output that depends on the machine.
fn run_example(name: &str) -> std::process::Output {
    Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--all-features", "--example", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("LANG", "C.UTF-8")
        .env("TERM", "xterm-256color")
        .env_remove("LC_ALL")
        .env_remove("LC_CTYPE")
        .env_remove("CI")
        .env_remove("WT_SESSION")
        .env_remove("TERM_PROGRAM")
        .env_remove("ConEmuTask")
        .output()
        .unwrap()
}

/// 1. For each example, compare the README code block after `<!-- example: NAME -->` with the example source.
/// 2. Run the example.
/// 3. Expect the exit code from the test case.
/// 4. Expect the README block after `<!-- output: NAME -->` on the example's stream, and nothing on the other stream.
#[test]
fn readme_matches_examples() {
    struct TestCase {
        name: &'static str,
        stream: Stream,
        code: i32,
    }

    let test_cases = [
        TestCase {
            name: "cli",
            stream: Stream::Stderr,
            // `sysexits::ExitCode::Config`.
            code: 78,
        },
        TestCase {
            name: "library",
            stream: Stream::Stdout,
            code: SUCCESS,
        },
        TestCase {
            name: "service",
            stream: Stream::Stdout,
            code: SUCCESS,
        },
        TestCase {
            name: "custom_strategy",
            stream: Stream::Stdout,
            code: SUCCESS,
        },
    ];

    for test_case in test_cases {
        let name = test_case.name;
        println!("Test case: {name}");

        let code_block = fenced_block_after(&format!("<!-- example: {name} -->"));
        assert_eq!(code_block, example_body(name), "Test case: {name}");

        let output = run_example(name);
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();

        assert_eq!(
            output.status.code(),
            Some(test_case.code),
            "Test case: {name}\nstderr:\n{stderr}"
        );

        let (shown, silent) = match test_case.stream {
            Stream::Stdout => (stdout, stderr),
            Stream::Stderr => (stderr, stdout),
        };
        let expected = fenced_block_after(&format!("<!-- output: {name} -->"));
        assert_eq!(shown, expected, "Test case: {name}");
        assert_data_eq!(shown, expected);
        assert!(
            silent.is_empty(),
            "Test case: {name}\nunexpected output on the other stream:\n{silent}"
        );
    }
}

/// The error that the README intro prints, the same as `CliError` in `examples/cli.rs`.
#[derive(Debug, thiserror::Error)]
enum CliError {
    #[error("cannot load config")]
    Config(#[from] WithPath<&'static Path, io::Error>),
}

/// 1. Read the missing `config/server.toml` and wrap the I/O error in `CliError`, as `examples/cli.rs` does.
/// 2. Render it as std renders an error returned from `main`: `Error: ` and the error's `Debug`.
/// 3. Expect the README block after `<!-- output: std-main -->`.
/// 4. Render it as `MainResult` does: `Error: ` and the `Debug` of `MainError`, which writes the `OneLine` chain.
/// 5. Expect the README block after `<!-- output: errortools-main -->`.
#[test]
fn readme_intro_matches_main_output() {
    let path = Path::new("config/server.toml");
    let error = CliError::from(
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
            .with_path(path)
            .unwrap_err(),
    );

    let std_main = format!("Error: {error:?}\n");
    assert_eq!(std_main, fenced_block_after("<!-- output: std-main -->"));

    let errortools_main = format!("Error: {:?}\n", MainError::<_>::new(error));
    assert_eq!(
        errortools_main,
        fenced_block_after("<!-- output: errortools-main -->")
    );
}
