fn whole_units(tenths: u32) -> u32 {
    let q = tenths / 10;
    match tenths % 10 {
        0..=4 => q,
        5 => q + q % 2,
        _ => q + 1,
    }
}

fn main() {
    for (raw, expected) in [(224, 22), (225, 22), (226, 23), (235, 24)] {
        assert_eq!(whole_units(raw), expected);
    }
    for raw in (0..=10_000).chain(u32::MAX - 100..=u32::MAX) {
        let (n, chosen) = (u64::from(raw), u64::from(whole_units(raw)));
        let error = n.abs_diff(10 * chosen);
        assert!(error <= 5);
        if error == 5 {
            assert_eq!(chosen % 2, 0);
        }
    }
}
