//! Line writers shared by the multi-line strategies.

use core::fmt::{self, Display, Write};

/// Most distinct whitespace runs [`TrimEnd`] holds back before it writes
/// them, in builds without `alloc`.
#[cfg(not(feature = "alloc"))]
const HELD_RUNS: usize = 8;

/// A [`fmt::Write`] adapter that holds back whitespace and drops it at the
/// end of each line and at the end of the output.
///
/// A `\r` before `\n` is whitespace, so `\r\n` becomes `\n`. With `alloc`,
/// any amount of whitespace is held. Without it, more than `HELD_RUNS`
/// alternating whitespace runs in a row are written out.
pub(crate) struct TrimEnd<'a, W: ?Sized> {
    out: &'a mut W,
    held: Held,
}

impl<'a, W: Write + ?Sized> TrimEnd<'a, W> {
    /// Wraps `out`.
    pub(crate) fn new(out: &'a mut W) -> Self {
        TrimEnd {
            out,
            held: Held::default(),
        }
    }

    /// Writes one piece of a line: held whitespace and the content, then
    /// holds the trailing whitespace.
    fn write_piece(&mut self, piece: &str) -> fmt::Result {
        let (content, trailing) = piece.split_at(piece.trim_end().len());

        if !content.is_empty() {
            self.held.release(self.out)?;
            self.out.write_str(content)?;
        }

        trailing
            .chars()
            .try_for_each(|c| self.held.hold(c, self.out))
    }
}

impl<W: Write + ?Sized> Write for TrimEnd<'_, W> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let mut pieces = s.split('\n');

        if let Some(first) = pieces.next() {
            self.write_piece(first)?;
        }

        for piece in pieces {
            self.held.discard();
            self.out.write_char('\n')?;
            self.write_piece(piece)?;
        }

        Ok(())
    }
}

/// Whitespace held back by [`TrimEnd`].
#[cfg(feature = "alloc")]
#[derive(Default)]
struct Held {
    text: alloc::string::String,
}

#[cfg(feature = "alloc")]
impl Held {
    /// Holds `c`.
    fn hold(&mut self, c: char, _out: &mut (impl Write + ?Sized)) -> fmt::Result {
        self.text.push(c);
        Ok(())
    }

    /// Writes the held whitespace to `out` and forgets it.
    fn release(&mut self, out: &mut (impl Write + ?Sized)) -> fmt::Result {
        out.write_str(&self.text)?;
        self.discard();
        Ok(())
    }

    /// Forgets the held whitespace.
    fn discard(&mut self) {
        self.text.clear();
    }
}

/// Whitespace held back by [`TrimEnd`], as runs of one repeated char.
#[cfg(not(feature = "alloc"))]
#[derive(Default)]
struct Held {
    runs: [(char, usize); HELD_RUNS],
    len: usize,
}

#[cfg(not(feature = "alloc"))]
impl Held {
    /// Holds `c`, writing the held runs to `out` first when no slot is free.
    fn hold(&mut self, c: char, out: &mut (impl Write + ?Sized)) -> fmt::Result {
        let (held, free) = self.runs.split_at_mut(self.len);

        if let Some((last, count)) = held.last_mut()
            && *last == c
        {
            *count += 1;
            return Ok(());
        }

        if let Some(slot) = free.first_mut() {
            *slot = (c, 1);
            self.len += 1;
            return Ok(());
        }

        self.release(out)?;
        self.hold(c, out)
    }

    /// Writes the held whitespace to `out` and forgets it.
    fn release(&mut self, out: &mut (impl Write + ?Sized)) -> fmt::Result {
        let (held, _) = self.runs.split_at(self.len);

        for &(c, count) in held {
            (0..count).try_for_each(|_| out.write_char(c))?;
        }

        self.discard();
        Ok(())
    }

    /// Forgets the held whitespace.
    fn discard(&mut self) {
        self.len = 0;
    }
}

