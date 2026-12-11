// Convert a UTF-16 offset on a single line without its line terminator.
// An overshoot clamps to the end. A split surrogate pair has no byte boundary.
fn byte_at_utf16(line: &str, mut units: usize) -> Option<usize> {
    for (byte, ch) in line.char_indices() {
        if units == 0 {
            return Some(byte);
        }
        units = units.checked_sub(ch.len_utf16())?;
    }
    Some(line.len())
}

fn check_prefixes(line: &str) {
    let encoded: Vec<u16> = line.encode_utf16().collect();
    for offset in 0..=encoded.len() + 1 {
        let end = offset.min(encoded.len());
        let expected = String::from_utf16(&encoded[..end]).ok().map(|s| s.len());
        assert_eq!(byte_at_utf16(line, offset), expected);
    }
    assert_eq!(byte_at_utf16(line, usize::MAX), Some(line.len()));
}

fn main() {
    let line = "é🎻.rs";
    assert_eq!(&line[2..6], "🎻");
    assert_eq!(byte_at_utf16(line, 1), Some(2));
    assert_eq!(byte_at_utf16(line, 2), None);
    assert_eq!(byte_at_utf16(line, 3), Some(6));
    assert_eq!(byte_at_utf16(line, 7), Some(9));
    assert_eq!(byte_at_utf16("e\u{301}🎻.rs", 2), Some(3));
    check_prefixes("");
    check_prefixes(line);
    check_prefixes("e\u{301}🎻.rs");

    let mut checked = 0;
    let mut utf8 = [0; 4];
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        check_prefixes(ch.encode_utf8(&mut utf8));
        checked += 1;
    }
    assert_eq!(checked, 1_112_064);

    let alphabet = ['A', 'é', '한', '🎻'];
    let mut mixed = 0;
    for length in 0..=5 {
        for mut index in 0..4_usize.pow(length) {
            let mut sample = String::new();
            for _ in 0..length {
                sample.push(alphabet[index % 4]);
                index /= 4;
            }
            check_prefixes(&sample);
            mixed += 1;
        }
    }
    assert_eq!(mixed, 1365);
    println!("Checked {checked} scalar values and {mixed} mixed lines.");
}
