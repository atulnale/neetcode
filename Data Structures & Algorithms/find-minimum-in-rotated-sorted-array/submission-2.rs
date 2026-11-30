impl Solution {
    pub fn find_min(nums: Vec<i32>) -> i32 {
        let mut l = 0;
        let mut r = nums.len() - 1;
        let mut ans = i32::MAX;
        while l <= r {
            let m = l + (r - l) / 2;
            if nums[l] <= nums[m] {
                ans = ans.min(nums[l]);
                l = m + 1;
            } else {
                ans = ans.min(nums[m]);
                r = m - 1;
            }
        }
        ans
    }
}