impl Solution {
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut stack: Vec<(i32, usize)> = Vec::new();
        let mut res = vec![0; temperatures.len()];
        for (pos, &ele) in temperatures.iter().enumerate() {
            while !stack.is_empty() && stack.last().unwrap().0 < ele {
                let (_, ind) = stack.pop().unwrap();
                res[ind] = (pos - ind) as i32;
            }
            stack.push((ele, pos));
        }
        res
    }
}