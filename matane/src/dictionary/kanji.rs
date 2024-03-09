use std::fmt;

use serde::{Deserialize, Serialize};

use crate::kanjidic;

#[derive(Serialize, Deserialize)]
pub struct KanjiOverview {
    pub id: u32,
    pub literal: String,

    /// One possible reading of the kanji. Usually, kanji have several readings,
    /// but here, only a single one is used that should be appropriate for a
    /// given context. Might be missing, but then, [onyomi] or [kunyomi] should be
    /// present.
    pub reading: Option<String>,

    /// The onyomi readings of the kanji as a comma-separated string. Might be
    /// missing in case the [reading] is set.
    pub onyomi: Option<String>,

    /// The kunyomi readings of the kanji as a comma-separated string. Might be
    /// missing in case the [reading] is set.
    pub kunyomi: Option<String>,

    /// The meanings of the kanji as a comma-separated string.
    pub meanings: Option<String>,

    /// A relative priority of the kanji. For example, if the kanji is part of a
    /// list of kanji ordered by the grade in which they are taught, this could
    /// be the grade number.
    pub priority: Option<String>,
}

#[derive(Debug, Clone)]
pub enum KanjiOverviewError {
    MeaningsMissing,
    ReadingsMissing,
}

type Result<T> = std::result::Result<T, KanjiOverviewError>;

impl fmt::Display for KanjiOverviewError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            KanjiOverviewError::MeaningsMissing => {
                write!(f, "no meanings found for given Kanji")
            }
            KanjiOverviewError::ReadingsMissing => {
                write!(f, "no readings found for given Kanji")
            }
        }
    }
}

impl KanjiOverview {
    pub fn new(kanji: &kanjidic::Kanji) -> Result<Self> {
        let meanings = kanji.english_meanings();
        if meanings.is_none() {
            return Err(KanjiOverviewError::MeaningsMissing);
        }

        let onyomi = kanji.onyomi();
        let kunyomi = kanji.kunyomi();
        if onyomi.is_none() && kunyomi.is_none() {
            return Err(KanjiOverviewError::ReadingsMissing);
        }

        Ok(Self {
            id: kanji.id,
            literal: kanji.literal.clone(),
            reading: None,
            onyomi,
            kunyomi,
            meanings,
            priority: None,
        })
    }
}
