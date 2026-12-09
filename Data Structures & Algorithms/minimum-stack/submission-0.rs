struct MinStack {
    s: Vec<(i32, i32)>,
}

impl MinStack {
    pub fn new() -> Self {
        Self { s: Vec::default() }
    }

    pub fn push(&mut self, val: i32) {
        if self.s.is_empty() {
            self.s.push((val, val));
        } else {
            let (_, min) = self.s.last().unwrap();
            self.s.push((val, val.min(*min)));
        }
    }

    pub fn pop(&mut self) {
        self.s.pop().unwrap();
    }

    pub fn top(&self) -> i32 {
        (*self.s.last().unwrap()).0
    }

    pub fn get_min(&self) -> i32 {
        (*self.s.last().unwrap()).1
    }
}