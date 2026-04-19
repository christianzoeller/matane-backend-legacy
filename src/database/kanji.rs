use matane::kanjidic;
use transient::TransientKanjiDictionary;

mod transient;

pub trait KanjiDictionary {
    fn get_by_id(&self, id: u32) -> Option<&kanjidic::Kanji>;
    fn get_by_literal(&self, literal: &str) -> Option<&kanjidic::Kanji>;

    fn most_common(&self, offset: u32, limit: u32) -> Vec<&kanjidic::Kanji>;

    fn get_radicals_for_kanji_by_literal(&self, literal: &str) -> Option<&Vec<char>>;
}

pub type KanjiDictionaryPtr = Box<dyn KanjiDictionary + Send + Sync>;

#[derive(Debug, Clone)]
pub struct KanjiDictionaryError;

type Result<T> = std::result::Result<T, KanjiDictionaryError>;

pub fn new_kanji_dictionary() -> Result<KanjiDictionaryPtr> {
    match TransientKanjiDictionary::new() {
        Ok(dictionary) => Ok(Box::new(dictionary)),
        Err(e) => {
            println!("Failed to create kanji dictionary: {:?}", e);
            Err(KanjiDictionaryError)
        }
    }
}
