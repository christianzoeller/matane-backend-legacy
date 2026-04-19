use serde::{Deserialize, Serialize};

use crate::radkfile::{self};

use core::fmt;
use std::{convert::TryFrom, num};

#[derive(Serialize, Deserialize)]
pub struct RadicalOverview {
    pub literal: String,
    pub stroke_count: u8,
    pub number_of_kanji: u32,
}

#[derive(Serialize, Deserialize)]
pub struct RadicalDetail {
    pub literal: String,
    pub stroke_count: u8,
    pub number_of_kanji: u32,
    pub kanji: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum RadicalDetailError {
    NumberOfKanjiCastingError(num::TryFromIntError),
}

type Result<T> = std::result::Result<T, RadicalDetailError>;

impl From<num::TryFromIntError> for RadicalDetailError {
    fn from(error: num::TryFromIntError) -> Self {
        RadicalDetailError::NumberOfKanjiCastingError(error)
    }
}

impl fmt::Display for RadicalDetailError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            RadicalDetailError::NumberOfKanjiCastingError(e) => {
                write!(f, "Failed to get number of kanji: {}", e)
            }
        }
    }
}

impl RadicalDetail {
    pub fn new(radical: &radkfile::Radical) -> Result<Self> {
        Ok(Self {
            literal: radical.literal.to_string(),
            stroke_count: radical.stroke_count.clone(),
            number_of_kanji: u32::try_from(radical.kanji.len())?,
            kanji: radical.kanji.iter().map(|k| k.to_string()).collect(),
        })
    }
}

impl Into<RadicalOverview> for &RadicalDetail {
    fn into(self) -> RadicalOverview {
        RadicalOverview {
            literal: self.literal.clone(),
            stroke_count: self.stroke_count.clone(),
            number_of_kanji: self.number_of_kanji.clone(),
        }
    }
}
