use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct File {
    pub entries: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
pub struct Entry {
    pub id: u32,
    pub kanji_elements: Option<Vec<KanjiElement>>,
    pub reading_elements: Vec<ReadingElement>,
    pub senses: Vec<Sense>,
}

#[derive(Serialize, Deserialize)]
pub struct KanjiElement {
    pub kanji: String,
    pub info: Option<Vec<String>>,
    pub priorities: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize)]
pub struct ReadingElement {
    pub reading: String,
    pub no_true_reading: Option<bool>,
    pub restricted_to: Option<Vec<String>>,
    pub info: Option<Vec<String>>,
    pub priorities: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize)]
pub struct Sense {
    pub restricted_to_kanji: Option<Vec<String>>,
    pub restricted_to_readings: Option<Vec<String>>,
    pub part_of_speech: Option<Vec<String>>,
    pub references: Option<Vec<String>>,
    pub antonyms: Option<Vec<String>>,
    pub fields: Option<Vec<String>>,
    pub misc: Option<Vec<String>>,
    pub info: Option<Vec<String>>,
    pub source_languages: Option<Vec<SourceLanguage>>,
    pub dialects: Option<Vec<String>>,
    pub glosses: Option<Vec<Gloss>>,
}

#[derive(Serialize, Deserialize)]
pub struct SourceLanguage {
    pub language: Option<String>,
    pub source_word: String,
    pub loan_word_type: Option<String>,
    pub wasei: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Gloss {
    pub language: Option<String>,
    pub word: String,
}

pub mod util {
    use crate::{
        dictionary::vocabulary::{MeaningGroup, WordReadingsGroup},
        hiragana::is_hiragana,
        katakana::is_katakana,
    };

    use super::{Entry, KanjiElement, Sense};

    impl Entry {
        pub fn main_word(&self) -> Option<String> {
            match self.kanji_elements.as_ref() {
                Some(e) => match e.get(0) {
                    Some(k) => Some(k.kanji.clone()),
                    None => self.first_reading(),
                },
                None => self.first_reading(),
            }
        }

        fn first_reading(&self) -> Option<String> {
            self.reading_elements.get(0).map(|r| r.reading.clone())
        }

        pub fn unrestricted_readings(&self) -> Vec<&str> {
            self.reading_elements
                .iter()
                .filter(|r| r.restricted_to.is_none())
                .map(|r| r.reading.as_str())
                .collect()
        }

        pub fn is_kana_only(&self) -> bool {
            match self.kanji_elements.as_ref() {
                Some(e) => e.is_empty(),
                None => true,
            }
        }

        pub fn kanji_in_word(&self, include_alternative_versions: bool) -> Option<Vec<char>> {
            match self.kanji_elements.as_ref() {
                Some(elements) => {
                    if include_alternative_versions {
                        let kanji_chars: Vec<char> =
                            elements.iter().map(|e| e.kanji_chars()).flatten().collect();
                        let mut kanji_chars_no_duplicates = Vec::new();
                        kanji_chars.iter().for_each(|c| {
                            if !kanji_chars_no_duplicates.contains(c) {
                                kanji_chars_no_duplicates.push(*c);
                            }
                        });

                        Some(kanji_chars_no_duplicates)
                    } else {
                        elements.get(0).map(|e| e.kanji_chars())
                    }
                }
                None => None,
            }
        }

        pub fn priorities(&self) -> Vec<&String> {
            let mut priorities = match self.kanji_elements.as_ref() {
                Some(elements) => elements
                    .iter()
                    .filter_map(|e| e.priorities.as_ref())
                    .flatten()
                    .collect(),
                None => Vec::new(),
            };

            let mut reading_priorities = self
                .reading_elements
                .iter()
                .filter_map(|r| r.priorities.as_ref())
                .flatten()
                .collect();

            priorities.append(&mut reading_priorities);

            priorities.sort_unstable();
            priorities.dedup();

            priorities
        }

        pub fn english_meanings(&self) -> Option<String> {
            let meanings = self
                .senses
                .iter()
                .filter_map(|s| match s.glosses.as_ref() {
                    Some(g) => Some(
                        g.iter()
                            .filter_map(|g| match g.language.as_ref() {
                                Some(_) => None,
                                None => Some(&*g.word),
                            })
                            .collect::<Vec<&str>>(),
                    ),
                    None => None,
                })
                .flatten()
                .collect::<Vec<&str>>();

            if meanings.is_empty() {
                None
            } else {
                Some(meanings.join(", "))
            }
        }

        pub fn meaning_groups(&self) -> Vec<MeaningGroup> {
            self.senses
                .iter()
                .filter_map(|s| MeaningGroup::new(s))
                .collect()
        }

        pub fn word_readings_groups(&self) -> Vec<WordReadingsGroup> {
            if self.is_kana_only() {
                self.reading_elements
                    .iter()
                    .map(|r| WordReadingsGroup {
                        word: r.reading.clone(),
                        readings: None,
                    })
                    .collect()
            } else {
                self.kanji_elements
                    .as_ref()
                    .unwrap()
                    .iter()
                    .map(|k| WordReadingsGroup {
                        word: k.kanji.clone(),
                        readings: Some(
                            self.reading_elements
                                .iter()
                                .filter(|r| {
                                    r.restricted_to.is_none()
                                        || r.restricted_to.as_ref().unwrap().contains(&k.kanji)
                                })
                                .map(|r| &*r.reading)
                                .collect::<Vec<&str>>()
                                .join(", "),
                        ),
                    })
                    .collect()
            }
        }

        pub fn number_of_languages(&self) -> usize {
            let mut languages = self
                .senses
                .iter()
                .filter_map(|s| s.glosses.as_ref())
                .flat_map(|g| g.iter())
                .map(|g| match g.language.as_ref() {
                    Some(l) => l,
                    None => "eng",
                })
                .collect::<Vec<&str>>();

            languages.sort_unstable();
            languages.dedup();

            languages.len()
        }
    }

    impl KanjiElement {
        pub fn kanji_chars(&self) -> Vec<char> {
            self.kanji
                .chars()
                .filter(|c| !(is_hiragana(c.clone()) || is_katakana(c.clone()) || c.is_ascii()))
                .collect()
        }
    }

    impl Sense {
        pub fn has_english_meanings(&self) -> bool {
            self.glosses
                .as_ref()
                .map_or(false, |g| g.iter().any(|g| g.language.is_none()))
        }

        pub fn english_meanings(&self) -> Option<String> {
            if !self.has_english_meanings() {
                return None;
            }

            match self.glosses.as_ref() {
                Some(g) => Some(
                    g.iter()
                        .filter_map(|g| match g.language.as_ref() {
                            Some(_) => None,
                            None => Some(&*g.word),
                        })
                        .collect::<Vec<&str>>()
                        .join(", "),
                ),
                None => None,
            }
        }

        pub fn restricted_to(&self) -> Option<String> {
            let mut restricted = Vec::new();
            match self.restricted_to_kanji.as_ref() {
                Some(restricted_to_kanji) => {
                    for r in restricted_to_kanji {
                        restricted.push(r.clone());
                    }
                }
                None => {}
            };

            match self.restricted_to_readings.as_ref() {
                Some(restricted_to_readings) => {
                    for r in restricted_to_readings {
                        restricted.push(r.clone());
                    }
                }
                None => {}
            };

            if restricted.is_empty() {
                None
            } else {
                Some(restricted.join(", "))
            }
        }
    }
}
