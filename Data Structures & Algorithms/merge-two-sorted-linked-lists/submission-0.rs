// Definition for singly-linked list.
// #[derive(PartialEq, Eq, Clone, Debug)]
// pub struct ListNode {
//     pub val: i32,
//     pub next: Option<Box<ListNode>>,
// }
//
// impl ListNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         ListNode { next: None, val }
//     }
// }

impl Solution {
    pub fn merge_two_lists(
        mut list1: Option<Box<ListNode>>,
        mut list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut head = ListNode {
            val: -1,
            next: None,
        };
        let mut curr = &mut head;

        while list1.is_some() || list2.is_some() {
            let num1 = list1.as_deref().map_or(i32::MAX, |node| node.val);
            let num2 = list2.as_deref().map_or(i32::MAX, |node| node.val);
            if num1 < num2 {
                curr.next = list1;
                curr = curr.next.as_deref_mut().unwrap();
                list1 = curr.next.take();
            } else {
                curr.next = list2;
                curr = curr.next.as_deref_mut().unwrap();
                list2 = curr.next.take();
            }
        }

        if list1.is_some() {
            curr.next = list1;
        }
        if list2.is_some() {
            curr.next = list2;
        }

        head.next
    }
}
