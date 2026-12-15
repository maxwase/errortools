// --- Iter ---

use core::ops::ControlFlow;

use crate::{
    AsDisplay, ManyErrors,
    with_context::{Colon, WithContext},
};

use super::Node;

impl<C, E, GC, F, GF> ManyErrors<C, E, GC, F, GF> {
    /// Returns an iterator over references to each direct [`Node`] child.
    pub fn iter(&self) -> Iter<'_, C, E, GC, F, GF> {
        Iter::new(self)
    }
}

impl<'a, C, E, GC, F, GF> IntoIterator for &'a ManyErrors<C, E, GC, F, GF> {
    type Item = &'a Node<C, E, GC, F, GF>;
    type IntoIter = Iter<'a, C, E, GC, F, GF>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Iterator over references to the direct [`Node`] children of a [`ManyErrors`].
pub struct Iter<'a, C, E, GC = C, F = Colon, GF = AsDisplay>(IterInner<'a, C, E, GC, F, GF>);

enum IterInner<'a, C, E, GC, F, GF> {
    Empty,
    One(Option<&'a Node<C, E, GC, F, GF>>),
    Many(core::slice::Iter<'a, Node<C, E, GC, F, GF>>),
}

impl<'a, C, E, GC, F, GF> Iter<'a, C, E, GC, F, GF> {
    fn new(many: &'a ManyErrors<C, E, GC, F, GF>) -> Self {
        Self(match many {
            ManyErrors::None => IterInner::Empty,
            ManyErrors::One(n) => IterInner::One(Some(n)),
            ManyErrors::Many(v) => IterInner::Many(v.iter()),
        })
    }
}

impl<'a, C, E, GC, F, GF> Iterator for Iter<'a, C, E, GC, F, GF> {
    type Item = &'a Node<C, E, GC, F, GF>;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.0 {
            IterInner::Empty => None,
            IterInner::One(slot) => slot.take(),
            IterInner::Many(it) => it.next(),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.0 {
            IterInner::Empty => (0, Some(0)),
            IterInner::One(slot) => {
                let n = slot.is_some() as usize;
                (n, Some(n))
            }
            IterInner::Many(it) => it.size_hint(),
        }
    }
}

// --- IterMut ---

impl<C, E, GC, F, GF> ManyErrors<C, E, GC, F, GF> {
    /// Returns an iterator over mutable references to each direct [`Node`] child.
    pub fn iter_mut(&mut self) -> IterMut<'_, C, E, GC, F, GF> {
        IterMut::new(self)
    }
}

impl<'a, C, E, GC, F, GF> IntoIterator for &'a mut ManyErrors<C, E, GC, F, GF> {
    type Item = &'a mut Node<C, E, GC, F, GF>;
    type IntoIter = IterMut<'a, C, E, GC, F, GF>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

/// Iterator over mutable references to the direct [`Node`] children of a [`ManyErrors`].
pub struct IterMut<'a, C, E, GC = C, F = Colon, GF = AsDisplay>(IterMutInner<'a, C, E, GC, F, GF>);

enum IterMutInner<'a, C, E, GC, F, GF> {
    Empty,
    One(Option<&'a mut Node<C, E, GC, F, GF>>),
    Many(core::slice::IterMut<'a, Node<C, E, GC, F, GF>>),
}

impl<'a, C, E, GC, F, GF> IterMut<'a, C, E, GC, F, GF> {
    fn new(many: &'a mut ManyErrors<C, E, GC, F, GF>) -> Self {
        Self(match many {
            ManyErrors::None => IterMutInner::Empty,
            ManyErrors::One(n) => IterMutInner::One(Some(n)),
            ManyErrors::Many(v) => IterMutInner::Many(v.iter_mut()),
        })
    }
}

impl<'a, C, E, GC, F, GF> Iterator for IterMut<'a, C, E, GC, F, GF> {
    type Item = &'a mut Node<C, E, GC, F, GF>;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.0 {
            IterMutInner::Empty => None,
            IterMutInner::One(slot) => slot.take(),
            IterMutInner::Many(it) => it.next(),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.0 {
            IterMutInner::Empty => (0, Some(0)),
            IterMutInner::One(slot) => {
                let n = slot.is_some() as usize;
                (n, Some(n))
            }
            IterMutInner::Many(it) => it.size_hint(),
        }
    }
}

