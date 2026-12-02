use std::ops::Range;

fn shared(a: Range<u32>, b: Range<u32>) -> Option<Range<u32>> {
    let start = a.start.max(b.start);
    let end = a.end.min(b.end);
    (start < end).then_some(start..end)
}

fn main() {
    assert_eq!(shared(540..600, 600..660), None);
    assert_eq!(shared(540..600, 599..660), Some(599..600));
    assert_eq!(shared(540..600, 570..570), None);
    for a in 0..=8 {
        for b in a..=8 {
            for c in 0..=8 {
                for d in c..=8 {
                    let expected: Vec<_> = (a..b).filter(|t| (c..d).contains(t)).collect();
                    let result = shared(a..b, c..d);
                    assert_eq!(result.is_none(), expected.is_empty());
                    assert_eq!(result.into_iter().flatten().collect::<Vec<_>>(), expected);
                }
            }
        }
    }
}
