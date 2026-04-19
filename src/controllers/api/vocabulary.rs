use matane::{
    dictionary::{transformations, vocabulary::VocabularyOverview},
    jmdict,
};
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
            let response = match VocabularyDetailModel::new(e, |literal| {
                kanji_dictionary.get_by_literal(literal)
            }) {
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
    let results = transformations::entries_to_overviews(&entries);
    return Json(results);
}
