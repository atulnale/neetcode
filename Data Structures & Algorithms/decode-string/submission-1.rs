impl Solution {
    pub fn decode_string(s: String) -> String {
        let mut stack: Vec<char> = Vec::new();
        for ch in s.chars() {
            if ch == ']' {
                let mut chars = Vec::new();
                while stack.last().unwrap() != &'[' {
                    chars.push(stack.pop().unwrap());
                }
                stack.pop().unwrap();
                chars.reverse();
                let mut count = Vec::new();
                while !stack.is_empty() && stack.last().unwrap().is_numeric() {
                    count.push(stack.pop().unwrap());
                }
                count.reverse();
                let count: String = count.into_iter().collect();
                let count = count.parse::<usize>().unwrap();
                let s: String = chars.into_iter().collect();
                let s = s.repeat(count);
                for c in s.chars() {
                    stack.push(c);
                }
            } else {
                stack.push(ch);
            }
        }

        let s: String = stack.into_iter().collect();
        s
    }
}