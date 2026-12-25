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
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        let l = p.unwrap().borrow().val;
        let r = q.unwrap().borrow().val;

        fn helper(root: Option<Rc<RefCell<TreeNode>>>, l: i32, r: i32) -> Option<Rc<RefCell<TreeNode>>> {
            if let Some(n) = root {
                let node = n.borrow();
                if l<=node.val && node.val <= r {
                    drop(node);
                    return Some(n)
                }
                if l<node.val && r< node.val {
                    return helper(node.left.clone(), l, r);
                } else {
                    return helper(node.right.clone(), l, r);
                }
            }
            None
        }
        helper(root, l.min(r), l.max(r))
    }
}