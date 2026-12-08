use std::num::NonZeroU32;

fn gcd(mut p: u32, mut q: u32) -> u32 {
    while q != 0 {
        (p, q) = (q, p % q);
    }
    p
}

fn can_meet(a: u32, p: NonZeroU32, b: u32, q: NonZeroU32) -> bool {
    let d = gcd(p.get(), q.get());
    a % d == b % d
}

fn main() {
    let period = |p| NonZeroU32::new(p).unwrap();
    assert!(can_meet(1, period(6), 3, period(10)));
    assert!(!can_meet(1, period(6), 4, period(10)));
    let matches: Vec<_> = (0..90).filter(|t| t % 6 == 1 && t % 10 == 3).collect();
    assert_eq!(matches, [13, 43, 73]);

    // The product always resets both clocks, so it bounds an exact timetable.
    for p in 1_u32..=24 {
        for q in 1_u32..=24 {
            let mut visited = vec![false; (p * q) as usize];
            for t in 0..p * q {
                let index = (t % p) * q + t % q;
                visited[index as usize] = true;
            }
            for a in 0..p {
                for b in 0..q {
                    let observed = visited[(a * q + b) as usize];
                    assert_eq!(can_meet(a, period(p), b, period(q)), observed);
                }
            }
        }
    }

    // The compatibility test needs no signed subtraction or period product.
    let big = period(u32::MAX);
    assert!(can_meet(0, big, u32::MAX, big));
    assert!(!can_meet(1, big, 0, big));
    assert!(can_meet(1, period(1), u32::MAX, big));
}
