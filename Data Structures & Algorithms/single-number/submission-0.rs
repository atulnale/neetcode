impl Solution {
    pub fn single_number(nums: Vec<i32>) -> i32 {
        let mut num = nums[0];
        for ele in nums.iter().skip(1) {
            num = num ^ *ele;
        }
        return num;
    }
}