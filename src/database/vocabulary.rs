use matane::jmdict;
use transient::TransientJapaneseDictionary;

mod transient;

pub trait JapaneseDictionary {
    fn get_by_id(&self, id: u32) -> Option<&jmdict::Entry>;
    fn search(&self, query: &str) -> Option<Vec<&jmdict::Entry>>;
}

pub type JapaneseDictionaryPtr = Box<dyn JapaneseDictionary + Send + Sync>;

#[derive(Debug, Clone)]
pub struct JapaneseDictionaryError;

type Result<T> = std::result::Result<T, JapaneseDictionaryError>;

pub fn new_japanese_dictionary() -> Result<JapaneseDictionaryPtr> {
    match TransientJapaneseDictionary::new() {
        Ok(dictionary) => Ok(Box::new(dictionary)),
        Err(e) => {
            println!("Failed to create Japanese dictionary: {:?}", e);
            Err(JapaneseDictionaryError)
        }
    }
}