// --- IntoIter (owned) ---

impl<C, E, GC, F, GF> IntoIterator for ManyErrors<C, E, GC, F, GF> {
    type Item = Node<C, E, GC, F, GF>;
    type IntoIter = IntoIter<C, E, GC, F, GF>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter(match self {
            ManyErrors::None => IntoIterInner::Empty,
            ManyErrors::One(n) => IntoIterInner::One(Some(n)),
            ManyErrors::Many(v) => IntoIterInner::Many(v.into_iter()),
        })
    }
}

/// Owning iterator over the direct [`Node`] children of a [`ManyErrors`],
/// produced by `into_iter` (moves each child out).
pub struct IntoIter<C, E, GC = C, F = Colon, GF = AsDisplay>(IntoIterInner<C, E, GC, F, GF>);

enum IntoIterInner<C, E, GC, F, GF> {
    Empty,
    One(Option<Node<C, E, GC, F, GF>>),
    Many(alloc::vec::IntoIter<Node<C, E, GC, F, GF>>),
}

impl<C, E, GC, F, GF> Iterator for IntoIter<C, E, GC, F, GF> {
    type Item = Node<C, E, GC, F, GF>;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.0 {
            IntoIterInner::Empty => None,
            IntoIterInner::One(slot) => slot.take(),
            IntoIterInner::Many(it) => it.next(),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.0 {
            IntoIterInner::Empty => (0, Some(0)),
            IntoIterInner::One(slot) => {
                let n = slot.is_some() as usize;
                (n, Some(n))
            }
            IntoIterInner::Many(it) => it.size_hint(),
        }
    }
}

// --- FromIterator / Extend ---

/// Builds an aggregate from arbitrary children — leaves *and* groups — so a
/// whole tree can be collected iteratively (unlike the leaf-only
/// `WithContext`/`(C, E)` impls).
impl<C, E, GC, F, GF> FromIterator<Node<C, E, GC, F, GF>> for ManyErrors<C, E, GC, F, GF> {
    fn from_iter<I: IntoIterator<Item = Node<C, E, GC, F, GF>>>(iter: I) -> Self {
        let mut me = Self::None;
        me.extend(iter);
        me
    }
}

impl<C, E, GC, F, GF> FromIterator<WithContext<C, E, F>> for ManyErrors<C, E, GC, F, GF> {
    fn from_iter<I: IntoIterator<Item = WithContext<C, E, F>>>(iter: I) -> Self {
        let mut me = Self::None;
        me.extend(iter);
        me
    }
}

impl<C, E, GC, F, GF> FromIterator<(C, E)> for ManyErrors<C, E, GC, F, GF> {
    fn from_iter<I: IntoIterator<Item = (C, E)>>(iter: I) -> Self {
        let mut me = Self::None;
        me.extend(iter);
        me
    }
}

/// `Ok` items are skipped; each `Err` becomes a leaf.
impl<C, E, GC, F, GF, T> FromIterator<(C, Result<T, E>)> for ManyErrors<C, E, GC, F, GF> {
    fn from_iter<I: IntoIterator<Item = (C, Result<T, E>)>>(iter: I) -> Self {
        let mut me = Self::None;
        me.extend(iter);
        me
    }
}

impl<C, E, GC, F, GF> FromIterator<ControlFlow<WithContext<C, E, F>, WithContext<C, E, F>>>
    for ManyErrors<C, E, GC, F, GF>
{
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = ControlFlow<WithContext<C, E, F>, WithContext<C, E, F>>>,
    {
        let mut me = Self::None;
        me.extend(iter);
        me
    }
}

impl<C, E, GC, F, GF> FromIterator<ControlFlow<(C, E), (C, E)>> for ManyErrors<C, E, GC, F, GF> {
    fn from_iter<I: IntoIterator<Item = ControlFlow<(C, E), (C, E)>>>(iter: I) -> Self {
        let mut me = Self::None;
        me.extend(iter);
        me
    }
}

