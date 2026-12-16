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
    pub fn reorder_list(head: &mut Option<Box<ListNode>>) {
        if head.is_none() {
            return;
        }
        let mut slow = head.as_ref();
        let mut fast = head.as_ref();
        let mut mid = 0;
        while let Some(next_node) = fast {
            if let Some(next) = next_node.next.as_ref() {
                slow = slow.unwrap().next.as_ref();
                fast = next.next.as_ref();
                mid += 1;
            } else {
                break;
            }
        }
        let mut sp = head.as_mut();
        for i in 0..mid {
            sp = sp.unwrap().next.as_mut();
        }
        let mut h2 = Solution::reverse(sp.unwrap().next.take());

        let mut curr = head.as_mut();

        while let Some(node) = curr {
            if h2.is_none() {
                break;
            }
            let next = node.next.take();
            let mut hnext = h2.as_mut().unwrap().next.take();
            node.next = h2.take();
            node.next.as_mut().unwrap().next = next;
            curr = node.next.as_mut().unwrap().next.as_mut();
            h2 = hnext.take();
        }
    }

    pub fn reverse(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut prev = None;
        let mut curr = head;
        while let Some(mut node) = curr {
            curr = node.next.take();
            node.next = prev;
            prev = Some(node);
        }
        prev
    }
}
