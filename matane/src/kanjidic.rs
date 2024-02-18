use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct File {
    pub header: Header,
    pub kanji: Vec<Kanji>
}

#[derive(Serialize, Deserialize)]
pub struct Header {
    pub file_version: u32,
    pub database_version: String,
    pub date_of_creation: String
}

#[derive(Serialize, Deserialize)]
pub struct Kanji {
    pub id: u32,
    pub literal: String,
    pub codepoints: Vec<CodePoint>,
    pub radicals: Vec<Radical>,
    pub misc: Misc,
    pub dictionary_references: Option<Vec<DictionaryReference>>,
    pub query_codes: Option<Vec<QueryCode>>,
    pub reading_meaning: Option<ReadingMeaning>
}

#[derive(Serialize, Deserialize)]
pub struct CodePoint {
    pub code_point_type: String,
    pub code_point: String
}

#[derive(Serialize, Deserialize)]
pub struct Radical {
    pub radical_type: String,
    pub radical: String
}

#[derive(Serialize, Deserialize)]
pub struct Misc {
    pub grade: Option<u8>,
    pub stroke_counts: Vec<u8>,
    pub variants: Option<Vec<Variant>>,
    pub frequency: Option<u16>,
    pub radical_names: Option<Vec<String>>,
    pub legacy_jlpt: Option<u8>
}

#[derive(Serialize, Deserialize)]
pub struct Variant {
    pub variant_type: String,
    pub variant: String
}

#[derive(Serialize, Deserialize)]
pub struct DictionaryReference {
    pub dictionary_reference: String,
    pub dictionary: String,
    pub moro_volume: Option<u16>,
    pub moro_page: Option<u16>
}

#[derive(Serialize, Deserialize)]
pub struct QueryCode {
    pub query_code_type: String,
    pub query_code: String,
    pub skip_misclassification: Option<String>
}

#[derive(Serialize, Deserialize)]
pub struct ReadingMeaning {
    pub groups: Option<Vec<ReadingMeaningGroup>>,
    pub nanori: Option<Vec<String>>
}

#[derive(Serialize, Deserialize)]
pub struct ReadingMeaningGroup {
    pub readings: Option<Vec<Reading>>,
    pub meanings: Option<Vec<Meaning>>
}

#[derive(Serialize, Deserialize)]
pub struct Reading {
    pub reading_type: String,
    pub reading: String
}

#[derive(Serialize, Deserialize)]
pub struct Meaning {
    pub meaning: String,
    pub language_code: Option<String>
}
