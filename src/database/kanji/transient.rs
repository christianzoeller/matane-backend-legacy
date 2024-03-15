use std::process::{Command, Output};
use std::{fmt, fs, io};

use crate::database::kanji::KanjiDictionary;
use matane::kanjidic;

pub struct TransientKanjiDictionary<'a> {
    kanji: Vec<&'a kanjidic::Kanji>,
    kanji_by_frequency: Vec<&'a kanjidic::Kanji>,
}

type Result<T> = std::result::Result<T, TransientKanjiDictionaryError>;

#[derive(Debug, Clone)]
pub enum TransientKanjiDictionaryError {
    FailedToReadEnvironmentVariables,
    FailedToConvertKanjidic,
    FailedToParseKanjidic,
}

impl fmt::Display for TransientKanjiDictionaryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            TransientKanjiDictionaryError::FailedToReadEnvironmentVariables => {
                write!(f, "failed to read environment variables")
            }
            TransientKanjiDictionaryError::FailedToConvertKanjidic => {
                write!(f, "failed to convert KANJIDIC from XML to JSON")
            }
            TransientKanjiDictionaryError::FailedToParseKanjidic => {
                write!(f, "failed to parse KANJIDIC JSON")
            }
        }
    }
}

impl<'a> TransientKanjiDictionary<'a> {
    pub fn new() -> Result<Self> {
        if dotenvy::dotenv().is_err() {
            return Err(TransientKanjiDictionaryError::FailedToReadEnvironmentVariables);
        }

        let json_path = match dotenvy::var("KANJIDIC_JSON_PATH") {
            Ok(p) => p,
            Err(_) => return Err(TransientKanjiDictionaryError::FailedToReadEnvironmentVariables),
        };

        let mut kanjidic = parse_kanjidic_json(&json_path);
        if kanjidic.is_none() {
            println!("Converting KANJIDIC from XML to JSON...");

            let xml_path = match dotenvy::var("KANJIDIC_XML_PATH") {
                Ok(p) => p,
                Err(_) => {
                    return Err(TransientKanjiDictionaryError::FailedToReadEnvironmentVariables)
                }
            };

            match create_kanjidic_json(&xml_path, &json_path) {
                Ok(output) => print!("{:?}", output.stdout),
                Err(_) => return Err(TransientKanjiDictionaryError::FailedToConvertKanjidic),
            }

            kanjidic = parse_kanjidic_json(&json_path);
            if kanjidic.is_none() {
                return Err(TransientKanjiDictionaryError::FailedToParseKanjidic);
            }
        }

        let kanjidic_box = Box::new(kanjidic.unwrap());
        let kanjidic_file = Box::leak(kanjidic_box);

        let mut kanji_by_frequency: Vec<&kanjidic::Kanji> = kanjidic_file
            .kanji
            .iter()
            .filter(|&k| k.misc.frequency.is_some())
            .collect();
        kanji_by_frequency.sort_by(|a, b| {
            let a_frequency = a.misc.frequency.unwrap();
            let b_frequency = b.misc.frequency.unwrap();
            a_frequency.cmp(&b_frequency)
        });

        Ok(Self {
            kanji: kanjidic_file.kanji.iter().collect(),
            kanji_by_frequency,
        })
    }
}

impl<'a> KanjiDictionary for TransientKanjiDictionary<'a> {
    fn get_by_id(&self, id: u32) -> Option<&kanjidic::Kanji> {
        match self.kanji.iter().find(|&k| k.id == id) {
            Some(k) => Some(k),
            None => None,
        }
    }

    fn get_by_literal(&self, literal: char) -> Option<&kanjidic::Kanji> {
        let id = literal as u32;
        match self.kanji.iter().find(|&k| k.id == id) {
            Some(k) => Some(k),
            None => None,
        }
    }

    fn most_common(&self, offset: u32, limit: u32) -> Vec<&kanjidic::Kanji> {
        self.kanji_by_frequency
            .iter()
            .skip(offset as usize)
            .take(limit as usize)
            .map(|&k| k)
            .collect()
    }
}

fn create_kanjidic_json(xml_path: &str, json_path: &str) -> io::Result<Output> {
    Command::new("./tools/dictionary-importer/bin/dictionary-importer")
        .arg("kanjidic")
        .arg(xml_path)
        .arg(json_path)
        .output()
}

fn parse_kanjidic_json(path: &str) -> Option<kanjidic::File> {
    let contents = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to read {path}: {e}");
            return None;
        }
    };

    let file: kanjidic::File = match serde_json::from_str(&contents) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Failed to parse JSON: {e}");
            return None;
        }
    };

    Some(file)
}
