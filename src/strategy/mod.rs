//! Strategies that render an error and its source chain.

mod chain;
mod glyphs;
#[cfg(feature = "json")]
mod json;
pub(crate) mod lines;
mod one_line;
mod pretty;

pub use chain::Chain;
#[cfg(feature = "std")]
pub use glyphs::Auto;
pub use glyphs::{Ascii, GlyphSet, Glyphs, Unicode};
#[cfg(feature = "json")]
pub use json::Json;
#[cfg(feature = "alloc")]
pub(crate) use one_line::Escaped;
pub use one_line::OneLine;
pub use pretty::Pretty;
