#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Totals {
    ms: u64,
    n: u64,
}

impl Totals {
    fn merge(self, other: Self) -> Option<Self> {
        let ms = self.ms.checked_add(other.ms)?;
        let n = self.n.checked_add(other.n)?;
        Some(Self { ms, n })
    }

    fn measure(samples: &[u32]) -> Option<Self> {
        samples.iter().try_fold(Self::default(), |total, &ms| {
            total.merge(Self {
                ms: u64::from(ms),
                n: 1,
            })
        })
    }

    // Keep the ratio exact until the caller chooses a display precision.
    fn mean_ratio(self) -> Option<(u64, u64)> {
        (self.n > 0).then_some((self.ms, self.n))
    }
}

fn main() {
    let busy = Totals::measure(&[10; 100]).unwrap();
    let quiet = Totals::measure(&[111]).unwrap();
    let all = busy.merge(quiet).unwrap();
    assert_eq!(all.mean_ratio(), Some((1111, 101)));
    assert_eq!(all.ms, 11 * all.n);

    let reversed = Totals::measure(&[10])
        .unwrap()
        .merge(Totals::measure(&[111; 100]).unwrap())
        .unwrap();
    assert_eq!(reversed.ms, 110 * reversed.n);

    let empty = Totals::measure(&[]).unwrap();
    assert_eq!(empty.mean_ratio(), None);
    assert_eq!(busy.merge(empty), Some(busy));
    assert!(Totals { ms: u64::MAX, n: 1 }.merge(quiet).is_none());
    assert!(Totals { ms: 0, n: u64::MAX }.merge(quiet).is_none());

    // Compare every partition to a sum and count over the original requests.
    for mut pattern in 0..3_u32.pow(6) {
        let samples = std::array::from_fn::<_, 6, _>(|_| {
            let ms = [0, 10, 111][(pattern % 3) as usize];
            pattern /= 3;
            ms
        });
        let observed: u64 = samples.iter().copied().map(u64::from).sum();
        for split in 0..=samples.len() {
            let (a, b) = samples.split_at(split);
            let a = Totals::measure(a).unwrap();
            let b = Totals::measure(b).unwrap();
            assert_eq!(a.merge(b).unwrap().mean_ratio(), Some((observed, 6)));
        }
    }
}
