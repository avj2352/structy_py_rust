/// Finds the maximum in O(n) time and O(1) extra space.
/// An empty slice returns negative infinity, matching the Python solution.
pub fn max_value(nums: &[f64]) -> f64 {
    nums.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}

#[test]
fn handles_positive_negative_fractional_and_empty_inputs() {
    assert_eq!(max_value(&[4.0, 7.0, 2.0, 8.0, 10.0, 9.0]), 10.0);
    assert_eq!(max_value(&[10.0, 5.0, 40.0, 40.3]), 40.3);
    assert_eq!(max_value(&[-5.0, -2.0, -1.0, -11.0]), -1.0);
    assert_eq!(max_value(&[]), f64::NEG_INFINITY);
}
