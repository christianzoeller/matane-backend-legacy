use matane::{dictionary::kanji::KanjiOverview, kanjidic, kradfile};
use rocket::serde::{Deserialize, Serialize};

use super::common::Pagination;

#[derive(Serialize, Deserialize)]
pub struct KanjiListModel {
    pub name: String,
    pub description: String,
    pub pagination: Pagination,
    pub previous_page: Option<String>,
    pub next_page: Option<String>,
    pub kanji: Vec<KanjiOverview>,
}

#[derive(Serialize, Deserialize)]
pub struct KanjiDetailModel {
    pub literal: String,
    pub taught_in_grade: Option<String>,
    pub groups: Vec<ReadingMeaningGroupModel>,
    pub nanori: Option<String>,
    pub radicals: Option<Vec<String>>,
}

impl KanjiDetailModel {
    pub fn new(kanji: &kanjidic::Kanji, radicals: Option<&Vec<char>>) -> Self {
        let literal = kanji.literal.clone();
        let taught_in_grade = kanji.misc.taught_in_grade();
        let radical_strings = radicals.map(|chars| chars.iter().map(|c| c.to_string()).collect());
        if let Some(reading_meaning) = kanji.reading_meaning.as_ref() {
            let nanori = reading_meaning.nanori.as_ref().map(|n| n.join(", "));
            if let Some(groups) = reading_meaning.groups.as_ref() {
                let reading_meaning_groups = groups
                    .iter()
                    .map(|g| ReadingMeaningGroupModel::new(g))
                    .collect();

                return Self {
                    literal,
                    groups: reading_meaning_groups,
                    taught_in_grade,
                    nanori,
                    radicals: radical_strings,
                };
            } else {
                return Self {
                    literal,
                    groups: vec![],
                    taught_in_grade,
                    nanori,
                    radicals: radical_strings,
                };
            }
        }

        Self {
            literal,
            groups: vec![],
            taught_in_grade,
            nanori: None,
            radicals: radical_strings,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct ReadingMeaningGroupModel {
    pub meanings: Option<String>,
    pub onyomi: Option<String>,
    pub kunyomi: Option<String>,
}

impl ReadingMeaningGroupModel {
    pub fn new(group: &kanjidic::ReadingMeaningGroup) -> Self {
        Self {
            meanings: group.english_meanings(),
            onyomi: group.onyomi(),
            kunyomi: group.kunyomi(),
        }
    }
}
