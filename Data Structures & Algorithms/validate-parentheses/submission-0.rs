impl Solution {
    pub fn is_valid(s: String) -> bool {
        let mut stack = Vec::new();
        for ele in s.chars() {
            match ele {
                '[' | '(' | '{' => {
                    stack.push(ele);
                }
                ']' => {
                    let top = stack.pop();
                    match top {
                        Some('[') => {}
                        _ => {
                            return false;
                        }
                    }
                }
                ')' => {
                    let top = stack.pop();
                    match top {
                        Some('(') => {}
                        _ => {
                            return false;
                        }
                    }
                }
                '}' => {
                    let top = stack.pop();
                    match top {
                        Some('{') => {}
                        _ => {
                            return false;
                        }
                    }
                }
                _ => {}
            }
        }
        stack.is_empty()
    }
}