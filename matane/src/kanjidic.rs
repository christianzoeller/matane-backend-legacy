use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct File {
    pub header: Header,
    pub kanji: Vec<Kanji>,
}

#[derive(Serialize, Deserialize)]
pub struct Header {
    pub file_version: u32,
    pub database_version: String,
    pub date_of_creation: String,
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
    pub reading_meaning: Option<ReadingMeaning>,
}

#[derive(Serialize, Deserialize)]
pub struct CodePoint {
    pub code_point_type: String,
    pub code_point: String,
}

#[derive(Serialize, Deserialize)]
pub struct Radical {
    pub radical_type: String,
    pub radical: String,
}

#[derive(Serialize, Deserialize)]
pub struct Misc {
    pub grade: Option<u8>,
    pub stroke_counts: Vec<u8>,
    pub variants: Option<Vec<Variant>>,
    pub frequency: Option<u16>,
    pub radical_names: Option<Vec<String>>,
    pub legacy_jlpt: Option<u8>,
}

#[derive(Serialize, Deserialize)]
pub struct Variant {
    pub variant_type: String,
    pub variant: String,
}

#[derive(Serialize, Deserialize)]
pub struct DictionaryReference {
    pub dictionary_reference: String,
    pub dictionary: String,
    pub moro_volume: Option<u16>,
    pub moro_page: Option<u16>,
}

#[derive(Serialize, Deserialize)]
pub struct QueryCode {
    pub query_code_type: String,
    pub query_code: String,
    pub skip_misclassification: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ReadingMeaning {
    pub groups: Option<Vec<ReadingMeaningGroup>>,
    pub nanori: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize)]
pub struct ReadingMeaningGroup {
    pub readings: Option<Vec<Reading>>,
    pub meanings: Option<Vec<Meaning>>,
}

#[derive(Serialize, Deserialize)]
pub struct Reading {
    pub reading_type: String,
    pub reading: String,
}

#[derive(Serialize, Deserialize)]
pub struct Meaning {
    pub meaning: String,
    pub language_code: Option<String>,
}

pub mod util {
    use crate::kanjidic::{Misc, ReadingMeaningGroup};

    impl Misc {
        pub fn taught_in_grade(&self) -> Option<String> {
            if self.grade.is_none() {
                return None;
            }

            let grade = self.grade.unwrap();
            let taught_in_grade = match grade {
                1 => Some(String::from("Taught in grade 1.")),
                2 => Some(String::from("Taught in grade 2.")),
                3 => Some(String::from("Taught in grade 3.")),
                4 => Some(String::from("Taught in grade 4.")),
                5 => Some(String::from("Taught in grade 5.")),
                6 => Some(String::from("Taught in grade 6.")),
                8 => Some(String::from("Taught in junior high school.")),
                _ => None,
            };

            return taught_in_grade;
        }

        pub fn is_jinmeiyou(&self) -> bool {
            if self.grade.is_none() {
                return false;
            }

            let grade = self.grade.unwrap();
            return grade == 9 || grade == 10;
        }
    }

    impl ReadingMeaningGroup {
        pub fn english_meanings(&self) -> Option<String> {
            if self.meanings.is_none() {
                return None;
            }

            let meanings = self.meanings.as_ref().unwrap();
            let english_meanings = meanings
                .iter()
                .filter(|m| m.language_code.is_none())
                .map(|m| &*m.meaning)
                .collect::<Vec<&str>>()
                .join(", ");

            return Some(english_meanings);
        }

        pub fn onyomi(&self) -> Option<String> {
            if self.readings.is_none() {
                return None;
            }

            let readings = self.readings.as_ref().unwrap();
            let onyomi = readings
                .iter()
                .filter(|r| r.reading_type == "ja_on")
                .map(|r| &*r.reading)
                .collect::<Vec<&str>>()
                .join(", ");

            return Some(onyomi);
        }

        pub fn kunyomi(&self) -> Option<String> {
            if self.readings.is_none() {
                return None;
            }

            let readings = self.readings.as_ref().unwrap();
            let onyomi = readings
                .iter()
                .filter(|r| r.reading_type == "ja_kun")
                .map(|r| &*r.reading)
                .collect::<Vec<&str>>()
                .join(", ");

            return Some(onyomi);
        }
    }
}
