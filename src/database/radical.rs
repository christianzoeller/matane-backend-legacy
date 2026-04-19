use matane::dictionary::radical::{RadicalDetail, RadicalOverview};

use crate::database::radical::transient::TransientRadicalDictionary;

mod transient;

pub trait RadicalDictionary {
    fn get_by_literal(&self, literal: &str) -> Option<&RadicalDetail>;

    fn get_number_of_radicals(&self) -> u32;
    fn list(&self, offset: u32, limit: u8) -> Vec<RadicalOverview>;
}

pub type RadicalDictionaryPtr = Box<dyn RadicalDictionary + Send + Sync>;

#[derive(Debug, Clone)]
pub struct RadicalDictionaryError;

type Result<T> = std::result::Result<T, RadicalDictionaryError>;

pub fn new_radical_dicationary() -> Result<RadicalDictionaryPtr> {
    match TransientRadicalDictionary::new() {
        Ok(dictionary) => Ok(Box::new(dictionary)),
        Err(e) => {
            println!("Failed to create radical dictionary: {:?}", e);
            Err(RadicalDictionaryError)
        }
    }
}
