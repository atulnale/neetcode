use std::collections::VecDeque;

struct MyStack {
    q1: VecDeque<i32>,
    q2: VecDeque<i32>,
}

impl MyStack {
    pub fn new() -> Self {
        MyStack {
            q1: VecDeque::default(),
            q2: VecDeque::default(),
        }
    }

    pub fn push(&mut self, x: i32) {
        self.q2.push_back(x);
        while let Some(e) = self.q1.pop_front() {
            self.q2.push_back(e);
        }
        std::mem::swap(&mut self.q1, &mut self.q2);
    }

    pub fn pop(&mut self) -> i32 {
        self.q1.pop_front().unwrap()
    }

    pub fn top(&self) -> i32 {
        *self.q1.front().unwrap()
    }

    pub fn empty(&self) -> bool {
        self.q1.is_empty()
    }
}