/// Each error becomes a leaf with no context.
impl<E, GC, F, GF> FromIterator<E> for ManyErrors<(), E, GC, F, GF> {
    fn from_iter<I: IntoIterator<Item = E>>(iter: I) -> Self {
        let mut me = Self::None;
        me.extend(iter);
        me
    }
}

// --- Extend ---

/// Each error becomes a leaf with no context.
impl<E, GC, F, GF> Extend<E> for ManyErrors<(), E, GC, F, GF> {
    fn extend<I: IntoIterator<Item = E>>(&mut self, iter: I) {
        for error in iter {
            self.push((), error);
        }
    }
}

/// Appends arbitrary children — leaves *and* groups.
impl<C, E, GC, F, GF> Extend<Node<C, E, GC, F, GF>> for ManyErrors<C, E, GC, F, GF> {
    fn extend<I: IntoIterator<Item = Node<C, E, GC, F, GF>>>(&mut self, iter: I) {
        for node in iter {
            self.push_node(node);
        }
    }
}

impl<C, E, GC, F, GF> Extend<WithContext<C, E, F>> for ManyErrors<C, E, GC, F, GF> {
    fn extend<I: IntoIterator<Item = WithContext<C, E, F>>>(&mut self, iter: I) {
        for item in iter {
            self.push_node(Node::Leaf(item));
        }
    }
}

impl<C, E, GC, F, GF> Extend<(C, E)> for ManyErrors<C, E, GC, F, GF> {
    fn extend<I: IntoIterator<Item = (C, E)>>(&mut self, iter: I) {
        for (context, error) in iter {
            self.push(context, error);
        }
    }
}

/// `Ok` items are skipped; each `Err` becomes a leaf.
impl<C, E, GC, F, GF, T> Extend<(C, Result<T, E>)> for ManyErrors<C, E, GC, F, GF> {
    fn extend<I: IntoIterator<Item = (C, Result<T, E>)>>(&mut self, iter: I) {
        for (context, result) in iter {
            self.push_result(context, result);
        }
    }
}

/// `Continue(w)` records `w` and keeps iterating; `Break(w)` records `w` and stops.
impl<C, E, GC, F, GF> Extend<ControlFlow<WithContext<C, E, F>, WithContext<C, E, F>>>
    for ManyErrors<C, E, GC, F, GF>
{
    fn extend<I>(&mut self, iter: I)
    where
        I: IntoIterator<Item = ControlFlow<WithContext<C, E, F>, WithContext<C, E, F>>>,
    {
        for cf in iter {
            let stop = matches!(cf, ControlFlow::Break(_));
            let w = match cf {
                ControlFlow::Continue(w) | ControlFlow::Break(w) => w,
            };
            self.push_node(Node::Leaf(w));
            if stop {
                break;
            }
        }
    }
}

