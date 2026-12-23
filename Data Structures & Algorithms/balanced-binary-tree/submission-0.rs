// Definition for a binary tree node.
// #[derive(Debug, PartialEq, Eq)]
// pub struct TreeNode {
//     pub val: i32,
//     pub left: Option<Rc<RefCell<TreeNode>>>,
//     pub right: Option<Rc<RefCell<TreeNode>>>,
// }
//
// impl TreeNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         TreeNode {
//             val,
//             left: None,
//             right: None,
//         }
//     }
// }

use std::rc::Rc;
use std::cell::RefCell;

impl Solution {
    fn getHeight(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        if let Some(node) = root {
            let node = node.borrow();
            let lh = Self::getHeight(node.left.clone());
            let rh = Self::getHeight(node.right.clone());
            return lh.max(rh) + 1;
        } else {
            return 0;
        }
    }
    pub fn is_balanced(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        if let Some(node) = root {
            let node = node.borrow();
            let l = Self::getHeight(node.left.clone());
            let r = Self::getHeight(node.right.clone());
            let res = (r - l).abs() <= 1;
            return res
                && Self::is_balanced(node.left.clone())
                && Self::is_balanced(node.right.clone());
        } else {
            true
        }
    }
}
