//! `ManyErrors::new()` infers its error type from the first push.

use errortools::ManyErrors;

fn main() {
    let mut errors = ManyErrors::new();
    errors.push(std::io::Error::other("x"));
    assert_eq!(errors.len(), 1);
}
