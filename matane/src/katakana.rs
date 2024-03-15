const LOWER_LIMIT: char = '\u{30A0}';
const UPPER_LIMIT: char = '\u{30FF}';

const NON_STANDARD_CHARACTERS: [char; 9] = [
    '\u{30A0}', // Katakana-Hiragana Double Hyphen
    '\u{30F0}', // Katakana small wi
    '\u{30F1}', // Katakana small we
    '\u{30F8}', // Katakana small vu
    '\u{30F9}', // Katakana small ve
    '\u{30FA}', // Katakana small vo
    '\u{30FD}', // Katakana iteration mark
    '\u{30FE}', // Katakana voiced iteration mark
    '\u{30FF}', // Katakana digraph koto
];

pub fn is_katakana(c: char) -> bool {
    match c {
        LOWER_LIMIT..=UPPER_LIMIT => true,
        _ => false,
    }
}

pub fn is_standard_katakana(c: char) -> bool {
    is_katakana(c) && !NON_STANDARD_CHARACTERS.contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_katakana_works_with_non_standard_characters() {
        assert!(is_katakana(LOWER_LIMIT));
        assert!(is_katakana(UPPER_LIMIT));
        assert!(is_katakana('ヱ'));
    }

    #[test]
    fn is_katakana_works_with_standard_characters() {
        assert!(is_katakana('ア'));
        assert!(is_katakana('キ'));
        assert!(is_katakana('グ'));
        assert!(is_katakana('セ'));
        assert!(is_katakana('ゾ'));
        assert!(is_katakana('タ'));
        assert!(is_katakana('デ'));
        assert!(is_katakana('ノ'));
        assert!(is_katakana('ハ'));
        assert!(is_katakana('ビ'));
        assert!(is_katakana('プ'));
        assert!(is_katakana('メ'));
        assert!(is_katakana('ヨ'));
        assert!(is_katakana('ラ'));
        assert!(is_katakana('ヲ'));
        assert!(is_katakana('ン'));
    }

    #[test]
    fn is_katakana_rejects_non_katakana_characters() {
        assert!(!is_katakana('A'));
        assert!(!is_katakana('b'));
        assert!(!is_katakana('0'));
        assert!(!is_katakana('か'));
        assert!(!is_katakana('海'));
    }

    #[test]
    fn is_standard_katakana_rejects_non_standard_characters() {
        assert!(!is_standard_katakana(LOWER_LIMIT));
        assert!(!is_standard_katakana(UPPER_LIMIT));
        assert!(!is_standard_katakana('ヱ'));
    }

    #[test]
    fn is_standard_katakana_works_with_standard_characters() {
        assert!(is_standard_katakana('ア'));
        assert!(is_standard_katakana('キ'));
        assert!(is_standard_katakana('グ'));
        assert!(is_standard_katakana('セ'));
        assert!(is_standard_katakana('ゾ'));
        assert!(is_standard_katakana('タ'));
        assert!(is_standard_katakana('デ'));
        assert!(is_standard_katakana('ノ'));
        assert!(is_standard_katakana('ハ'));
        assert!(is_standard_katakana('ビ'));
        assert!(is_standard_katakana('プ'));
        assert!(is_standard_katakana('メ'));
        assert!(is_standard_katakana('ヨ'));
        assert!(is_standard_katakana('ラ'));
        assert!(is_standard_katakana('ヲ'));
        assert!(is_standard_katakana('ン'));
    }

    #[test]
    fn is_standard_katakana_rejects_non_katakana_characters() {
        assert!(!is_standard_katakana('A'));
        assert!(!is_standard_katakana('b'));
        assert!(!is_standard_katakana('0'));
        assert!(!is_standard_katakana('か'));
        assert!(!is_standard_katakana('海'));
    }
}
