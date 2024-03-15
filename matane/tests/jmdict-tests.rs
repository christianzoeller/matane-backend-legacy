extern crate matane;

use std::fs;

use matane::jmdict;

#[test]
fn kanji_in_word_works_with_single_character_entry() {
    match load_jmdict_entry_file("tests/data/umi.json") {
        Some(e) => {
            assert_eq!(e.main_word(), Some("海".to_string()));

            match e.kanji_in_word(true) {
                Some(k) => {
                    assert_eq!(1, k.len());
                    assert_eq!('海', k[0]);
                }
                None => panic!("Entry has kanji but kanji_in_word() returned None"),
            }
        }
        None => panic!("Failed to load entry"),
    }
}

#[test]
fn kanji_in_word_works_with_multi_character_entry() {
    match load_jmdict_entry_file("tests/data/kouketsuatsu.json") {
        Some(e) => {
            assert_eq!(e.main_word(), Some("高血圧".to_string()));

            match e.kanji_in_word(true) {
                Some(k) => {
                    assert_eq!(3, k.len());
                    assert_eq!('高', k[0]);
                    assert_eq!('血', k[1]);
                    assert_eq!('圧', k[2]);
                }
                None => panic!("Entry has kanji but kanji_in_word() returned None"),
            }
        }
        None => panic!("Failed to load entry"),
    }
}

#[test]
fn kanji_in_word_works_with_entries_with_other_versions() {
    match load_jmdict_entry_file("tests/data/tamago.json") {
        Some(e) => {
            assert_eq!(e.main_word(), Some("卵".to_string()));

            match e.kanji_in_word(true) {
                Some(k) => {
                    assert_eq!(3, k.len());
                    assert_eq!('卵', k[0]);
                    assert_eq!('玉', k[1]);
                    assert_eq!('子', k[2]);
                }
                None => panic!("Entry has kanji but kanji_in_word() returned None"),
            }

            match e.kanji_in_word(false) {
                Some(k) => {
                    assert_eq!(1, k.len());
                    assert_eq!('卵', k[0]);
                }
                None => panic!("Entry has kanji but kanji_in_word() returned None"),
            }
        }
        None => panic!("Failed to load entry"),
    }
}

fn load_jmdict_entry_file(path: &str) -> Option<jmdict::Entry> {
    let contents = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(_) => return None,
    };

    let entry: Option<jmdict::Entry> = match serde_json::from_str(&contents) {
        Ok(e) => Some(e),
        Err(_) => None,
    };

    entry
}
