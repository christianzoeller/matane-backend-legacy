use std::{
    fmt, fs,
    io::{self, BufRead},
    num,
};

use matane::{
    dictionary::radical::{RadicalDetail, RadicalDetailError, RadicalOverview},
    radkfile,
};

use crate::database::radical::RadicalDictionary;

pub struct TransientRadicalDictionary {
    number_of_radicals: u32,
    radicals: Vec<RadicalDetail>,
}

type Result<T> = std::result::Result<T, TransientRadicalDictionaryError>;

#[derive(Debug)]
pub enum TransientRadicalDictionaryError {
    FailedToReadEnvironmentVariables(dotenvy::Error),
    FailedToParseRadkfile(io::Error),
    FailedToParseStrokeCount(num::ParseIntError),
    FailedToCreateRadicalDetail(RadicalDetailError),
    FailedToGetNumberOfRadicals(num::TryFromIntError),
}

impl From<dotenvy::Error> for TransientRadicalDictionaryError {
    fn from(error: dotenvy::Error) -> Self {
        TransientRadicalDictionaryError::FailedToReadEnvironmentVariables(error)
    }
}

impl From<io::Error> for TransientRadicalDictionaryError {
    fn from(error: io::Error) -> Self {
        TransientRadicalDictionaryError::FailedToParseRadkfile(error)
    }
}

impl From<num::ParseIntError> for TransientRadicalDictionaryError {
    fn from(error: num::ParseIntError) -> Self {
        TransientRadicalDictionaryError::FailedToParseStrokeCount(error)
    }
}

impl From<RadicalDetailError> for TransientRadicalDictionaryError {
    fn from(error: RadicalDetailError) -> Self {
        TransientRadicalDictionaryError::FailedToCreateRadicalDetail(error)
    }
}

impl From<num::TryFromIntError> for TransientRadicalDictionaryError {
    fn from(error: num::TryFromIntError) -> Self {
        TransientRadicalDictionaryError::FailedToGetNumberOfRadicals(error)
    }
}

impl fmt::Display for TransientRadicalDictionaryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransientRadicalDictionaryError::FailedToReadEnvironmentVariables(e) => {
                write!(f, "Failed to read environment variables:\n{}", e)
            }
            TransientRadicalDictionaryError::FailedToParseRadkfile(e) => {
                write!(f, "Failed to parse RADKFILE:\n{}", e)
            }
            TransientRadicalDictionaryError::FailedToParseStrokeCount(e) => {
                write!(f, "Failed to  parse stroke count:\n{}", e)
            }
            TransientRadicalDictionaryError::FailedToCreateRadicalDetail(e) => {
                write!(f, "Failed to create RadicalDetail:\n{}", e)
            }
            TransientRadicalDictionaryError::FailedToGetNumberOfRadicals(e) => {
                write!(f, "Failed to get number of radicals:\n{}", e)
            }
        }
    }
}

impl TransientRadicalDictionary {
    pub fn new() -> Result<Self> {
        dotenvy::dotenv()?;
        let radkfile_path = dotenvy::var("RADKFILE_PATH")?;

        let radkfile_radicals = parse_radkfile(&radkfile_path)?;
        let radicals = radkfile_radicals
            .iter()
            .map(|r| RadicalDetail::new(r))
            .collect::<std::result::Result<Vec<_>, _>>()?;

        let number_of_radicals = u32::try_from(radicals.len())?;

        Ok(Self {
            number_of_radicals,
            radicals,
        })
    }
}

impl<'a> RadicalDictionary for TransientRadicalDictionary {
    fn get_by_literal(&self, literal: &str) -> Option<&RadicalDetail> {
        match self.radicals.iter().find(|&r| r.literal == literal) {
            Some(radical) => Some(radical),
            None => None,
        }
    }

    fn get_number_of_radicals(&self) -> u32 {
        self.number_of_radicals
    }

    fn list(&self, offset: u32, limit: u8) -> Vec<RadicalOverview> {
        let list = self
            .radicals
            .iter()
            .skip(offset as usize)
            .take(limit as usize)
            .collect::<Vec<&RadicalDetail>>();

        list.into_iter().map(|r| r.into()).collect()
    }
}

fn parse_radkfile(path: &str) -> Result<Vec<radkfile::Radical>> {
    let file = fs::File::open(path)?;
    let reader = io::BufReader::new(file);
    let mut literal: Option<char> = None;
    let mut stroke_count_string = "".to_owned();
    let mut kanji = Vec::new();
    let mut characters = Vec::new();
    for line_result in reader.lines() {
        let line = line_result?;
        let mut radical_line = false;
        let mut kanji_line = false;
        for (char_index, c) in line.chars().enumerate() {
            // Lines starting with a hashtag are comments
            if char_index == 0 && c == '#' {
                break;
            }
            // Ignore empty lines
            if char_index == 0 && c == ' ' {
                break;
            }
            // Relevant lines are either declaring a radical or listing up
            // kanji containing a radical
            if char_index == 0 {
                if c == '$' {
                    radical_line = true;
                    kanji_line = false;
                } else {
                    radical_line = false;
                    kanji_line = true;
                }
            }
            if radical_line {
                // If we already have data when reaching the next radical line, we have to
                // add the last radical to the list
                if kanji.len() > 0 {
                    if let Some(l) = literal {
                        let stroke_count: u8 = stroke_count_string.trim().parse()?;
                        let character = radkfile::Radical {
                            literal: l,
                            stroke_count: stroke_count,
                            kanji: kanji,
                        };
                        characters.push(character);
                        // Reset the data
                        literal = None;
                        stroke_count_string = "".to_owned();
                        kanji = Vec::new();
                    }
                }

                // In radical lines, the third character is the radical
                if char_index == 2 {
                    literal = Some(c);
                } else if char_index == 4 {
                    // The fifth character is a number for the stroke count
                    stroke_count_string += c.to_string().as_str();
                } else if char_index == 5 {
                    // The sixth character is either a number for the stroke count or
                    // a whitespace
                    stroke_count_string += c.to_string().as_str();
                }
                // Every other character is irrelevant
            }
            if kanji_line {
                // In kanji lines, every character is a kanji
                kanji.push(c);
            }
        }
    }
    // Add the last radical to the list
    if let Some(l) = literal {
        let stroke_count: u8 = stroke_count_string.trim().parse()?;
        let character = radkfile::Radical {
            literal: l,
            stroke_count: stroke_count,
            kanji: kanji,
        };
        characters.push(character);
    }
    return Ok(characters);
}
