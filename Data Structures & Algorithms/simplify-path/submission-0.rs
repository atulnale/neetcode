impl Solution {
    pub fn simplify_path(path: String) -> String {
        let path: Vec<&str> = path.split("/").filter(|x| !x.is_empty()).collect();
        let mut stack: Vec<&str> = Vec::default();
        for str in path {
            match str {
                ".." => {
                    if !stack.is_empty() {
                        stack.pop();
                    }
                }
                "." => {}
                _ => {
                    stack.push(str);
                }
            }
        }
        let mut res = String::from("/");
        res.push_str(stack.join("/").as_str());
        res
    }
}