use std::collections::HashMap;
struct Node {
    value: String,
    timestamp: i32,
}
struct TimeMap {
    map: HashMap<String, Vec<Node>>,
}

impl TimeMap {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    fn set(&mut self, key: String, value: String, timestamp: i32) {
        let list = self.map.entry(key).or_default();
        list.push(Node { value, timestamp });
    }

    fn get(&self, key: String, timestamp: i32) -> String {
        let list = self.map.get(&key).map(Vec::as_slice).unwrap_or(&[]);
        if list.len() == 0 {
            return "".into();
        }
        let mut l = 0;
        let mut r = list.len();

        while l < r {
            let m = l + (r - l) / 2;
            let ele = list.get(m).unwrap();
            if ele.timestamp <= timestamp {
                l = m + 1;
            } else {
                r = m;
            }
        }
        if r == 0 {
            return "".to_string()
        }
        list.get(r - 1).unwrap().value.to_string()
    }
}