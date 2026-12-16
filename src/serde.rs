//! Serialization of an error's source chain.

use core::{error::Error, fmt::Display};

use ::serde::{Serialize, Serializer, ser::SerializeMap};

use crate::sources::walk;

/// Key of the top message.
const ERROR_KEY: &str = "error";

/// Key of the source messages.
const SOURCES_KEY: &str = "error.sources";

/// Serializes `error` as `{"error": top, "error.sources": [mid, .., root]}`.
pub(crate) struct SerializeChain<'a, E: ?Sized>(pub(crate) &'a E);

impl<E: Error + ?Sized> Serialize for SerializeChain<'_, E> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut errors = walk(&self.0);
        let mut map = serializer.serialize_map(Some(2))?;

        // `walk` yields the error itself first, so this branch never runs.
        let Some(top) = errors.next() else {
            return map.end();
        };
        map.serialize_entry(ERROR_KEY, &Message(top))?;
        map.serialize_entry(SOURCES_KEY, &Sources(errors))?;

        map.end()
    }
}

/// Serializes the messages yielded by a cloneable iterator as a sequence.
struct Sources<I>(I);

impl<I, D> Serialize for Sources<I>
where
    I: Iterator<Item = D> + Clone,
    D: Display,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.clone().map(Message))
    }
}

/// Serializes a message as a string through its `Display`.
struct Message<D>(D);

impl<D: Display> Serialize for Message<D> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}
