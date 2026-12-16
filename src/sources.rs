//! Iteration over an error's source chain.

use core::{error::Error, iter, iter::FusedIterator};

/// Iterates over `error` and then each [`Error::source`] in turn.
///
/// Items are `&(dyn Error + 'static)`, so each one can be downcast with
/// [`downcast_ref`](https://doc.rust-lang.org/std/error/trait.Error.html#method.downcast_ref).
///
/// ```
/// use std::{error::Error, io};
///
/// use errortools::sources;
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("failed to read config")]
/// struct ConfigError(#[source] io::Error);
///
/// let error = ConfigError(io::Error::other("disk full"));
///
/// let messages: Vec<String> = sources(&error).map(ToString::to_string).collect();
/// assert_eq!(messages, ["failed to read config", "disk full"]);
///
/// let io_error = sources(&error).find_map(|e| e.downcast_ref::<io::Error>());
/// assert_eq!(io_error.unwrap().to_string(), "disk full");
///
/// let root_cause = sources(&error).last().unwrap();
/// assert_eq!(root_cause.to_string(), "disk full");
/// ```
///
/// A `&(dyn Error + Send + Sync + 'static)` upcasts to `&(dyn Error + 'static)`:
///
/// ```
/// use std::error::Error;
///
/// use errortools::sources;
///
/// let boxed: Box<dyn Error + Send + Sync> = "boom".into();
/// let error: &(dyn Error + 'static) = &*boxed;
///
/// assert_eq!(sources(error).count(), 1);
/// ```
pub fn sources<'a>(
    error: &'a (dyn Error + 'static),
) -> impl FusedIterator<Item = &'a (dyn Error + 'static)> + Clone + use<'a> {
    iter::successors(Some(error), |&error| error.source())
}

/// Iterates over `error` and then each [`Error::source`] in turn, for errors
/// that [`sources`] cannot take.
///
/// It takes any `&(dyn Error + 'a)`: a `?Sized` error, or one that borrows
/// data. Items are not `'static`, so they cannot be downcast; use [`sources`]
/// for that.
///
/// ```
/// use std::{error::Error, fmt::Write};
///
/// use errortools::walk;
///
/// #[derive(Debug, thiserror::Error)]
/// #[error("cannot parse {input:?}")]
/// struct ParseError<'a> {
///     input: &'a str,
///     #[source]
///     source: std::num::ParseIntError,
/// }
///
/// /// Writes each message of `error`'s chain on its own line.
/// fn lines<E: Error + ?Sized>(error: &E) -> String {
///     let mut out = String::new();
///     for message in walk(&error) {
///         writeln!(out, "{message}").unwrap();
///     }
///     out
/// }
///
/// let input = String::from("x");
/// let error = ParseError { input: &input, source: input.parse::<u8>().unwrap_err() };
/// assert_eq!(lines(&error), "cannot parse \"x\"\ninvalid digit found in string\n");
///
/// let error: &dyn Error = &error;
/// assert_eq!(lines(error), "cannot parse \"x\"\ninvalid digit found in string\n");
/// ```
pub fn walk<'a>(
    error: &'a (dyn Error + 'a),
) -> impl FusedIterator<Item = &'a (dyn Error + 'a)> + Clone + use<'a> {
    iter::successors(Some(error), |&error| {
        error.source().map(|source| source as &(dyn Error + 'a))
    })
}
