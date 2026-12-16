//! Quality of life utilities for error handling in Rust.
#![cfg_attr(not(any(feature = "std", test)), no_std)]
#![warn(missing_docs)]

#[cfg(feature = "alloc")]
extern crate alloc;

mod compose;
mod context;
mod ext;
mod sources;
mod strategy;
mod suggest;

pub use compose::{
    AsDisplay, ColonSpace, Empty, Format, Formatted, NewLine, SemicolonSpace, Sep, Space, Then,
};
#[cfg(feature = "std")]
pub use context::{DisplayPath, WithPath};
pub use context::{Located, ResultExt, WithContext};
pub use ext::ErrorExt;
pub use sources::sources;
#[cfg(feature = "std")]
pub use strategy::Auto;
pub use strategy::{Ascii, Chain, GlyphSet, Glyphs, OneLine, Pretty, Unicode};
pub use suggest::{Suggest, Suggestion};
