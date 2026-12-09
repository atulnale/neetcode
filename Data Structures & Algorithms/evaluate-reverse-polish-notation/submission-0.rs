
impl Solution {
    pub fn eval_rpn(tokens: Vec<String>) -> i32 {
        let mut stack: Vec<i32> = Vec::new();
        for ele in tokens.iter() {
            match ele.as_str() {
                "-" => {
                    let num1 = stack.pop().unwrap();
                    let num2 = stack.pop().unwrap();
                    stack.push(num2 - num1);
                }
                "+" => {
                    let num1 = stack.pop().unwrap();
                    let num2 = stack.pop().unwrap();
                    stack.push(num2 + num1);
                }
                "*" => {
                    let num1 = stack.pop().unwrap();
                    let num2 = stack.pop().unwrap();
                    stack.push(num2 * num1);
                }
                "/" => {
                    let num1 = stack.pop().unwrap();
                    let num2 = stack.pop().unwrap();
                    stack.push(num2 / num1);
                }
                _ => stack.push(ele.parse::<i32>().unwrap()),
            }
        }

        stack.pop().unwrap()
    }
}