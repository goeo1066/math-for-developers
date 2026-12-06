fn merge(saved: u8, report: u8) -> u8 {
    saved | report
}

fn main() {
    // Each report describes the same episode revision.
    // Low bits, from right to left: audio, transcript, cover art.
    let laptop = 0b101;
    let phone = 0b110;
    let saved = merge(laptop, phone);
    assert_eq!(saved, 0b111);
    assert_eq!(merge(saved, phone), saved);
    assert_eq!(saved.count_ones(), 3);

    for saved in u8::MIN..=u8::MAX {
        for report in u8::MIN..=u8::MAX {
            let merged = merge(saved, report);
            assert_eq!(merge(merged, report), merged);
            assert_eq!(merge(report, saved), merged);

            // Independent membership oracle based on binary place values.
            for bit in 0..u8::BITS {
                let place = 2_u16.pow(bit);
                let present = |mask| (u16::from(mask) / place) % 2 == 1;
                assert_eq!(present(merged), present(saved) || present(report));
            }
        }
    }
}
