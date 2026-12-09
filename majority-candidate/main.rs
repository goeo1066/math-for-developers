// Run with: rustc main.rs && ./main
fn survivor<T: Eq>(items: &[T]) -> Option<(&T, usize)> {
    let mut candidate = None;
    let mut balance = 0;
    for item in items {
        if balance == 0 {
            candidate = Some(item);
            balance = 1;
        } else if candidate == Some(item) {
            balance += 1;
        } else {
            balance -= 1;
        }
    }
    candidate
        .filter(|_| balance > 0)
        .map(|item| (item, balance))
}

fn majority<T: Eq>(items: &[T]) -> Option<&T> {
    let (tag, _) = survivor(items)?;
    let hits = items.iter().filter(|&x| x == tag).count();
    (hits > items.len() / 2).then_some(tag)
}

fn main() {
    let first = ["disk", "dns", "disk", "quota", "disk", "dns", "disk"];
    let second = ["disk", "dns", "quota", "dns", "disk", "quota", "disk"];
    assert_eq!(survivor(&first), Some((&"disk", 1)));
    assert_eq!(survivor(&second), Some((&"disk", 1)));
    assert_eq!(majority(&first), Some(&"disk"));
    assert_eq!(majority(&second), None);
    assert_eq!(majority::<u8>(&[]), None);
    assert_eq!(majority(&[0, 0, 1, 1]), None);

    let mut checked = 0;
    for len in 0..=10 {
        for mut encoding in 0..3_usize.pow(len) {
            let mut items = Vec::new();
            let mut counts = [0; 3];
            for _ in 0..len {
                let tag = encoding % 3;
                items.push(tag);
                counts[tag] += 1;
                encoding /= 3;
            }
            let expected = counts.iter().position(|&n| n > items.len() / 2);
            assert_eq!(majority(&items).copied(), expected);
            checked += 1;
        }
    }
    assert_eq!(checked, 88_573);
    println!("Checked {checked} batches against a full count.");
}
