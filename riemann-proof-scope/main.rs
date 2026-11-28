fn euler(n: u32) -> u64 {
    let n = u64::from(n);
    n * n + n + 41
}

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut divisor = 2;
    while divisor <= n / divisor {
        if n % divisor == 0 {
            return false;
        }
        divisor += 1;
    }
    true
}

fn main() {
    assert!((0..40).all(|n| is_prime(euler(n))));
    assert_eq!(euler(40), 41 * 41);
    assert!(!is_prime(euler(40)));
}
