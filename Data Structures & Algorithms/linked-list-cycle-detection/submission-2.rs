// Definition for singly-linked list.
// #[derive(PartialEq, Eq, Clone, Debug)]
// pub struct ListNode {
//     pub val: i32,
//     pub next: *mut ListNode,
// }
//
// impl ListNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         ListNode { next: std::ptr::null_mut(), val }
//     }
// }

impl Solution {
    pub fn has_cycle(head: *mut ListNode) -> bool {
        unsafe {
            if head.is_null() {
                return false;
            }
            let mut slow: *const ListNode = head;
            let mut fast: *const ListNode = head;
            while !(*fast).next.is_null() && !(*(*fast).next).next.is_null() {
                slow = (*slow).next;
                fast = (*(*fast).next).next;
                if std::ptr::eq(slow, fast) {
                    return true;
                }
            }
            return false;
        }
    }
}