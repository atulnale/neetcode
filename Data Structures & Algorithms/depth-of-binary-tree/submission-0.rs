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
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn helper(root: Option<Rc<RefCell<TreeNode>>>, height: i32) -> i32 {
            if let Some(node) = root {
                let node = node.borrow();
                let l_height = helper(node.left.clone(), height + 1);
                let r_height = helper(node.right.clone(), height + 1);
                return l_height.max(r_height);
            } else {
                return height;
            }
        }
        return helper(root.clone(), 0);
    }
}
