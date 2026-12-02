

impl Solution {
    pub fn split_array(nums: Vec<i32>, k: i32) -> i32 {
        let mut l = i32::MIN;
        let mut r = 1;

        for ele in nums.iter() {
            l = l.max(*ele);
            r = r + *ele;
        }

        while l < r {
            let m = l + (r - l) / 2;
            if Self::check(&nums, k, m) {
                r = m;
            } else {
                l = m + 1;
            }
        }

        r as i32 
    }

    pub fn check(nums: &Vec<i32>, k: i32, target: i32) -> bool {
        let mut split_count = 1i32;
        let mut curr_sum = 0;
        for ele in nums {
            if *ele + curr_sum > target {
                split_count += 1;
                curr_sum = 0;
            }
            if split_count > k {
                return false;
            }
            curr_sum += ele;
        }

        true
    }
}