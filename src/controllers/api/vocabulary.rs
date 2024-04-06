use matane::{dictionary::vocabulary::VocabularyOverview, jmdict};
use rocket::{get, serde::json::Json, State};

use crate::{
    database::{kanji::KanjiDictionaryPtr, vocabulary::JapaneseDictionaryPtr},
    models::vocabulary::VocabularyDetailModel,
};

#[get("/id/<id>")]
pub fn get_by_id(
    id: u32,
    japanese_dictionary: &State<JapaneseDictionaryPtr>,
    kanji_dictionary: &State<KanjiDictionaryPtr>,
) -> Option<Json<VocabularyDetailModel>> {
    match japanese_dictionary.get_by_id(id) {
        Some(e) => {
            let response =
                match VocabularyDetailModel::new(e, |id| kanji_dictionary.get_by_literal(id)) {
                    Some(m) => m,
                    None => return None,
                };

            return Some(Json(response));
        }
        None => None,
    }
}

#[get("/entry/id/<id>")]
pub fn get_entry_by_id(
    id: u32,
    japanese_dictionary: &State<JapaneseDictionaryPtr>,
) -> Option<Json<&jmdict::Entry>> {
    match japanese_dictionary.get_by_id(id) {
        Some(e) => Some(Json(e)),
        None => None,
    }
}

#[get("/search?<query>")]
pub fn search(
    query: &str,
    japanese_dictionary: &State<JapaneseDictionaryPtr>,
) -> Json<Vec<VocabularyOverview>> {
    let entries = japanese_dictionary.search(query);
    match entries.as_ref() {
        Some(_) => {
            let results: Vec<VocabularyOverview> = entries
                .as_ref()
                .unwrap()
                .iter()
                .filter_map(|e| match VocabularyOverview::new(e) {
                    Ok(e) => Some(e),
                    Err(e) => {
                        println!("Failed to create vocabulary overview: {:?}", e);
                        None
                    }
                })
                .collect();

            Json(results)
        }
        None => Json(Vec::new()),
    }
}
