//! Quality of life utilities for error handling in Rust.
#![cfg_attr(not(any(feature = "std", test)), no_std)]
#![warn(missing_docs)]

#[cfg(feature = "alloc")]
extern crate alloc;

mod compose;
mod ext;
mod sources;
mod strategy;

pub use compose::{
    AsDisplay, ColonSpace, Empty, Format, Formatted, NewLine, SemicolonSpace, Sep, Space, Then,
};
pub use ext::ErrorExt;
pub use sources::sources;
#[cfg(feature = "std")]
pub use strategy::Auto;
pub use strategy::{Ascii, Chain, GlyphSet, Glyphs, OneLine, Pretty, Unicode};
