const WIDTH: i32 = 16;

fn locate(x: i32) -> (i32, i32) {
    (x.div_euclid(WIDTH), x.rem_euclid(WIDTH))
}

fn main() {
    for (x, expected) in [
        (-17, (-2, 15)),
        (-16, (-1, 0)),
        (-1, (-1, 15)),
        (0, (0, 0)),
        (15, (0, 15)),
        (16, (1, 0)),
    ] {
        assert_eq!(locate(x), expected);
    }

    assert_eq!((-1 / WIDTH, -1 % WIDTH), (0, -1));
    assert_eq!((locate(-1), locate(16)), ((-1, 15), (1, 0)));

    // Build an independent oracle by walking each chunk left to right.
    for chunk in -256..=256 {
        for local in 0..WIDTH {
            let x = WIDTH * chunk + local;
            assert_eq!(locate(x), (chunk, local));
        }
    }

    for x in [i32::MIN, i32::MIN + 1, i32::MAX - 1, i32::MAX] {
        let (chunk, local) = locate(x);
        assert!((0..WIDTH).contains(&local));
        let rebuilt = i64::from(WIDTH) * i64::from(chunk) + i64::from(local);
        assert_eq!(rebuilt, i64::from(x));
    }
}
