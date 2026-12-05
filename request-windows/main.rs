struct Prefix(Vec<u64>);

impl Prefix {
    fn new(counts: &[u64]) -> Option<Self> {
        let mut sums = vec![0];
        let mut total = 0_u64;
        for &count in counts {
            total = total.checked_add(count)?;
            sums.push(total);
        }
        Some(Self(sums))
    }

    fn count(&self, start: usize, end: usize) -> Option<u64> {
        if start > end {
            return None;
        }
        let before = self.0.get(start)?;
        let through = self.0.get(end)?;
        Some(through - before)
    }
}

fn main() {
    let p = Prefix::new(&[4, 0, 7, 3, 2]).unwrap();
    assert_eq!(p.0, [0, 4, 4, 11, 14, 16]);
    assert_eq!(p.count(1, 4), Some(10));
    assert_eq!(p.count(1, 2), Some(0));
    assert_eq!(p.count(4, 4), Some(0));
    assert_eq!(p.count(2, 1), None);
    assert_eq!(p.count(1, 6), None);
    assert_eq!(Prefix::new(&[]).unwrap().count(0, 0), Some(0));
    assert_eq!(
        Prefix::new(&[u64::MAX, 0]).unwrap().count(0, 2),
        Some(u64::MAX)
    );
    assert!(Prefix::new(&[u64::MAX, 1]).is_none());

    let revised = Prefix::new(&[4, 0, 8, 3, 2]).unwrap();
    assert_eq!(revised.0, [0, 4, 4, 12, 15, 17]);
    assert_eq!(revised.count(1, 4), Some(11));

    // Exhaust all six-minute logs on a small alphabet and every valid window.
    for mut pattern in 0..3_u32.pow(6) {
        let counts = std::array::from_fn::<u64, 6, _>(|_| {
            let count = [0, 1, 7][(pattern % 3) as usize];
            pattern /= 3;
            count
        });
        let p = Prefix::new(&counts).unwrap();
        for start in 0..=counts.len() {
            for end in start..=counts.len() {
                assert_eq!(p.count(start, end), Some(counts[start..end].iter().sum()));
            }
        }
    }
}
