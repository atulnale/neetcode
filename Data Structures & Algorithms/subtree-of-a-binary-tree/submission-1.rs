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
    pub fn is_subtree(
        root: Option<Rc<RefCell<TreeNode>>>,
        sub_root: Option<Rc<RefCell<TreeNode>>>,
    ) -> bool {
        match (root, sub_root) {
            (None, None) => return true,
            (Some(r), None) => return true,
            (None, Some(s)) => return false,
            (Some(ro), Some(so)) => {
                let r = ro.borrow();
                let s = so.borrow();
                let mut res = false;
                if r.val == s.val {
                    res = Self::compare(Some(ro.clone()), Some(so.clone()));
                }

                return res
                    || Self::is_subtree(r.left.clone(), Some(so.clone()))
                    || Self::is_subtree(r.right.clone(), Some(so.clone()));
            }
        }
    }

    pub fn compare(
        root: Option<Rc<RefCell<TreeNode>>>,
        sub_root: Option<Rc<RefCell<TreeNode>>>,
    ) -> bool {
        match (root, sub_root) {
            (None, None) => return true,
            (Some(_), None) => return false,
            (None, Some(_)) => return false,
            (Some(ro), Some(so)) => {
                let r = ro.borrow();
                let s = so.borrow();
                return r.val == s.val
                    && Self::compare(r.left.clone(), s.left.clone())
                    && Self::compare(r.right.clone(), s.right.clone());
            }
        }
    }
}