impl<C, E, GC, F, GF> Extend<ControlFlow<(C, E), (C, E)>> for ManyErrors<C, E, GC, F, GF> {
    fn extend<I: IntoIterator<Item = ControlFlow<(C, E), (C, E)>>>(&mut self, iter: I) {
        for cf in iter {
            let stop = matches!(cf, ControlFlow::Break(_));
            let (context, error) = match cf {
                ControlFlow::Continue(t) | ControlFlow::Break(t) => t,
            };
            self.push(context, error);
            if stop {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{ManyErrors, Node, WithContext, tests::Inner};
    use itertools::Itertools as _;
    use std::{io, ops::ControlFlow};

    #[test]
    fn test_collect_from_with_context() {
        let wcs = [
            WithContext::<_, _, _>::new("a", Inner::A),
            WithContext::new("b", Inner::A),
            WithContext::new("c", Inner::A),
        ];
        let errs: ManyErrors<&str, Inner> = wcs.into_iter().collect();
        assert_eq!(errs.len(), 3);
    }

    #[test]
    fn test_collect_from_tuples() {
        let errs: ManyErrors<&str, Inner> =
            [("a", Inner::A), ("b", Inner::A)].into_iter().collect();
        assert_eq!(errs.len(), 2);
    }

    #[test]
    fn test_collect_from_results_skips_ok() {
        let errs: ManyErrors<&str, Inner> = [
            ("a", Ok(1)),
            ("b", Err(Inner::A)),
            ("c", Ok(2)),
            ("d", Err(Inner::B)),
        ]
        .into_iter()
        .collect();
        assert_eq!(errs.to_string(), "2 errors: b: InnerA; d: InnerB");
    }

    #[test]
    fn test_collect_from_results_all_ok_is_empty() {
        let errs: ManyErrors<&str, Inner> = [("a", Ok(1)), ("b", Ok(2))].into_iter().collect();
        assert!(errs.is_empty());
    }

    #[test]
    fn test_extend_from_results_skips_ok() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("first", Inner::A);
        e.extend([("a", Ok(())), ("b", Err(Inner::B))]);
        assert_eq!(e.to_string(), "2 errors: first: InnerA; b: InnerB");
    }

    #[test]
    fn test_extend_from_with_context() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.extend([
            WithContext::new("a", Inner::A),
            WithContext::new("b", Inner::A),
        ]);
        assert_eq!(e.len(), 2);
    }

    #[test]
    fn test_extend_from_tuples_via_partition_result() {
        let results: alloc::vec::Vec<Result<i32, (&str, Inner)>> =
            alloc::vec![Ok(1), Err(("a", Inner::A)), Ok(2), Err(("b", Inner::A))];
        let (oks, errs): (alloc::vec::Vec<i32>, ManyErrors<&str, Inner>) =
            results.into_iter().partition_result();
        assert_eq!(oks, [1, 2]);
        assert_eq!(errs.len(), 2);
    }

    type WcFlow = ControlFlow<WithContext<&'static str, Inner>, WithContext<&'static str, Inner>>;
    type TupleFlow = ControlFlow<(&'static str, Inner), (&'static str, Inner)>;

    #[test]
    fn test_control_flow_all_continue() {
        let items: alloc::vec::Vec<WcFlow> = alloc::vec![
            ControlFlow::Continue(WithContext::new("a", Inner::A)),
            ControlFlow::Continue(WithContext::new("b", Inner::A)),
        ];
        let errs: ManyErrors<&str, Inner> = items.into_iter().collect();
        assert_eq!(errs.len(), 2);
    }

    #[test]
    fn test_control_flow_break_stops_and_records() {
        let mut count = 0usize;
        let iter = ["a", "b", "c", "d"].iter().map(|s| {
            count += 1;
            if *s == "b" {
                ControlFlow::Break(WithContext::new(*s, Inner::A))
            } else {
                ControlFlow::Continue(WithContext::new(*s, Inner::A))
            }
        });
        let errs: ManyErrors<&str, Inner> = iter.collect();
        // "a" (continue), "b" (break) → stops; "c","d" not consumed
        assert_eq!(errs.len(), 2);
        assert_eq!(count, 2);
    }

    #[test]
    fn test_control_flow_tuples() {
        let items: alloc::vec::Vec<TupleFlow> = alloc::vec![
            ControlFlow::Continue(("a", Inner::A)),
            ControlFlow::Break(("b", Inner::A)),
        ];
        let errs: ManyErrors<&str, Inner> = items.into_iter().collect();
        assert_eq!(errs.len(), 2);
    }

    /// Groups can be built iteratively: `Node` items (leaves and subgroups)
    /// collect into a whole tree.
    #[test]
    fn test_collect_from_nodes_including_groups() {
        use crate::many_errors::Subgroup;

        let mut inner = ManyErrors::<&str, Inner>::new();
        inner.push("x", Inner::A);

        let nodes: alloc::vec::Vec<Node<&str, Inner>> = alloc::vec![
            Node::from(("leaf", Inner::B)),
            Subgroup::new("region", inner).into(),
        ];
        let errs: ManyErrors<&str, Inner> = nodes.into_iter().collect();
        assert_eq!(errs.len(), 2);
        assert_eq!(
            errs.to_string(),
            "2 errors: leaf: InnerB; region (x: InnerA)"
        );
    }

    #[test]
    fn test_extend_from_nodes() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.extend([Node::from(("a", Inner::A)), Node::from(("b", Inner::B))]);
        assert_eq!(e.len(), 2);
    }

