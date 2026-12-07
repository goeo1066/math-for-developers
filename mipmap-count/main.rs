fn level_count(w: u32, h: u32) -> Option<u32> {
    if w == 0 || h == 0 {
        return None;
    }
    Some(w.max(h).ilog2() + 1)
}

// Enumerate a conventional 2D mip chain independently by halving each axis.
fn sizes(mut w: u32, mut h: u32) -> Vec<(u32, u32)> {
    let mut levels = Vec::new();
    while w > 0 && h > 0 {
        levels.push((w, h));
        if (w, h) == (1, 1) {
            break;
        }
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    levels
}

fn main() {
    assert_eq!(sizes(13, 5), [(13, 5), (6, 2), (3, 1), (1, 1)]);
    assert_eq!(level_count(13, 5), Some(4));
    assert_eq!(level_count(1, 1), Some(1));
    assert_eq!(level_count(15, 5), Some(4));
    assert_eq!(level_count(16, 5), Some(5));
    assert_eq!(level_count(0, 13), None);
    assert_eq!(level_count(13, 0), None);
    assert_eq!(level_count(0, 0), None);
    assert_eq!(level_count(u32::MAX, 1), Some(32));

    for w in 1..=256 {
        for h in 1..=256 {
            let levels = sizes(w, h);
            assert_eq!(level_count(w, h), Some(levels.len() as u32));
            assert_eq!(levels.last(), Some(&(1, 1)));
        }
    }

    for exp in 0..32 {
        let boundary = 1_u32 << exp;
        for n in [boundary - 1, boundary, boundary + 1] {
            if n > 0 {
                let exact = Some(sizes(n, 1).len() as u32);
                assert_eq!(level_count(n, 1), exact);
                assert_eq!(level_count(1, n), exact);
            }
        }
    }
}
