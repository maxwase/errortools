//! Quality of life utilities for error handling in Rust.
#![cfg_attr(not(any(feature = "std", test)), no_std)]
#![warn(missing_docs)]

#[cfg(feature = "alloc")]
extern crate alloc;

mod compose;
mod context;
#[cfg(feature = "alloc")]
mod detached;
mod ext;
#[cfg(feature = "miette7")]
mod integrations;
#[cfg(feature = "alloc")]
mod many;
#[cfg(feature = "serde")]
mod serde;
mod sources;
mod strategy;
mod suggest;

pub use compose::{
    AsDisplay, ColonSpace, Empty, Format, Formatted, NewLine, SemicolonSpace, Sep, Space, Then,
};
#[cfg(feature = "std")]
pub use context::{DisplayPath, WithPath};
pub use context::{Located, ResultExt, WithContext};
#[cfg(feature = "alloc")]
pub use detached::Detached;
pub use ext::ErrorExt;
#[cfg(feature = "alloc")]
pub use many::{Bullets, Joined, List, Tree};
#[cfg(feature = "alloc")]
pub use many::{ManyErrors, Node, ResultIteratorExt};
pub use sources::sources;
#[cfg(feature = "std")]
pub use strategy::Auto;
#[cfg(feature = "json")]
pub use strategy::Json;
pub use strategy::{Ascii, Chain, GlyphSet, Glyphs, OneLine, Pretty, Unicode};
pub use suggest::{Suggest, Suggestion};
