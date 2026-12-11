struct StockSpanner {
    stack: Vec<(i32, i32)>,
    counter: i32,
}

impl StockSpanner {
    pub fn new() -> Self {
        Self {
            stack: Vec::default(),
            counter: 0,
        }
    }

    pub fn next(&mut self, price: i32) -> i32 {
        while !self.stack.is_empty() && self.stack.last().unwrap().0 <= price {
            self.stack.pop();
        }
        self.counter += 1;
        let ans = if self.stack.is_empty() {
            self.counter
        } else {
            self.counter - self.stack.last().unwrap().1
        };
        self.stack.push((price, self.counter));
        ans
    }
}