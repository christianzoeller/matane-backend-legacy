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
