use serde::{Deserialize, Serialize};

use crate::jmdict;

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
