use std::process::{Command, Output};
use std::{fmt, fs, io};

use matane::jmdict;

use super::JapaneseDictionary;

pub struct TransientJapaneseDictionary<'a> {
    entries: Vec<&'a jmdict::Entry>,
}

type Result<T> = std::result::Result<T, TransientJapaneseDictionaryError>;

#[derive(Debug, Clone)]
pub enum TransientJapaneseDictionaryError {
    FailedToReadEnvironmentVariables,
    FailedToConvertJmdict,
    FailedToParseJmdict,
}

impl fmt::Display for TransientJapaneseDictionaryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            TransientJapaneseDictionaryError::FailedToReadEnvironmentVariables => {
                write!(f, "failed to read environment variables")
            }
            TransientJapaneseDictionaryError::FailedToConvertJmdict => {
                write!(f, "failed to convert JMdict from XML to JSON")
            }
            TransientJapaneseDictionaryError::FailedToParseJmdict => {
                write!(f, "failed to parse JMdict JSON")
            }
        }
    }
}

impl<'a> TransientJapaneseDictionary<'a> {
    pub fn new() -> Result<Self> {
        if dotenvy::dotenv().is_err() {
            return Err(TransientJapaneseDictionaryError::FailedToReadEnvironmentVariables);
        }

        let json_path = match dotenvy::var("JMDICT_JSON_PATH") {
            Ok(p) => p,
            Err(_) => {
                return Err(TransientJapaneseDictionaryError::FailedToReadEnvironmentVariables)
            }
        };

        let mut jmdict = parse_jmdict_json(&json_path);
        if jmdict.is_none() {
            println!("Converting JMdict from XML to JSON...");

            let xml_path = match dotenvy::var("JMDICT_XML_PATH") {
                Ok(p) => p,
                Err(_) => {
                    return Err(TransientJapaneseDictionaryError::FailedToReadEnvironmentVariables)
                }
            };

            match create_jmdict_json(&xml_path, &json_path) {
                Ok(output) => print!("{:?}", output.stdout),
                Err(_) => return Err(TransientJapaneseDictionaryError::FailedToConvertJmdict),
            }

            jmdict = parse_jmdict_json(&json_path);
            if jmdict.is_none() {
                return Err(TransientJapaneseDictionaryError::FailedToParseJmdict);
            }
        }

        let jmdict_box = Box::new(jmdict.unwrap());
        let jmdict_file = Box::leak(jmdict_box);

        Ok(Self {
            entries: jmdict_file.entries.iter().collect(),
        })
    }
}

impl<'a> JapaneseDictionary for TransientJapaneseDictionary<'a> {
    fn get_by_id(&self, id: u32) -> Option<&jmdict::Entry> {
        match self.entries.iter().find(|&w| w.id == id) {
            Some(w) => Some(w),
            None => None,
        }
    }
}

fn create_jmdict_json(xml_path: &str, json_path: &str) -> io::Result<Output> {
    Command::new("./tools/dictionary-importer/bin/dictionary-importer")
        .arg("jmdict")
        .arg(xml_path)
        .arg(json_path)
        .output()
}

fn parse_jmdict_json(path: &str) -> Option<jmdict::File> {
    let contents = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to read {path}: {e}");
            return None;
        }
    };

    let file: jmdict::File = match serde_json::from_str(&contents) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Failed to parse JSON: {e}");
            return None;
        }
    };

    Some(file)
}
