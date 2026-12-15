//! [`Bullets`]: render a [`ManyErrors`](crate::ManyErrors) as a bulleted (`•`) list.
//!
//! The traversal lives in [`super::marked`]; `Bullets` only contributes the
//! `"• "` row marker and its indent offsets.

use core::fmt;

use crate::indent::Repeat;

use super::impl_aggregate_format;
use super::marked::{Marker, draw_marked_many};

/// Aggregate strategy that renders a [`ManyErrors`](crate::ManyErrors) as a
/// bulleted (`•`) list.
///
/// # Output example
/// ```text
/// 3 errors:
///   • a: InnerA
///   • b: InnerB
///   • c: InnerC
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Bullets;

/// Bulleted rows: top-level rows indent two columns; a group's rows sit at
/// the group's content column (right under its label).
impl Marker for Bullets {
    const TOP_ROW: usize = 2;
    const NEST: usize = 2;

    fn write_marker(
        f: &mut fmt::Formatter<'_>,
        row: usize,
        _index: usize,
    ) -> Result<usize, fmt::Error> {
        write!(f, "\n{}• ", Repeat(" ", row))?;
        Ok(row + 2)
    }
}

impl_aggregate_format!(
    Bullets,
    |errors, f| draw_marked_many::<Self, C, E, GC, F, GF>(errors, f)
);

#[cfg(test)]
mod tests {
    use crate::ManyErrors;
    use crate::many_errors::strategy::test_helpers::{empty_group, two_leaves, with_chain};
    use crate::tests::Inner;

    #[test]
    fn test_bullets_empty() {
        let e = ManyErrors::<&str, Inner>::new();
        assert_eq!(e.bullets().to_string(), "no errors");
    }

    #[test]
    fn test_bullets_single_leaf_no_bullet() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("ctx", Inner::A);
        assert_eq!(e.bullets().to_string(), "ctx: InnerA");
    }

    #[test]
    fn test_bullets_two_leaves() {
        assert_eq!(
            two_leaves().bullets().to_string(),
            "2 errors:\n  • a: InnerA\n  • b: InnerB"
        );
    }

    /// Leaves walk their source chain via `OneLine`.
    #[test]
    fn test_bullets_walks_source_chain() {
        let s = with_chain().bullets().to_string();
        assert!(s.contains("• a: mid: InnerA"), "got: {s}");
        assert!(s.contains("• b: mid: InnerB"), "got: {s}");
    }

    #[test]
    fn test_bullets_nested_group() {
        let mut inner = ManyErrors::<&str, Inner>::new();
        inner.push("x", Inner::A);
        inner.push("y", Inner::B);
        let mut outer = ManyErrors::<&str, Inner>::new();
        outer.push("leaf", Inner::A);
        outer.push_group("region", inner);

        assert_eq!(
            outer.bullets().to_string(),
            "2 errors:\n  • leaf: InnerA\n  • region (2 errors):\n    • x: InnerA\n    • y: InnerB"
        );
    }

    #[test]
    fn test_bullets_empty_group() {
        let outer = empty_group();
        assert_eq!(outer.bullets().to_string(), "g: no errors");
    }

    /// A single-child sub-group recurses inline after `": "` (no bullet for the
    /// lone child), keeping the same content column.
    #[test]
    fn test_bullets_single_child_group_inline() {
        let mut inner = ManyErrors::<&str, Inner>::new();
        inner.push("x", Inner::A);
        let mut outer = ManyErrors::<&str, Inner>::new();
        outer.push("leaf", Inner::A);
        outer.push_group("region", inner);

        assert_eq!(
            outer.bullets().to_string(),
            "2 errors:\n  • leaf: InnerA\n  • region: x: InnerA"
        );
    }
}
