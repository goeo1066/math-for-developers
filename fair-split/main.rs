fn job_counts(jobs: u32, workers: std::num::NonZeroU32) -> impl Iterator<Item = u32> {
    let k = workers.get();
    let base = jobs / k;
    let extra = jobs % k;
    (0..k).map(move |i| base + u32::from(i < extra))
}

fn main() {
    let four = std::num::NonZeroU32::new(4).unwrap();
    assert_eq!(job_counts(10, four).collect::<Vec<_>>(), [3, 3, 2, 2]);
}
