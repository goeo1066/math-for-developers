use std::num::NonZeroU32;

// A rational number of audio samples per video frame, starting at boundary zero.
struct Bins {
    whole: u64,
    extra: u64,
    denominator: u64,
    carry: u64,
}

impl Bins {
    fn new(numerator: u32, denominator: NonZeroU32) -> Self {
        let p = u64::from(numerator);
        let q = u64::from(denominator.get());
        Self {
            whole: p / q,
            extra: p % q,
            denominator: q,
            carry: 0,
        }
    }

    fn next_count(&mut self) -> u64 {
        self.carry += self.extra;
        if self.carry >= self.denominator {
            self.carry -= self.denominator;
            self.whole + 1
        } else {
            self.whole
        }
    }
}

fn check(p: u32, q: u32, frames: u32) {
    let mut bins = Bins::new(p, NonZeroU32::new(q).unwrap());
    let mut total = 0_u128;
    for k in 1..=frames {
        total += u128::from(bins.next_count());
        let ideal = u128::from(k) * u128::from(p);
        assert_eq!(total, ideal / u128::from(q));
        assert_eq!(u128::from(bins.carry), ideal % u128::from(q));
    }
}

fn main() {
    let mut waveform = Bins::new(8008, NonZeroU32::new(5).unwrap());
    let first_five: Vec<_> = (0..5).map(|_| waveform.next_count()).collect();
    assert_eq!(first_five, [1601, 1602, 1601, 1602, 1602]);

    check(8008, 5, 30_000);
    check(48_048_000, 30_000, 30_000);
    for p in 0..=64 {
        for q in 1..=64 {
            check(p, q, 128);
        }
    }
    for (p, q) in [
        (u32::MAX, 1),
        (u32::MAX, u32::MAX - 1),
        (u32::MAX - 1, u32::MAX),
    ] {
        check(p, q, 12);
    }
    println!("Boundaries and remainders agree with exact integer division.");
}