/// A [`fmt::Write`] adapter that writes `prefix` after every `\n`.
///
/// Written over [`TrimEnd`], an empty line keeps only the prefix with its
/// trailing whitespace trimmed.
pub(crate) struct Indented<'a, W: ?Sized, P> {
    out: &'a mut W,
    prefix: P,
}

impl<'a, W: Write + ?Sized, P: Display> Indented<'a, W, P> {
    /// Wraps `out` so continuation lines start with `prefix`.
    pub(crate) fn new(out: &'a mut W, prefix: P) -> Self {
        Indented { out, prefix }
    }
}

impl<W: Write + ?Sized, P: Display> Write for Indented<'_, W, P> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let mut lines = s.split('\n');

        if let Some(first) = lines.next() {
            self.out.write_str(first)?;
        }

        for line in lines {
            write!(self.out, "\n{}", self.prefix)?;
            self.out.write_str(line)?;
        }

        Ok(())
    }
}

/// Displays `unit` written `count` times.
pub(crate) fn repeat(unit: &str, count: usize) -> impl Display + use<'_> {
    fmt::from_fn(move |f| (0..count).try_for_each(|_| f.write_str(unit)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes `pieces` through [`TrimEnd`] and returns the output.
    fn trimmed(pieces: &[&str]) -> String {
        let mut out = String::new();
        let mut writer = TrimEnd::new(&mut out);
        pieces
            .iter()
            .try_for_each(|piece| writer.write_str(piece))
            .unwrap();
        out
    }

    /// Expected output for `"a"` followed by nine alternating whitespace runs.
    #[cfg(feature = "alloc")]
    const TRIMMED_NINE_RUNS: &str = "a";
    /// Expected output for `"a"` followed by nine alternating whitespace runs:
    /// the first eight runs are written out.
    #[cfg(not(feature = "alloc"))]
    const TRIMMED_NINE_RUNS: &str = "a \t \t \t \t";

    /// Write pieces through `TrimEnd` and expect trailing whitespace dropped and inner whitespace kept.
    #[test]
    fn trim_end_drops_only_trailing_whitespace() {
        struct TestCase {
            name: &'static str,
            pieces: &'static [&'static str],
            expected: &'static str,
        }

        let test_cases = [
            TestCase {
                name: "space across pieces kept",
                pieces: &["a", " ", "b"],
                expected: "a b",
            },
            TestCase {
                name: "trailing space before newline",
                pieces: &["a  ", "\nb"],
                expected: "a\nb",
            },
            TestCase {
                name: "crlf",
                pieces: &["a\r", "\nb\r\n"],
                expected: "a\nb\n",
            },
            TestCase {
                name: "trailing at end",
                pieces: &["a \t"],
                expected: "a",
            },
            TestCase {
                name: "mixed runs kept",
                pieces: &["a \t \t", "b"],
                expected: "a \t \tb",
            },
            TestCase {
                name: "nine alternating runs at end",
                pieces: &["a \t \t \t \t \t"],
                expected: TRIMMED_NINE_RUNS,
            },
            TestCase {
                name: "leading whitespace kept",
                pieces: &["  a"],
                expected: "  a",
            },
            TestCase {
                name: "lone carriage return kept",
                pieces: &["a\rb"],
                expected: "a\rb",
            },
        ];

        for test_case in test_cases {
            assert_eq!(
                trimmed(test_case.pieces),
                test_case.expected,
                "Test case: {}",
                test_case.name
            );
        }
    }

    /// 1. Write `"a\n\nb"` through `Indented` with prefix `"│  "` over `TrimEnd`.
    /// 2. Expect the empty line to hold `"│"`.
    #[test]
    fn indented_trims_prefix_on_empty_line() {
        let mut out = String::new();
        let mut trimmed = TrimEnd::new(&mut out);

        write!(Indented::new(&mut trimmed, "│  "), "a\n\nb").unwrap();

        assert_eq!(out, "a\n│\n│  b");
    }
}
