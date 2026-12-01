impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> bool {
        let mut l = 0;
        let mut r = nums.len() - 1;

        while l <= r {
            let m = l + (r - l) / 2;
            if nums[m] == target {
                return true;
            }
            if nums[m] == nums[l] && nums[m] == nums[r] {
                l += 1;
                if r == 0 {
                    break;
                }
                r -= 1;
                continue;
            }
            if nums[l] <= nums[m] {
                if nums[l] <= target && target <= nums[m] {
                    if r == 0 {
                        break;
                    }
                    r = m - 1;
                } else {
                    l = m + 1;
                }
            } else {
                if nums[m] <= target && target <= nums[r] {
                    l = m + 1;
                } else {
                    if r == 0 {
                        break;
                    }
                    r = m - 1;
                }
            }
        }

        false
    }
}