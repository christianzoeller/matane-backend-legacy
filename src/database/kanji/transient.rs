use std::io::BufRead;
use std::process::{Command, Output};
use std::{fmt, fs, io};

use crate::database::kanji::KanjiDictionary;
use matane::{kanjidic, kradfile};

pub struct TransientKanjiDictionary<'a> {
    kanji: Vec<&'a kanjidic::Kanji>,
    kanji_by_frequency: Vec<&'a kanjidic::Kanji>,
    kradfile_kanji: Vec<&'a kradfile::Kanji>,
}

type Result<T> = std::result::Result<T, TransientKanjiDictionaryError>;

#[derive(Debug)]
pub enum TransientKanjiDictionaryError {
    FailedToReadEnvironmentVariables(dotenvy::Error),
    FailedToConvertKanjidic,
    FailedToParseKanjidic,
    FailedToParseKradfile(KradfileError),
}

type KradfileResult<T> = std::result::Result<T, KradfileError>;

#[derive(Debug)]
pub enum KradfileError {
    FailedToOpenFile(io::Error),
}

impl From<io::Error> for KradfileError {
    fn from(error: io::Error) -> Self {
        KradfileError::FailedToOpenFile(error)
    }
}

impl fmt::Display for KradfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KradfileError::FailedToOpenFile(e) => {
                write!(f, "Failed to open file: {}", e)
            }
        }
    }
}

impl From<KradfileError> for TransientKanjiDictionaryError {
    fn from(error: KradfileError) -> Self {
        TransientKanjiDictionaryError::FailedToParseKradfile(error)
    }
}

impl fmt::Display for TransientKanjiDictionaryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TransientKanjiDictionaryError::FailedToReadEnvironmentVariables(e) => {
                write!(f, "Failed to read environment variables:\n{}", e)
            }
            TransientKanjiDictionaryError::FailedToConvertKanjidic => {
                write!(f, "failed to convert KANJIDIC from XML to JSON")
            }
            TransientKanjiDictionaryError::FailedToParseKanjidic => {
                write!(f, "failed to parse KANJIDIC JSON")
            }
            TransientKanjiDictionaryError::FailedToParseKradfile(e) => {
                write!(f, "Failed to parse KRADFILE:\n{}", e)
            }
        }
    }
}

impl From<dotenvy::Error> for TransientKanjiDictionaryError {
    fn from(error: dotenvy::Error) -> Self {
        TransientKanjiDictionaryError::FailedToReadEnvironmentVariables(error)
    }
}

impl<'a> TransientKanjiDictionary<'a> {
    pub fn new() -> Result<Self> {
        dotenvy::dotenv()?;
        let kradfile_path = dotenvy::var("KRADFILE_PATH")?;
        let json_path = dotenvy::var("KANJIDIC_JSON_PATH")?;

        let mut kanjidic = parse_kanjidic_json(&json_path);
        if kanjidic.is_none() {
            println!("Converting KANJIDIC from XML to JSON...");

            let xml_path = dotenvy::var("KANJIDIC_XML_PATH")?;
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

        let kradfile_kanji = parse_kradfile(&kradfile_path)?;
        let kradfile_kanji_box = Box::new(kradfile_kanji);
        let kradfile_kanji_static = Box::leak(kradfile_kanji_box);

        Ok(Self {
            kanji: kanjidic_file.kanji.iter().collect(),
            kanji_by_frequency,
            kradfile_kanji: kradfile_kanji_static.iter().collect(),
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

    fn get_radicals_for_kanji_by_literal(&self, literal: &str) -> Option<&Vec<char>> {
        self.kradfile_kanji
            .iter()
            .find(|&k| k.literal.to_string() == literal)
            .map(|&k| &k.radicals)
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

fn parse_kradfile(path: &str) -> KradfileResult<Vec<kradfile::Kanji>> {
    let file = fs::File::open(path)?;
    let reader = io::BufReader::new(file);

    let mut kanji = Vec::new();
    for line_result in reader.lines() {
        let line = line_result?;

        let mut literal: Option<char> = None;
        let mut radicals = Vec::new();
        for (char_index, c) in line.chars().enumerate() {
            // Lines starting with a hashtag are comments
            if char_index == 0 && c == '#' {
                break;
            }

            // Ignore empty lines
            if char_index == 0 && c == ' ' {
                break;
            }

            // In relevant lines, characters 2 to 4 are a space followed by a colon
            // followed by a space
            if char_index > 0 && char_index < 4 {
                continue;
            }

            // In relevant lines, the first character is the current kanji
            if char_index == 0 {
                literal = Some(c);
            } else if c != ' ' {
                // There are spaces between the radicals
                radicals.push(c);
            }
        }

        if let Some(l) = literal {
            let k = kradfile::Kanji {
                literal: l,
                radicals: radicals,
            };
            kanji.push(k);
        }
    }

    return Ok(kanji);
}
