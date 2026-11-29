fn first_true(mut lo: u32, mut hi: u32, test: impl Fn(u32) -> bool) -> u32 {
    assert!(lo <= hi);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if test(mid) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

fn main() {
    let hi = u32::MAX;
    let lo = hi - 5;
    assert_eq!(lo.checked_add(hi), None);
    assert_eq!(lo.wrapping_add(hi) / 2, 2_147_483_644);
    assert_eq!(lo.midpoint(hi), hi - 3);
    assert_eq!(first_true(lo, hi, |i| i >= hi - 1), hi - 1);
    assert_eq!(first_true(lo, hi, |_| false), hi);
    assert_eq!(first_true(hi, hi, |_| panic!("empty interval")), hi);

    for start in [0, u32::MAX - 255] {
        for width in 0..=255 {
            let end = start + width;
            for cut in start..=end {
                assert_eq!(first_true(start, end, |i| i >= cut), cut);
            }
        }
    }
}
