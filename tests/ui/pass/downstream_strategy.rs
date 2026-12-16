//! A downstream strategy implements `Format` next to the `Sep` blanket impl.

use core::fmt;

use errortools::{Format, Formatted};

struct MyErr;

struct MyStrat;

impl Format<MyErr> for MyStrat {
    fn fmt(_: &MyErr, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("my error")
    }
}

fn main() {
    assert_eq!(Formatted::<_, MyStrat>::new(MyErr).to_string(), "my error");
}
