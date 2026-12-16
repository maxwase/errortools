//! `miette` 7 [`Diagnostic`] impls, behind the `miette7` feature.
//!
//! [`WithContext`] forwards `code`, `help`, `url`, `severity`, `labels`, `source_code` and `related` to its inner error. It does not forward `diagnostic_source`: miette walks `source()`, which already yields the inner error.
//!
//! ```
//! use core::fmt;
//!
//! use errortools::WithContext;
//! use miette::Diagnostic;
//!
//! #[derive(Debug)]
//! struct BadConfig;
//!
//! impl fmt::Display for BadConfig {
//!     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//!         f.write_str("bad config")
//!     }
//! }
//!
//! impl core::error::Error for BadConfig {}
//!
//! impl Diagnostic for BadConfig {
//!     fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
//!         Some(Box::new("check the config file"))
//!     }
//! }
//!
//! let error = WithContext::new("loading", BadConfig);
//! let help = error.help().map(|help| help.to_string());
//! assert_eq!(help.as_deref(), Some("check the config file"));
//! ```
//!
//! [`ManyErrors`] lists its leaves, nested groups included, as `related` diagnostics. Its `Display` header is the `Joined` line, so miette prints each leaf twice: once in the header and once as a related diagnostic. Group labels show only in the header.

use core::fmt::{Debug, Display};
use std::error::Error;

use miette::{Diagnostic, LabeledSpan, Severity, SourceCode};

use crate::{ManyErrors, WithContext};

/// Forwards `code`, `help`, `url`, `severity`, `labels`, `source_code` and
/// `related` to `error`. `diagnostic_source` is not forwarded.
impl<C: Display + Debug, E: Diagnostic + 'static> Diagnostic for WithContext<C, E> {
    fn code<'a>(&'a self) -> Option<Box<dyn Display + 'a>> {
        self.error.code()
    }

    fn severity(&self) -> Option<Severity> {
        self.error.severity()
    }

    fn help<'a>(&'a self) -> Option<Box<dyn Display + 'a>> {
        self.error.help()
    }

    fn url<'a>(&'a self) -> Option<Box<dyn Display + 'a>> {
        self.error.url()
    }

    fn labels(&self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> {
        self.error.labels()
    }

    fn source_code(&self) -> Option<&dyn SourceCode> {
        self.error.source_code()
    }

    fn related<'a>(&'a self) -> Option<Box<dyn Iterator<Item = &'a dyn Diagnostic> + 'a>> {
        self.error.related()
    }
}

/// Yields every leaf, depth first, from `related`; `None` when there are no
/// leaves. The `Display` header also lists every leaf, so miette prints each
/// leaf twice, and group labels show only in the header.
impl<E: Error + Diagnostic + 'static, L: Display + Debug> Diagnostic for ManyErrors<E, L> {
    fn related<'a>(&'a self) -> Option<Box<dyn Iterator<Item = &'a dyn Diagnostic> + 'a>> {
        if self.is_empty() {
            return None;
        }

        Some(Box::new(self.leaves().map(|leaf| leaf as &dyn Diagnostic)))
    }
}
