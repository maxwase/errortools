//! A downstream strategy with no `Format` impl fails without mentioning separators.

use errortools::Formatted;

struct MyErr;

struct MyStrat;

fn main() {
    let _ = format!("{}", Formatted::<MyErr, MyStrat>::new(MyErr));
}
