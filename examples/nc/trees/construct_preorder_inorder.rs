#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

pub fn build_tree(preorder: &[i32], inorder: &[i32]) -> Option<Box<TreeNode>> {
    // Empty slice => None, otherwise split off the root.
    let (&val, rest) = preorder.split_first()?;
    let idx = inorder.iter().position(|&x| x == val)?; // can't be None for valid input

    Some(Box::new(TreeNode {
        val,
        left: build_tree(&rest[..idx], &inorder[..idx]),
        right: build_tree(&rest[idx..], &inorder[idx + 1..]),
    }))
}

fn node(val: i32, left: Option<Box<TreeNode>>, right: Option<Box<TreeNode>>) -> Option<Box<TreeNode>> {
    Some(Box::new(TreeNode { val, left, right }))
}

fn main() {
    // Example 1: 3 -> (9, 20 -> (15, 7))
    let tree = build_tree(&[3, 9, 20, 15, 7], &[9, 3, 15, 20, 7]);
    let expected = node(
        3,
        node(9, None, None),
        node(20, node(15, None, None), node(7, None, None)),
    );
    assert_eq!(tree, expected);

    // Example 2: single node
    assert_eq!(build_tree(&[-1], &[-1]), node(-1, None, None));

    // Empty input
    assert_eq!(build_tree(&[], &[]), None);

    // Left-skewed
    assert_eq!(
        build_tree(&[1, 2, 3], &[3, 2, 1]),
        node(1, node(2, node(3, None, None), None), None)
    );

    // Right-skewed
    assert_eq!(
        build_tree(&[1, 2, 3], &[1, 2, 3]),
        node(1, None, node(2, None, node(3, None, None)))
    );

    println!("All tests passed");
}