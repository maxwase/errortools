//! Returns a `ManyErrors` with a group from `main` rendered with `Tree`.

use errortools::{MainResult, ManyErrors, Tree, WithContext};

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
struct Failure(&'static str);

type HostError = WithContext<&'static str, Failure>;

fn main() -> MainResult<(), ManyErrors<HostError, &'static str>, Tree> {
    let mut us_east = ManyErrors::default();
    us_east.push(WithContext::new("i-0a1", Failure("timed out")));
    us_east.push(WithContext::new("i-0b2", Failure("refused")));

    let mut errors = ManyErrors::default();
    errors.push_group("us-east-1", us_east);
    errors.push(WithContext::new("eu-west-1", Failure("quota")));

    errors.into_result(())?;
    Ok(())
}
