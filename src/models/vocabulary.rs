use matane::dictionary::vocabulary::{MeaningGroup, VocabularyOverview, WordReadingsGroup};
use rocket::serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct VocabularyDetailModel {
    pub main_word: String,
    pub unrestricted_readings: Option<String>,
    pub meaning_groups: Vec<MeaningGroup>,
    pub has_variants: bool,
    pub word_readings_groups: Vec<WordReadingsGroup>,
}

#[derive(Serialize, Deserialize)]
pub struct VocabularySearchEmptyModel {
    pub query: String,
}

#[derive(Serialize, Deserialize)]
pub struct VocabularySearchResultsModel {
    pub query: String,
    pub results: Vec<VocabularyOverview>,
}
