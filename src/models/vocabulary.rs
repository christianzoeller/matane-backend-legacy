use matane::{
    dictionary::{
        kanji::KanjiOverview,
        vocabulary::{MeaningGroup, VocabularyOverview, WordReadingsGroup},
    },
    jmdict, kanjidic,
};
use rocket::serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct VocabularyDetailModel {
    pub main_word: String,
    pub is_kana_only: bool,
    pub unrestricted_readings: Option<String>,
    pub meaning_groups: Vec<MeaningGroup>,
    pub has_variants: bool,
    pub word_readings_groups: Vec<WordReadingsGroup>,
    pub kanji_in_word: Vec<KanjiOverview>,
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

impl VocabularyDetailModel {
    pub fn new<'a>(
        entry: &jmdict::Entry,
        mut get_kanji: impl FnMut(&str) -> Option<&'a kanjidic::Kanji>,
    ) -> Option<Self> {
        let main_word = match entry.main_word() {
            Some(w) => w,
            None => return None,
        };

        let unrestricted_readings = if !entry.is_kana_only() {
            Some(entry.unrestricted_readings().join(", "))
        } else {
            None
        };

        let word_readings_groups = entry.word_readings_groups();

        let mut kanji_in_word = Vec::new();
        if let Some(kanji_chars) = entry.kanji_in_word(true) {
            for c in kanji_chars {
                if let Some(kanji) = get_kanji(&c.to_string()) {
                    if let Ok(kanji_overview) = KanjiOverview::new(kanji) {
                        kanji_in_word.push(kanji_overview);
                    }
                }
            }
        }

        Some(VocabularyDetailModel {
            main_word,
            is_kana_only: entry.is_kana_only(),
            unrestricted_readings,
            meaning_groups: entry.meaning_groups(),
            has_variants: word_readings_groups.len() > 1,
            word_readings_groups,
            kanji_in_word,
        })
    }
}
