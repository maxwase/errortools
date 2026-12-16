//! Compile-pass and compile-fail UI tests.

/// 1. Compile every case in `tests/ui/pass` and expect success.
/// 2. Compile every case in `tests/ui/fail` and expect the stored `.stderr`.
// The `.stderr` files list `Format` impls, so they hold only for the default features.
#[cfg(all(feature = "std", not(feature = "json")))]
#[test]
fn ui() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/pass/*.rs");
    t.compile_fail("tests/ui/fail/*.rs");
}

/// Compile every case in `tests/ui/pass_alloc` and expect success.
#[cfg(feature = "alloc")]
#[test]
fn ui_alloc() {
    trybuild::TestCases::new().pass("tests/ui/pass_alloc/*.rs");
}
