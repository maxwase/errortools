//! The [`ResultIteratorExt`] collectors.

use core::error::Error;

use super::ManyErrors;

/// Seals [`ResultIteratorExt`].
mod sealed {
    /// Implemented for every iterator of `Result`s.
    pub trait Sealed {}

    impl<T, E, I: Iterator<Item = Result<T, E>>> Sealed for I {}
}

/// Collects every error of an iterator of `Result`s into a [`ManyErrors`].
///
/// ```
/// use std::io;
///
/// use errortools::{ManyErrors, ResultIteratorExt};
///
/// let results = [Ok(1), Err(io::Error::other("bad")), Ok(2)];
/// let errors: ManyErrors<io::Error> = results.into_iter().collect_all::<Vec<i32>>().unwrap_err();
/// assert_eq!(errors.len(), 1);
/// ```
pub trait ResultIteratorExt<T, E: Error>:
    Iterator<Item = Result<T, E>> + Sized + sealed::Sealed
{
    /// Returns every `Ok` value if there is no error, else every error.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ResultIteratorExt;
    ///
    /// let all_ok = [Ok::<_, io::Error>(1), Ok(2)].into_iter().collect_all::<Vec<_>>();
    /// assert_eq!(all_ok.unwrap(), [1, 2]);
    ///
    /// let mixed = [Ok(1), Err(io::Error::other("a")), Err(io::Error::other("b"))]
    ///     .into_iter()
    ///     .collect_all::<Vec<i32>>();
    /// let messages: Vec<String> = mixed.unwrap_err().leaves().map(|e| e.to_string()).collect();
    /// assert_eq!(messages, ["a", "b"]);
    /// ```
    fn collect_all<B: FromIterator<T>>(self) -> Result<B, ManyErrors<E>> {
        let mut errors = ManyErrors::new();
        let values = self.filter_map(|result| errors.check(result)).collect();
        errors.into_result(values)
    }

    /// Splits the items into the `Ok` values and the errors.
    ///
    /// ```
    /// use std::io;
    ///
    /// use errortools::ResultIteratorExt;
    ///
    /// let (values, errors): (Vec<i32>, _) = [Ok(1), Err(io::Error::other("a")), Ok(2)]
    ///     .into_iter()
    ///     .partition_results();
    /// assert_eq!(values, [1, 2]);
    /// assert_eq!(errors.len(), 1);
    /// ```
    fn partition_results<B: Default + Extend<T>>(self) -> (B, ManyErrors<E>) {
        let mut errors = ManyErrors::new();
        let mut values = B::default();
        values.extend(self.filter_map(|result| errors.check(result)));
        (values, errors)
    }
}

impl<T, E: Error, I: Iterator<Item = Result<T, E>>> ResultIteratorExt<T, E> for I {}
