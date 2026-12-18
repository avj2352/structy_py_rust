/// Tests primality in O(sqrt(n)) time and O(1) extra space.
pub fn is_prime(n: i64) -> bool {
    if n < 2 {
        return false;
    }
    if n % 2 == 0 {
        return n == 2;
    }
    // Every composite number has a factor at or below its square root.
    (3..=n.isqrt()).step_by(2).all(|factor| n % factor != 0)
}

#[test]
fn handles_small_numbers_and_perfect_squares() {
    for n in [-7, 0, 1, 4, 15, 49] {
        assert!(!is_prime(n), "{n}");
    }
    for n in [2, 3, 5, 97] {
        assert!(is_prime(n), "{n}");
    }
}
