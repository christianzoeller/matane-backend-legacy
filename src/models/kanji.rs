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
    pub radicals: Option<Vec<String>>,
}

impl KanjiDetailModel {
    pub fn new(kanji: &kanjidic::Kanji, radicals: Option<&Vec<char>>) -> Self {
        let groups = if kanji.reading_meaning.is_some() {
            let reading_meaning = kanji.reading_meaning.as_ref().unwrap();
            if reading_meaning.groups.is_some() {
                let rm_groups = reading_meaning.groups.as_ref().unwrap();
                rm_groups
                    .iter()
                    .map(|g| ReadingMeaningGroupModel::new(g))
                    .collect()
            } else {
                vec![]
            }
        } else {
            vec![]
        };

        let radical_strings = radicals.map(|chars| chars.iter().map(|c| c.to_string()).collect());

        Self {
            literal: kanji.literal.clone(),
            groups,
            taught_in_grade: kanji.misc.taught_in_grade(),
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