    /// `push_node` is public and accepts anything `Into<Node>`.
    #[test]
    fn test_push_node_accepts_into_node() {
        use crate::many_errors::Subgroup;

        let mut e = ManyErrors::<&str, Inner>::new();
        e.push_node(("tuple", Inner::A));
        e.push_node(WithContext::new("pair", Inner::B));
        let mut inner = ManyErrors::new();
        inner.push("x", Inner::A);
        e.push_node(Subgroup::new("group", inner));
        assert_eq!(e.len(), 3);
    }

    /// Pushes an empty group through `push_node`, `push_group`, `extend` and `into_group`; none of them adds a node, so the aggregate stays empty.
    #[test]
    fn test_empty_groups_are_skipped() {
        use crate::many_errors::Subgroup;

        let mut e = ManyErrors::<&str, Inner>::new();
        e.push_node(Subgroup::new("a", ManyErrors::new()));
        e.push_group("b", ManyErrors::new());
        e.extend([Node::Group(Subgroup::new("c", ManyErrors::new()))]);
        assert!(e.is_empty());
        assert!(e.into_result(()).is_ok());
        assert!(ManyErrors::<&str, Inner>::new().into_group("d").is_empty());
    }

    #[test]
    fn test_iter_none() {
        let e = ManyErrors::<&str, Inner>::new();
        assert_eq!(e.iter().count(), 0);
    }

    #[test]
    fn test_iter_one() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        let items: alloc::vec::Vec<_> = e.iter().collect();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].as_leaf().unwrap().context, "a");
    }

    #[test]
    fn test_iter_many() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        e.push("b", Inner::A);
        let ctxs: alloc::vec::Vec<_> = e.iter().map(|n| n.as_leaf().unwrap().context).collect();
        assert_eq!(ctxs, ["a", "b"]);
    }

    #[test]
    fn test_into_iter_ref() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        e.push("b", Inner::A);
        let mut ctxs = alloc::vec::Vec::new();
        for n in &e {
            ctxs.push(n.as_leaf().unwrap().context);
        }
        assert_eq!(ctxs, ["a", "b"]);
    }

    #[test]
    fn test_io_errors_via_collect() {
        let paths = ["missing.txt", "also_missing.txt"];
        let errs: ManyErrors<&str, io::Error> = paths
            .iter()
            .filter_map(|p| std::fs::read(p).err().map(|e| WithContext::new(*p, e)))
            .collect();
        assert_eq!(errs.len(), 2);
    }

    #[test]
    fn test_into_iter_owned() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        e.push("b", Inner::B);
        // Moves each node out — no borrow of `e` afterwards.
        let ctxs: alloc::vec::Vec<_> = e
            .into_iter()
            .map(|n| n.as_leaf().unwrap().context)
            .collect();
        assert_eq!(ctxs, ["a", "b"]);
    }

    #[test]
    fn test_into_iter_owned_one_and_none() {
        let one = {
            let mut e = ManyErrors::<&str, Inner>::new();
            e.push("solo", Inner::A);
            e
        };
        assert_eq!(one.into_iter().count(), 1);

        let none = ManyErrors::<&str, Inner>::new();
        assert_eq!(none.into_iter().count(), 0);
    }

    #[test]
    fn test_iter_mut_mutates_in_place() {
        let mut e = ManyErrors::<&str, Inner>::new();
        e.push("a", Inner::A);
        e.push("b", Inner::A);

        for node in &mut e {
            if let Node::Leaf(w) = node {
                w.context = "patched";
            }
        }

        let ctxs: alloc::vec::Vec<_> = e.iter().map(|n| n.as_leaf().unwrap().context).collect();
        assert_eq!(ctxs, ["patched", "patched"]);
    }
}
