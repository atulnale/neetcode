impl Solution {
    pub fn asteroid_collision(asteroids: Vec<i32>) -> Vec<i32> {
        let mut stack: Vec<i32> = Vec::new();

        for &ele in asteroids.iter() {
            if ele > 0 {
                stack.push(ele);
            } else {
                while true {
                    if stack.is_empty() {
                        stack.push(ele);
                        break;
                    }
                    let last = stack.pop().unwrap();
                    if last < 0 {
                        stack.push(last);
                        stack.push(ele);
                        break;
                    } else if last < ele.abs() {
                        continue;
                    } else if last == ele.abs() {
                        break;
                    } else {
                        stack.push(last);
                        break;
                    }
                }
            }
        }

        stack
    }
}