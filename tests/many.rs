//! The `ManyErrors` model and the `ResultIteratorExt` collectors.
#![cfg(feature = "alloc")]

mod common;

use errortools::{
    Ascii, Bullets, ErrorExt, Joined, List, ManyErrors, Node, ResultIteratorExt, Tree, Unicode,
};

use common::{Msg, msg};

/// Returns the texts of the leaves of `errors`, depth first.
fn leaf_texts<L>(errors: &ManyErrors<Msg, L>) -> Vec<&'static str> {
    errors.leaves().map(|leaf| leaf.text).collect()
}

/// Builds a flat collection with one leaf per text.
fn flat(texts: &[&'static str]) -> ManyErrors<Msg, &'static str> {
    texts.iter().map(|text| msg(&[text])).collect()
}

/// 1. Push leaves "a" and "b".
/// 2. Push a group with leaves "c", "d" and "e".
/// 3. Expect `len()` 5 and `is_empty()` false.
#[test]
fn len_counts_leaves_recursively() {
    let mut errors = flat(&["a", "b"]);
    errors.push_group("group", flat(&["c", "d", "e"]));

    assert_eq!(errors.len(), 5);
    assert!(!errors.is_empty());
}

/// 1. Push an empty group with `push_group`.
/// 2. Push an empty group with `push_node`.
/// 3. Expect no nodes, `len()` 0 and `is_empty()` true.
#[test]
fn empty_group_ignored() {
    let mut errors = ManyErrors::<Msg, &str>::default();
    errors.push_group("first", ManyErrors::default());
    errors.push_node(Node::Group("second", ManyErrors::default()));

    assert_eq!(errors.nodes().count(), 0);
    assert_eq!(errors.len(), 0);
    assert!(errors.is_empty());
}

/// 1. Build `ManyErrors::new()` with no type annotation.
/// 2. Push an `io::Error`.
/// 3. Expect `len()` 1.
#[test]
fn new_infers_without_annotations() {
    let mut errors = ManyErrors::new();
    errors.push(std::io::Error::other("x"));

    assert_eq!(errors.len(), 1);
}

/// 1. Check `Ok(1)` and expect `Some(1)`.
/// 2. Check `Err("bad")` and expect `None`.
/// 3. Expect the leaves to be `["bad"]`.
#[test]
fn check_records_err_returns_ok() {
    let mut errors = ManyErrors::new();

    assert_eq!(errors.check(Ok::<_, Msg>(1)), Some(1));
    assert_eq!(errors.check(Err::<i32, _>(msg(&["bad"]))), None);
    assert_eq!(leaf_texts(&errors), ["bad"]);
}

/// 1. Collect only `Ok` items with `collect_all` and expect `Ok` with all values.
/// 2. Collect a mix with `collect_all` and expect `Err` with every error, in order.
#[test]
fn collect_all_ok_and_err() {
    let all_ok: Result<Vec<i32>, ManyErrors<Msg>> = [Ok(1), Ok(2)].into_iter().collect_all();
    assert_eq!(all_ok.unwrap(), [1, 2]);

    let mixed: Result<Vec<i32>, ManyErrors<Msg>> =
        [Ok(1), Err(msg(&["a"])), Ok(2), Err(msg(&["b"]))]
            .into_iter()
            .collect_all();
    assert_eq!(leaf_texts(&mixed.unwrap_err()), ["a", "b"]);
}

/// 1. Partition a mix of `Ok` and `Err` items with `partition_results`.
/// 2. Expect every `Ok` value and every error, each in order.
#[test]
fn partition_results_splits() {
    let (values, errors): (Vec<i32>, _) = [Ok(1), Err(msg(&["a"])), Ok(2), Err(msg(&["b"]))]
        .into_iter()
        .partition_results();

    assert_eq!(values, [1, 2]);
    assert_eq!(leaf_texts(&errors), ["a", "b"]);
}

/// 1. Push leaf "a".
/// 2. Push a group with leaf "b" and a nested group with leaf "c".
/// 3. Push leaf "d".
/// 4. Expect the leaves `["a", "b", "c", "d"]` and `len()` 4.
#[test]
fn leaves_depth_first_order() {
    let mut inner = flat(&["b"]);
    inner.push_group("nested", flat(&["c"]));

    let mut errors = flat(&["a"]);
    errors.push_group("outer", inner);
    errors.push(msg(&["d"]));

    assert_eq!(leaf_texts(&errors), ["a", "b", "c", "d"]);
    assert_eq!(errors.len(), 4);
}

/// 1. Extend a collection holding leaf "a" with leaf "b".
/// 2. Expect `Debug` to list both leaves.
/// 3. Iterate it by reference and expect two leaves.
/// 4. Iterate it by value and expect the texts `["a", "b"]`.
#[test]
fn extend_debug_and_into_iter() {
    let mut errors = flat(&["a"]);
    errors.extend([msg(&["b"])]);

    assert_eq!(
        format!("{errors:?}"),
        r#"[Leaf(Msg { text: "a", source: None }), Leaf(Msg { text: "b", source: None })]"#
    );

    let mut borrowed = 0;
    for node in &errors {
        assert!(matches!(node, Node::Leaf(_)));
        borrowed += 1;
    }
    assert_eq!(borrowed, 2);

    let owned: Vec<&str> = errors
        .into_iter()
        .map(|node| match node {
            Node::Leaf(leaf) => leaf.text,
            Node::Group(label, _) => label,
        })
        .collect();
    assert_eq!(owned, ["a", "b"]);
}

/// 1. Call `into_result` on an empty collection and expect `Ok`.
/// 2. Call `into_result` on a collection with one leaf and expect `Err` holding it.
#[test]
fn into_result_err_iff_nonempty() {
    assert_eq!(ManyErrors::<Msg>::new().into_result(1).ok(), Some(1));

    let errors = flat(&["a"]).into_result(1).unwrap_err();
    assert_eq!(leaf_texts(&errors), ["a"]);
}

static_assertions::assert_impl_all!(
    ManyErrors<std::fmt::Error>: Clone, PartialEq, Eq, std::hash::Hash, std::fmt::Debug, Default
);
static_assertions::assert_impl_all!(
    Node<std::fmt::Error>: Clone, PartialEq, Eq, std::hash::Hash, std::fmt::Debug
);

/// Renders `errors` with `Tree`, `List` and `Bullets`, each paired with its name.
fn render_multi_line<L: std::fmt::Display + std::fmt::Debug>(
    errors: &ManyErrors<Msg, L>,
) -> [(&'static str, String); 3] {
    [
        ("tree", errors.formatted::<Tree>().to_string()),
        ("list", errors.formatted::<List>().to_string()),
        ("bullets", errors.formatted::<Bullets>().to_string()),
    ]
}

/// 1. Push leaves `"first\r\nsecond"` and `"other"`.
/// 2. Render with `Tree`, `List` and `Bullets` and expect no `\r`.
/// 3. Render with `Joined` and expect the escaped `\r\n`.
#[test]
fn crlf_leaf_breaks_line_or_escapes() {
    let errors = flat(&["first\r\nsecond", "other"]);

    for (name, rendered) in render_multi_line(&errors) {
        assert!(!rendered.contains('\r'), "Test case: {name}: {rendered:?}");
    }
    assert_eq!(
        errors.formatted::<Joined>().to_string(),
        r"2 errors: first\r\nsecond; other"
    );
}

/// 1. Render a nested collection through `Display` and `Tree` with width, fill and alternate flags.
/// 2. Expect the same text as without flags.
#[test]
fn formatter_flags_ignored() {
    let mut errors = flat(&["a"]);
    errors.push_group("g", flat(&["b", "c"]));
    let tree = errors.formatted::<Tree>();

    assert_eq!(format!("{errors:-^60}"), errors.to_string());
    assert_eq!(format!("{tree:>60}"), tree.to_string());
    assert_eq!(format!("{tree:#}"), tree.to_string());
}

/// 1. Push a group with an empty label and two leaves, and one with an empty label and one leaf.
/// 2. Render with every strategy.
/// 3. Expect no space or `: ` where the label would be.
#[test]
fn empty_label_leaves_no_separator() {
    let mut errors = ManyErrors::default();
    errors.push_group("", flat(&["a", "b"]));
    errors.push_group("", flat(&["c"]));

    assert_eq!(errors.to_string(), "3 errors: (2 errors: a; b); c");
    assert_eq!(
        errors.formatted::<Tree>().to_string(),
        "3 errors:\n├─ (2 errors):\n│  ├─ a\n│  └─ b\n└─ c"
    );
    assert_eq!(
        errors.formatted::<List>().to_string(),
        "3 errors:\n1. (2 errors):\n   1. a\n   2. b\n2. c"
    );
    assert_eq!(
        errors.formatted::<Bullets>().to_string(),
        "3 errors:\n  • (2 errors):\n    • a\n    • b\n  • c"
    );
}

/// 1. Push a group labelled `"top\nlabel"` with two leaves, then a leaf.
/// 2. Render with every multi-line strategy and expect the label's second line under its first character.
/// 3. Render with `Joined` and expect the label escaped.
#[test]
fn multi_line_label_aligns_or_escapes() {
    struct TestCase {
        name: &'static str,
        rendered: String,
        expected: &'static str,
    }

    let mut errors = ManyErrors::default();
    errors.push_group("top\nlabel", flat(&["a", "b"]));
    errors.push(msg(&["c"]));

    let test_cases = [
        TestCase {
            name: "tree",
            rendered: errors.formatted::<Tree>().to_string(),
            expected: "3 errors:\n├─ top\n│  label (2 errors):\n│  ├─ a\n│  └─ b\n└─ c",
        },
        TestCase {
            name: "list",
            rendered: errors.formatted::<List>().to_string(),
            expected: "3 errors:\n1. top\n   label (2 errors):\n   1. a\n   2. b\n2. c",
        },
        TestCase {
            name: "bullets",
            rendered: errors.formatted::<Bullets>().to_string(),
            expected: "3 errors:\n  • top\n    label (2 errors):\n    • a\n    • b\n  • c",
        },
        TestCase {
            name: "joined",
            rendered: errors.formatted::<Joined>().to_string(),
            expected: r"3 errors: top\nlabel (2 errors: a; b); c",
        },
    ];

    for test_case in test_cases {
        assert_eq!(
            test_case.rendered, test_case.expected,
            "Test case: {}",
            test_case.name
        );
    }
}

/// 1. Push ten leaves, then a leaf `"l1\nl2"`.
/// 2. Render with `List`.
/// 3. Expect the whole rendering, with `l2` under the text after `11. `.
#[test]
fn list_aligns_after_wide_marker() {
    let mut errors = flat(&["k"; 10]);
    errors.push(msg(&["l1\nl2"]));

    let rendered = errors.formatted::<List>().to_string();

    assert_eq!(
        rendered,
        "11 errors:\n1. k\n2. k\n3. k\n4. k\n5. k\n6. k\n7. k\n8. k\n9. k\n10. k\n11. l1\n    l2",
        "continuation line should align with the text after the widest marker `11. `"
    );
}

/// 1. Push a group `"outer"` holding only a group `"inner"` with two leaves.
/// 2. Render with `Tree` and `Joined`.
/// 3. Expect `outer: ` inline before the inner group.
#[test]
fn single_child_group_inlines_nested_group() {
    let mut outer = ManyErrors::default();
    outer.push_group("inner", flat(&["a", "b"]));
    let mut errors = ManyErrors::default();
    errors.push_group("outer", outer);

    assert_eq!(
        errors.formatted::<Tree>().to_string(),
        "2 errors:\n└─ outer: inner (2 errors):\n   ├─ a\n   └─ b"
    );
    assert_eq!(
        errors.to_string(),
        "2 errors: outer: inner (2 errors: a; b)"
    );
}

/// Format `Tree<Ascii>` and the default `Tree` with `Debug` and expect the glyph type.
#[test]
fn tree_debug_names_glyphs() {
    assert_eq!(format!("{:?}", Tree::<Ascii>::default()), "Tree(Ascii)");
    assert_eq!(format!("{:?}", Tree::<Unicode>::default()), "Tree(Unicode)");
}
