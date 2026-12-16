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

/// Iterates over `error` and each source, for errors that are not `'static`.
pub(crate) fn walk<'a>(
    error: &'a (dyn Error + 'a),
) -> impl Iterator<Item = &'a (dyn Error + 'a)> + Clone + use<'a> {
    iter::successors(Some(error), |&error| {
        error.source().map(|source| source as &(dyn Error + 'a))
    })
}
