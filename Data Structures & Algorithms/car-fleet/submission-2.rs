impl Solution {
    pub fn car_fleet(target: i32, position: Vec<i32>, speed: Vec<i32>) -> i32 {
        let mut arr: Vec<(i32, i32)> = position.into_iter().zip(speed.into_iter()).collect();
        arr.sort_unstable_by(|a, b| b.0.cmp(&a.0));
        let mut stack: Vec<(i32, i32)> = Vec::new();
        for (p, s) in arr {
            stack.push((p, s));
            if stack.len() > 1 {
                let f1 = stack.pop().unwrap();
                let f2 = stack.pop().unwrap();
                let t1 = (target as f64 - f1.0 as f64) / (f1.1 as f64);
                let t2 = (target as f64 - f2.0 as f64) / (f2.1 as f64);
                if t1 <= t2 {
                    stack.push(f2);
                } else {
                    stack.push(f2);
                    stack.push(f1);
                }
            }
        }
        stack.len() as i32
    }
}