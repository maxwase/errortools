//! The context layer: `WithContext`, `WithPath`, `Located`, `ResultExt` and `Suggest`.

use std::{
    cell::Cell,
    error::Error,
    fmt, io,
    panic::{self, Location},
};

use errortools::{ErrorExt, Formatted, ResultExt, Suggest, Suggestion, WithContext};

/// Message of the `io::Error` used across tests.
const DISK_FULL: &str = "disk full";

/// Returns `Err` with an `io::Error` whose message is [`DISK_FULL`].
fn disk_full() -> Result<(), io::Error> {
    Err(io::Error::other(DISK_FULL))
}

/// An error with a fixed hint.
#[derive(Debug, thiserror::Error)]
#[error("missing .env")]
struct MissingEnv;

impl Suggest for MissingEnv {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("copy .env.example to .env")
    }
}

/// Wrap a `disk full` `io::Error` in the context `"reading"` and expect it to display as `"reading"`.
#[test]
fn display_is_context_only() {
    let error = disk_full().with_context("reading").unwrap_err();

    assert_eq!(error.to_string(), "reading");
}

/// 1. Wrap a `NotFound` `io::Error` in a context.
/// 2. Expect `source()` to be the wrapped `io::Error` itself.
/// 3. Expect `find_source::<io::Error>()` to return kind `NotFound`.
#[test]
fn source_is_wrapped_error_and_downcasts() {
    let error = WithContext::new("opening", io::Error::from(io::ErrorKind::NotFound));

    let source = error.source().unwrap();
    let found = error.find_source::<io::Error>().unwrap();

    assert!(core::ptr::addr_eq(source, &error.error));
    assert_eq!(found.kind(), io::ErrorKind::NotFound);
}

/// 1. Read `no/such` and attach the path with `with_path`.
/// 2. Expect `one_line` to start with `"no/such: "`.
#[cfg(feature = "std")]
#[test]
fn one_line_through_context() {
    use std::fs;

    let error = fs::read("no/such").with_path("no/such").unwrap_err();

    assert!(error.one_line().to_string().starts_with("no/such: "));
}

/// 1. Define `ConfigError` with a `Load` variant that adds a level and a transparent `Parse` variant.
/// 2. Load `cfg/a.toml` and expect `{e}` to be `"cannot load config"`.
/// 3. Expect its `one_line` to start with `"cannot load config: cfg/a.toml: "`.
/// 4. Parse `"x"` with path `cfg/b.toml` and expect its `one_line` to start with `"cfg/b.toml: "`.
#[cfg(feature = "std")]
#[test]
fn thiserror_from_and_transparent() {
    use std::{fs, path::PathBuf};

    use errortools::WithPath;

    #[derive(Debug, thiserror::Error)]
    enum ConfigError {
        #[error("cannot load config")]
        Load(#[from] WithPath<PathBuf, io::Error>),
        #[error(transparent)]
        Parse(#[from] WithPath<PathBuf, std::num::ParseIntError>),
    }

    fn load(path: PathBuf) -> Result<Vec<u8>, ConfigError> {
        Ok(fs::read(&path).with_path(path)?)
    }

    fn parse(path: PathBuf) -> Result<u8, ConfigError> {
        Ok("x".parse::<u8>().with_path(path)?)
    }

    let load_error = load("cfg/a.toml".into()).unwrap_err();
    let parse_error = parse("cfg/b.toml".into()).unwrap_err();

    assert_eq!(load_error.to_string(), "cannot load config");
    assert!(
        load_error
            .one_line()
            .to_string()
            .starts_with("cannot load config: cfg/a.toml: ")
    );
    assert!(
        parse_error
            .one_line()
            .to_string()
            .starts_with("cfg/b.toml: ")
    );
}

/// 1. Call `with_context_lazy` on `Ok` with a closure that bumps a counter.
/// 2. Expect the counter to stay 0.
#[test]
fn with_context_lazy_not_called_on_ok() {
    let calls = Cell::new(0);

    let result = Ok::<_, io::Error>(()).with_context_lazy(|| {
        calls.set(calls.get() + 1);
        "never"
    });

    assert!(result.is_ok());
    assert_eq!(calls.get(), 0);
}

/// 1. Call `located` on an `Err` and record the line of the call.
/// 2. Expect the context's file and line to match the call site.
#[test]
fn located_points_at_caller() {
    let (error, call_site) = (disk_full().located().unwrap_err(), Location::caller());

    assert_eq!(error.context.file(), call_site.file());
    assert_eq!(error.context.line(), call_site.line());
}

/// 1. Erase an `io::Error` with `erase`.
/// 2. Expect `downcast_ref::<io::Error>()` to return it.
#[cfg(feature = "alloc")]
#[test]
fn erase_downcasts_back() {
    let erased = disk_full().erase().unwrap_err();

    let found = erased.downcast_ref::<io::Error>().unwrap();

    assert_eq!(found.to_string(), DISK_FULL);
}

/// 1. Call `unwrap_chain` and `expect_chain` on an `Err` with a context, each inside `catch_unwind`.
/// 2. Expect each panic message to end with the `one_line` rendering.
#[test]
fn unwrap_chain_panic_message() {
    struct TestCase {
        name: &'static str,
        run: fn(),
        expected: &'static str,
    }

    let test_cases: [TestCase; 2] = [
        TestCase {
            name: "unwrap_chain",
            run: || disk_full().with_context("reading").unwrap_chain(),
            expected: "called `unwrap_chain()` on an `Err` value: reading: disk full",
        },
        TestCase {
            name: "expect_chain",
            run: || disk_full().with_context("reading").expect_chain("boot"),
            expected: "boot: reading: disk full",
        },
    ];

    for test_case in test_cases {
        let payload = panic::catch_unwind(test_case.run).unwrap_err();
        let message = payload.downcast_ref::<String>().unwrap();

        assert_eq!(message, test_case.expected, "Test case: {}", test_case.name);
    }
}

/// 1. Wrap `MissingEnv` in two contexts.
/// 2. Render the result through `Suggestion` and expect the hint of `MissingEnv`.
#[test]
fn suggest_forwards_through_context() {
    let error = Err::<(), _>(MissingEnv)
        .with_context("loading env")
        .with_context("booting")
        .unwrap_err();

    let hint = Formatted::<_, Suggestion>::new(&error).to_string();

    assert_eq!(hint, "copy .env.example to .env");
}
