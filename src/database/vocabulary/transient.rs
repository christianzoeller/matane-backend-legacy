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

    fn search(&self, query: &str) -> Option<Vec<&jmdict::Entry>> {
        struct SearchResult<'a> {
            entry: &'a jmdict::Entry,
            matches: Vec<(usize, bool)>,
        }

        impl<'a> SearchResult<'a> {
            fn score(&self) -> f32 {
                let mut score = 0.0;
                for (position, is_exact) in self.matches.iter() {
                    let pos_factor = 1.0 / *position as f32;
                    if *is_exact {
                        score += 3.0 * pos_factor;
                    } else {
                        score += 1.0 * pos_factor;
                    }
                }

                let lang_factor = 1.0 + self.entry.number_of_languages() as f32 * 0.1;
                let prio_factor = 1.0 + self.entry.priorities().len() as f32 * 0.25;

                score * lang_factor * prio_factor
            }
        }

        let mut search_results: Vec<SearchResult> = Vec::new();

        let is_japanese = !query.chars().any(|c| c.is_ascii());
        if is_japanese {
            for entry in self.entries.iter() {
                let mut search_result: Option<SearchResult> = None;
                match entry.kanji_elements.as_ref() {
                    Some(elements) => {
                        for (i, element) in elements.iter().enumerate() {
                            let contains = element.kanji.contains(query);
                            if !contains {
                                continue;
                            }

                            if search_result.is_none() {
                                search_result = Some(SearchResult {
                                    entry,
                                    matches: vec![(i + 1, element.kanji == query)],
                                });
                            } else {
                                search_result
                                    .as_mut()
                                    .unwrap()
                                    .matches
                                    .push((i + 1, element.kanji == query));
                            }
                        }
                    }
                    None => {}
                }

                if search_result.is_none() {
                    for (i, element) in entry.reading_elements.iter().enumerate() {
                        let contains = element.reading.contains(query);
                        if !contains {
                            continue;
                        }

                        if search_result.is_none() {
                            search_result = Some(SearchResult {
                                entry,
                                matches: vec![(i + 1, element.reading == query)],
                            });
                        } else {
                            search_result
                                .as_mut()
                                .unwrap()
                                .matches
                                .push((i + 1, element.reading == query));
                        }
                    }
                }

                if search_result.is_some() {
                    search_results.push(search_result.unwrap());
                }
            }
        } else {
            let query_lowercase = query.to_lowercase();
            for entry in self.entries.iter() {
                let mut search_result: Option<SearchResult> = None;
                for (i, sense) in entry.senses.iter().enumerate() {
                    match sense.glosses.as_ref() {
                        Some(glosses) => {
                            for (j, gloss) in glosses.iter().enumerate() {
                                if gloss.language.is_some() {
                                    continue;
                                }

                                let word = gloss.word.to_lowercase();
                                let contains = word.contains(&query_lowercase);
                                if !contains {
                                    continue;
                                }

                                let exact_match = word == query_lowercase;
                                let position = (i + 1) * (j + 1);
                                if search_result.is_none() {
                                    search_result = Some(SearchResult {
                                        entry,
                                        matches: vec![(position, exact_match)],
                                    });
                                } else {
                                    search_result
                                        .as_mut()
                                        .unwrap()
                                        .matches
                                        .push((position, exact_match));
                                }
                            }
                        }
                        None => {}
                    }
                }

                if search_result.is_some() {
                    search_results.push(search_result.unwrap());
                }
            }
        }

        if search_results.is_empty() {
            None
        } else {
            search_results.sort_by(|a, b| b.score().total_cmp(&a.score()));

            let mut results: Vec<&jmdict::Entry> = Vec::new();
            let mut counter = 0;
            for result in search_results.iter() {
                if counter >= 30 {
                    break;
                }

                results.push(result.entry);
                counter += 1;
            }

            Some(results)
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
