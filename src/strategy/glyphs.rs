//! Glyph sets for the [`Chain`](crate::Chain) ladder and the tree layouts.

/// The four prefixes a tree or ladder layout draws with.
///
/// ```
/// use errortools::{Chain, ErrorExt, GlyphSet, Glyphs};
///
/// struct Dots;
///
/// impl Glyphs for Dots {
///     fn get() -> &'static GlyphSet {
///         &GlyphSet {
///             branch: "+. ",
///             last: "`. ",
///             pipe: ":  ",
///             gap: "   ",
///         }
///     }
/// }
///
/// let error = std::io::Error::other("boom");
/// assert_eq!(error.formatted::<Chain<Dots>>().to_string(), "boom");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlyphSet {
    /// Prefix for a child that has siblings after it: `"├─ "`.
    pub branch: &'static str,
    /// Prefix for the last (or only) child: `"└─ "`.
    pub last: &'static str,
    /// Continuation under a child that has siblings after it: `"│  "`.
    pub pipe: &'static str,
    /// Continuation under the last child: `"   "`.
    pub gap: &'static str,
}

/// A type-level choice of [`GlyphSet`].
///
/// ```
/// use errortools::{Glyphs, Unicode};
///
/// assert_eq!(Unicode::get().last, "└─ ");
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a glyph set",
    label = "`{Self}` does not implement `Glyphs`",
    note = "use `Unicode`, `Ascii` or `Auto`, or implement `Glyphs` for `{Self}`"
)]
pub trait Glyphs {
    /// Returns the glyph set.
    fn get() -> &'static GlyphSet;
}

/// Box-drawing glyphs: `"├─ "`, `"└─ "`, `"│  "`, `"   "`.
///
/// ```
/// use errortools::{GlyphSet, Glyphs, Unicode};
///
/// let expected = GlyphSet { branch: "├─ ", last: "└─ ", pipe: "│  ", gap: "   " };
/// assert_eq!(*Unicode::get(), expected);
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Unicode;

impl Glyphs for Unicode {
    fn get() -> &'static GlyphSet {
        &GlyphSet {
            branch: "├─ ",
            last: "└─ ",
            pipe: "│  ",
            gap: "   ",
        }
    }
}

/// ASCII glyphs: `"|- "`, ``"`- "``, `"|  "`, `"   "`.
///
/// ```
/// use errortools::{Ascii, GlyphSet, Glyphs};
///
/// let expected = GlyphSet { branch: "|- ", last: "`- ", pipe: "|  ", gap: "   " };
/// assert_eq!(*Ascii::get(), expected);
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ascii;

impl Glyphs for Ascii {
    fn get() -> &'static GlyphSet {
        &GlyphSet {
            branch: "|- ",
            last: "`- ",
            pipe: "|  ",
            gap: "   ",
        }
    }
}

/// [`Unicode`] when stderr supports it, otherwise [`Ascii`].
///
/// The environment is read once per process, on first use.
///
/// ```
/// use errortools::{Ascii, Auto, Glyphs, Unicode};
///
/// let glyphs = Auto::get();
/// assert!(glyphs == Unicode::get() || glyphs == Ascii::get());
/// ```
#[cfg(feature = "std")]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Auto;

#[cfg(feature = "std")]
impl Glyphs for Auto {
    fn get() -> &'static GlyphSet {
        use std::sync::LazyLock;

        static UNICODE: LazyLock<bool> =
            LazyLock::new(|| supports_unicode::on(supports_unicode::Stream::Stderr));

        if *UNICODE {
            Unicode::get()
        } else {
            Ascii::get()
        }
    }
}
