const LOWER_LIMIT: char = '\u{3040}';
const UPPER_LIMIT: char = '\u{309F}';

const NON_STANDARD_CHARACTERS: [char; 15] = [
    '\u{3040}', // Undefined
    '\u{3090}', // Hiragana wi
    '\u{3091}', // Hiragana we
    '\u{3094}', // Hiragana vu
    '\u{3095}', // Hiragana small ka
    '\u{3096}', // Hiragana small ke
    '\u{3097}', // Undefined
    '\u{3098}', // Undefined
    '\u{3099}', // Combining Katakana-Hiragana Voiced Sound Mark
    '\u{309A}', // Combining Katakana-Hiragana Semi-Voiced Sound Mark
    '\u{309B}', // Katakana-Hiragana Voiced Sound Mark
    '\u{309C}', // Katakana-Hiragana Semi-Voiced Sound Mark
    '\u{309D}', // Hiragana iteration mark
    '\u{309E}', // Hiragana voiced iteration mark
    '\u{309F}', // Hiragana digraph yori
];

pub fn is_hiragana(c: char) -> bool {
    match c {
        LOWER_LIMIT..=UPPER_LIMIT => true,
        _ => false,
    }
}

pub fn is_standard_hiragana(c: char) -> bool {
    is_hiragana(c) && !NON_STANDARD_CHARACTERS.contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_hiragana_works_with_non_standard_characters() {
        assert!(is_hiragana(LOWER_LIMIT));
        assert!(is_hiragana(UPPER_LIMIT));
        assert!(is_hiragana('ゐ'));
    }

    #[test]
    fn is_hiragana_works_with_standard_characters() {
        assert!(is_hiragana('あ'));
        assert!(is_hiragana('き'));
        assert!(is_hiragana('ぐ'));
        assert!(is_hiragana('せ'));
        assert!(is_hiragana('ぞ'));
        assert!(is_hiragana('た'));
        assert!(is_hiragana('で'));
        assert!(is_hiragana('の'));
        assert!(is_hiragana('は'));
        assert!(is_hiragana('び'));
        assert!(is_hiragana('ぷ'));
        assert!(is_hiragana('め'));
        assert!(is_hiragana('よ'));
        assert!(is_hiragana('ら'));
        assert!(is_hiragana('を'));
        assert!(is_hiragana('ん'));
    }

    #[test]
    fn is_hiragana_rejects_non_hiragana_characters() {
        assert!(!is_hiragana('A'));
        assert!(!is_hiragana('b'));
        assert!(!is_hiragana('0'));
        assert!(!is_hiragana('カ'));
        assert!(!is_hiragana('海'));
    }

    #[test]
    fn is_standard_hiragana_rejects_non_standard_characters() {
        assert!(!is_standard_hiragana(LOWER_LIMIT));
        assert!(!is_standard_hiragana(UPPER_LIMIT));
        assert!(!is_standard_hiragana('ゐ'));
    }

    #[test]
    fn is_standard_hiragana_works_with_standard_characters() {
        assert!(is_standard_hiragana('あ'));
        assert!(is_standard_hiragana('き'));
        assert!(is_standard_hiragana('ぐ'));
        assert!(is_standard_hiragana('せ'));
        assert!(is_standard_hiragana('ぞ'));
        assert!(is_standard_hiragana('た'));
        assert!(is_standard_hiragana('で'));
        assert!(is_standard_hiragana('の'));
        assert!(is_standard_hiragana('は'));
        assert!(is_standard_hiragana('び'));
        assert!(is_standard_hiragana('ぷ'));
        assert!(is_standard_hiragana('め'));
        assert!(is_standard_hiragana('よ'));
        assert!(is_standard_hiragana('ら'));
        assert!(is_standard_hiragana('を'));
        assert!(is_standard_hiragana('ん'));
    }

    #[test]
    fn is_standard_hiragana_rejects_non_hiragana_characters() {
        assert!(!is_standard_hiragana('A'));
        assert!(!is_standard_hiragana('b'));
        assert!(!is_standard_hiragana('0'));
        assert!(!is_standard_hiragana('カ'));
        assert!(!is_standard_hiragana('海'));
    }
}
