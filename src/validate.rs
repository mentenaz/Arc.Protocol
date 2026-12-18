//! A depth cap on `Node` trees, checked before a `Page` ever leaves the server.
//!
//! Nesting past this depth doesn't fail cleanly in the viewer: it overflows
//! its call stack while recursively deserializing/rendering the tree, which
//! kills the whole window with no catchable error. Live bisection found that
//! floor sitting somewhere between 24 (fine) and 27 (dead) levels deep, so
//! `MAX_NODE_DEPTH` is kept well under that for margin.
//!
//! Walks the tree with an explicit stack rather than recursive calls, so a
//! pathologically deep tree can't take down this check the same way.

use crate::{Node, Page};

/// Kept well under the ~24-27 level range where the viewer's own stack
/// overflows, so there is real margin across machines and builds.
pub const MAX_NODE_DEPTH: usize = 20;

/// The deepest a `Node` tree nests; 1 for a node with no nested children.
pub fn max_depth(node: &Node) -> usize {
    let mut deepest = 1;
    let mut stack: Vec<(&Node, usize)> = vec![(node, 1)];
    while let Some((node, depth)) = stack.pop() {
        deepest = deepest.max(depth);
        for child in children_of(node) {
            stack.push((child, depth + 1));
        }
    }
    deepest
}

fn children_of(node: &Node) -> Vec<&Node> {
    match node {
        Node::Column { children } | Node::Row { children } | Node::Card { children, .. } => {
            children.iter().collect()
        }
        Node::Field { child, .. } => vec![child.as_ref()],
        Node::Tabs { tabs, .. } => tabs.iter().flat_map(|tab| tab.children.iter()).collect(),
        _ => Vec::new(),
    }
}

/// The first top-level node (by position in `page.content`) found nested
/// past `MAX_NODE_DEPTH`, if any.
pub fn check_page(page: &Page) -> Option<DepthExceeded> {
    page.content.iter().enumerate().find_map(|(index, node)| {
        let depth = max_depth(node);
        (depth > MAX_NODE_DEPTH).then_some(DepthExceeded { index, depth })
    })
}

#[derive(Debug)]
pub struct DepthExceeded {
    pub index: usize,
    pub depth: usize,
}

impl std::fmt::Display for DepthExceeded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "content[{}] nests {} levels deep, over the {}-level cap",
            self.index, self.depth, MAX_NODE_DEPTH
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Styles, TabPage};

    fn leaf() -> Node {
        Node::Text { value: "leaf".into(), muted: false }
    }

    /// `depth` cards nested inside one another, innermost holding a leaf.
    fn nested_cards(depth: usize) -> Node {
        let mut node = leaf();
        for level in 0..depth {
            node = Node::Card { title: format!("level {level}"), children: vec![node] };
        }
        node
    }

    fn page_with(content: Vec<Node>) -> Page {
        Page {
            root: String::new(),
            title: "Test".into(),
            subtitle: String::new(),
            nav: Vec::new(),
            content,
            styles: Styles::default(),
            notification: None,
        }
    }

    #[test]
    fn leaf_has_depth_one() {
        assert_eq!(max_depth(&leaf()), 1);
    }

    #[test]
    fn breadth_alone_does_not_add_depth() {
        let row = Node::Row { children: (0..500).map(|_| leaf()).collect() };
        assert_eq!(max_depth(&row), 2);
    }

    #[test]
    fn depth_counts_every_nesting_kind() {
        // Column -> Row -> Field -> Card -> Tabs -> leaf: 6 levels deep.
        let tree = Node::Column {
            children: vec![Node::Row {
                children: vec![Node::Field {
                    label: "f".into(),
                    child: Box::new(Node::Card {
                        title: "c".into(),
                        children: vec![Node::Tabs {
                            id: "t".into(),
                            tabs: vec![TabPage { label: "tab".into(), children: vec![leaf()] }],
                        }],
                    }),
                }],
            }],
        };
        assert_eq!(max_depth(&tree), 6);
    }

    #[test]
    fn exactly_at_cap_passes() {
        let page = page_with(vec![nested_cards(MAX_NODE_DEPTH - 1)]);
        assert_eq!(max_depth(&page.content[0]), MAX_NODE_DEPTH);
        assert!(check_page(&page).is_none());
    }

    #[test]
    fn one_past_cap_fails() {
        let page = page_with(vec![nested_cards(MAX_NODE_DEPTH)]);
        assert_eq!(max_depth(&page.content[0]), MAX_NODE_DEPTH + 1);
        let problem = check_page(&page).expect("should be rejected");
        assert_eq!(problem.index, 0);
        assert_eq!(problem.depth, MAX_NODE_DEPTH + 1);
    }

    #[test]
    fn reports_the_first_offending_item_by_position() {
        let page = page_with(vec![leaf(), nested_cards(MAX_NODE_DEPTH), nested_cards(MAX_NODE_DEPTH + 5)]);
        let problem = check_page(&page).expect("should be rejected");
        assert_eq!(problem.index, 1);
    }

    #[test]
    fn a_very_deep_tree_does_not_overflow_the_checker_itself() {
        // The whole point of walking with an explicit stack: checking this
        // must not blow the test's own call stack the way the viewer's
        // recursive deserialize/render path did. Kept well short of a depth
        // that would risk the *drop glue* for the tree itself recursing
        // (that part genuinely is recursive, being compiler-generated) -
        // this is about proving the checker's own walk, not stress-testing
        // `Drop`.
        let depth = 5_000;
        let problem = check_page(&page_with(vec![nested_cards(depth)])).expect("should be rejected");
        assert_eq!(problem.depth, depth + 1);
    }
}
