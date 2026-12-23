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
    pub fn is_same_tree(
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> bool {
        match (p, q) {
            (None, None) => return true,
            (None, Some(_)) | (Some(_), None) => return false,
            (Some(pn), Some(qn)) => {
                let pn = pn.borrow();
                let qn = qn.borrow();
                return pn.val == qn.val
                    && Self::is_same_tree(pn.left.clone(), qn.left.clone())
                    && Self::is_same_tree(pn.right.clone(), qn.right.clone());
            }
        }
    }
}
