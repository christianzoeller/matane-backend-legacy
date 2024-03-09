use std::fmt;

use serde::{Deserialize, Serialize};

use crate::jmdict;

#[derive(Serialize, Deserialize)]
pub struct VocabularyOverview {
    pub id: u32,

    /// The actual word. Note that this might be only the first version of
    /// the word in case there are multiple versions.
    pub word: String,

    /// Other versions of the word as a comma-separated string. Might be missing
    /// in case there none.
    pub other_versions: Option<String>,

    /// The readings of the word as a comma-separated string. Might be missing
    /// in case the word has no kanji element and is written in kana only.
    pub readings: Option<String>,

    /// The meanings of the word as a comma-separated string.
    pub meanings: String,

    /// A relative priority of the word. For example, if the word is part of a
    /// list of words ordered by the JLPT level, this could be the JLPT level.
    pub priority: Option<String>,
}

#[derive(Debug, Clone)]
pub enum VocabularyOverviewError {
    WordMissing,
    MeaningsMissing,
}

type Result<T> = std::result::Result<T, VocabularyOverviewError>;

impl fmt::Display for VocabularyOverviewError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            VocabularyOverviewError::WordMissing => {
                write!(f, "main word not found for given entry")
            }
            VocabularyOverviewError::MeaningsMissing => {
                write!(f, "no meanings found for given entry")
            }
        }
    }
}

impl VocabularyOverview {
    pub fn new(entry: &jmdict::Entry) -> Result<Self> {
        let mut word: Option<&str> = None;
        let mut other_versions: Vec<&str> = Vec::new();

        match entry.kanji_elements.as_ref() {
            Some(elements) => {
                for (i, element) in elements.iter().enumerate() {
                    if i == 0 {
                        word = Some(&*element.kanji);
                    } else {
                        other_versions.push(&element.kanji);
                    }
                }
            }
            None => {}
        }

        let mut readings: Vec<&str> = Vec::new();
        let mut word_is_kana_only = false;
        for (i, element) in entry.reading_elements.iter().enumerate() {
            if i == 0 && word.is_none() {
                word = Some(&*element.reading);
                word_is_kana_only = true;
            } else {
                if word_is_kana_only {
                    other_versions.push(&element.reading);
                } else {
                    readings.push(&element.reading);
                }
            }
        }

        if word.is_none() {
            return Err(VocabularyOverviewError::MeaningsMissing);
        }

        let v = match other_versions.is_empty() {
            true => None,
            false => Some(other_versions.join(", ")),
        };

        let r = match readings.is_empty() {
            true => None,
            false => Some(readings.join(", ")),
        };

        let english_meanings = match entry.english_meanings() {
            Some(meanings) => meanings,
            None => return Err(VocabularyOverviewError::MeaningsMissing),
        };

        Ok(Self {
            id: entry.id,
            word: word.unwrap().to_owned(),
            other_versions: v,
            readings: r,
            meanings: english_meanings,
            priority: None,
        })
    }
}

#[derive(Serialize, Deserialize)]
pub struct MeaningGroup {
    pub meanings: String,
    pub restricted_to: Option<String>,
}

impl MeaningGroup {
    pub fn new(sense: &jmdict::Sense) -> Option<Self> {
        match sense.english_meanings() {
            Some(meanings) => Some(Self {
                meanings,
                restricted_to: sense.restricted_to(),
            }),
            None => None,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct WordReadingsGroup {
    pub word: String,
    pub readings: Option<String>,
}
