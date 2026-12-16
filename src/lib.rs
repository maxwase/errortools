//! Render Rust error chains, with the layout picked by a type.
//!
//! An error and its `source()` chain render through a strategy: [`OneLine`],
//! [`Chain`], [`Pretty`], `Json`, or one of your own that implements
//! [`Format`]. [`ErrorExt`] adds the renderers to every error. The crate also
//! helps build good chains: [`WithContext`] and `WithPath` attach context,
//! `ManyErrors` collects every failure, and `MainResult` and
//! `exit::ExitResult` print the chain from `main`.
//!
//! ```
//! use std::io;
//!
//! use errortools::ErrorExt;
//!
//! #[derive(Debug, thiserror::Error)]
//! #[error("cannot load config")]
//! struct ConfigError(#[source] io::Error);
//!
//! let error = ConfigError(io::Error::other("disk full"));
//! assert_eq!(error.one_line().to_string(), "cannot load config: disk full");
//! assert_eq!(error.chain().to_string(), "cannot load config\n└─ disk full");
//! ```
//!
//! # Features
//!
//! | Feature | Default | Adds |
//! |---|---|---|
//! | `std` | yes | `MainResult`, `MainError`, `WithSuggestion`, the `exit` module, `WithPath`, `DisplayPath`, `ResultExt::with_path` and `Auto`. Implies `alloc`. |
//! | `alloc` | via `std` | `ManyErrors` and its layouts (`Tree`, `List`, `Bullets`, `Joined`), `ResultIteratorExt`, `Detached`, `ErrorExt::detach` and `ResultExt::erase`. |
//! | `serde` | no | `ErrorExt::serialize_chain`. |
//! | `json` | no | The `Json` strategy. Implies `serde` and `alloc`. |
//! | `miette7` | no | `miette::Diagnostic` for `WithContext` and `ManyErrors`. Implies `std`. |
//!
//! With no features, the crate is `no_std` and keeps the chain strategies,
//! `ErrorExt`, `WithContext`, `ResultExt` and `Suggest`.
//!
//! The [README](https://github.com/maxwase/errortools#readme) has longer
//! guides: a CLI, a library error enum, a service that collects every error,
//! and custom strategies.
#![cfg_attr(not(any(feature = "std", test)), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]

#[cfg(feature = "alloc")]
extern crate alloc;

mod compose;
mod context;
#[cfg(feature = "alloc")]
mod detached;
#[cfg(feature = "std")]
pub mod exit;
mod ext;
#[cfg(feature = "miette7")]
mod integrations;
#[cfg(feature = "std")]
mod main_result;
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
#[cfg(feature = "std")]
pub use main_result::{MainError, MainResult, WithSuggestion};
#[cfg(feature = "alloc")]
pub use many::{Bullets, Joined, List, Tree};
#[cfg(feature = "alloc")]
pub use many::{ManyErrors, Node, ResultIteratorExt};
pub use sources::{sources, walk};
#[cfg(feature = "std")]
pub use strategy::Auto;
#[cfg(feature = "json")]
pub use strategy::Json;
pub use strategy::{Ascii, Chain, GlyphSet, Glyphs, OneLine, Pretty, Unicode};
pub use suggest::{Suggest, Suggestion};
