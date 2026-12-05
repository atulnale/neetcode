impl Solution {
    pub fn cal_points(operations: Vec<String>) -> i32 {
        let mut stack: Vec<i32> = Vec::new();
        for ele in operations.iter() {
            match ele.as_str() {
                "+" => {
                    let num1 = stack[stack.len() - 1];
                    let num2 = stack[stack.len() - 2];
                    stack.push(num1 + num2);
                }
                "D" => {
                    stack.push(stack[stack.len() - 1] * 2);
                }
                "C" => {
                    stack.pop();
                }
                _ => stack.push(ele.parse::<i32>().unwrap()),
            }
        }
        stack.iter().sum()
    }
}