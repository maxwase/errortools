//! Three ways to change how a chain renders: a custom separator, a custom glyph set, and a full `Format` impl.

use core::{error::Error, fmt};

use errortools::{Chain, ErrorExt, Format, GlyphSet, Glyphs, OneLine, Sep, sources};

/// Writes ` -> ` between messages.
struct Arrow;

impl Sep for Arrow {
    const SEP: &'static str = " -> ";
}

/// Draws the chain with `+` and `-`.
struct Plus;

impl Glyphs for Plus {
    fn get() -> &'static GlyphSet {
        &GlyphSet {
            branch: "+- ",
            last: "+- ",
            pipe: "|  ",
            gap: "   ",
        }
    }
}

/// Writes one numbered message per line.
struct Numbered;

impl<E: Error + 'static> Format<E> for Numbered {
    fn fmt(error: &E, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, message) in sources(error).enumerate() {
            if index > 0 {
                f.write_str("\n")?;
            }
            write!(f, "{}. {message}", index + 1)?;
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
#[error("cannot start server")]
struct StartError(#[source] BindError);

#[derive(Debug, thiserror::Error)]
#[error("cannot bind 0.0.0.0:8080")]
struct BindError(#[source] std::io::Error);

fn main() {
    let error = StartError(BindError(std::io::Error::other("address in use")));

    println!("{}", error.formatted::<OneLine<Arrow>>());
    println!();
    println!("{}", error.formatted::<Chain<Plus>>());
    println!();
    println!("{}", error.formatted::<Numbered>());
}
