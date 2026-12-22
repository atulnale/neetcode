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
    pub fn diameter_of_binary_tree(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn helper(root: Option<Rc<RefCell<TreeNode>>>, height: i32) -> (i32, i32) {
            if let Some(node) = root {
                let node = node.borrow();
                let (lh, ld) = helper(node.left.clone(), height);
                let (rh, rd) = helper(node.right.clone(), height);
                let h = lh.max(rh) + 1;
                let d = (lh + rh).max(ld).max(rd);
                return (h,d);
            } else {
                return (0,0);
            }
        }
        let (h,d ) = helper(root.clone(), 0);
        d
    }
}