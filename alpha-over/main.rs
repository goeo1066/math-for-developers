// Straight grayscale and opacity bytes in a linear working space.
// An output with zero opacity uses zero for the unused gray channel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Pixel {
    gray: u8,
    alpha: u8,
}

fn over(front: Pixel, back: Pixel) -> Pixel {
    let f = u32::from(front.alpha);
    let b = u32::from(back.alpha);
    let front_weight = f * 255;
    let back_weight = (255 - f) * b;
    let total = front_weight + back_weight;
    if total == 0 {
        return Pixel { gray: 0, alpha: 0 };
    }
    let light = front_weight * u32::from(front.gray) + back_weight * u32::from(back.gray);
    Pixel {
        gray: ((light + total / 2) / total) as u8,
        alpha: ((total + 127) / 255) as u8,
    }
}

// The rounded integer lies within half a unit. Exact ties round upward.
fn check_rounding(result: u8, numerator: i64, denominator: i64) {
    let twice_error = 2 * (i64::from(result) * denominator - numerator);
    assert!(-denominator < twice_error && twice_error <= denominator);
}

fn main() {
    let white = Pixel {
        gray: 255,
        alpha: 102,
    };
    let black = Pixel {
        gray: 0,
        alpha: 153,
    };
    assert_eq!(
        over(white, black),
        Pixel {
            gray: 134,
            alpha: 194
        }
    );
    assert_eq!(
        over(black, white),
        Pixel {
            gray: 54,
            alpha: 194
        }
    );

    let mut checked = 0;
    for f in 0..=u8::MAX {
        for b in 0..=u8::MAX {
            let front_alpha = i64::from(f);
            let back_alpha = i64::from(b);
            let covered = 255 * 255 - (255 - front_alpha) * (255 - back_alpha);
            for (front_gray, back_gray) in
                [(0, 0), (255, 255), (255, 0), (0, 255), (31, 191), (191, 31)]
            {
                let front = Pixel {
                    gray: front_gray,
                    alpha: f,
                };
                let back = Pixel {
                    gray: back_gray,
                    alpha: b,
                };
                let result = over(front, back);
                check_rounding(result.alpha, covered, 255);
                assert_eq!(result.alpha, over(back, front).alpha);
                if covered == 0 {
                    assert_eq!(result.gray, 0);
                } else {
                    let change = i64::from(front_gray) - i64::from(back_gray);
                    let light = i64::from(back_gray) * covered + change * front_alpha * 255;
                    check_rounding(result.gray, light, covered);
                }
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 393_216);
    println!("Checked {checked} composites.");
}
