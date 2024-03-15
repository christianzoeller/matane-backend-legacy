use matane::kanjidic;
use rocket::{get, serde::json::Json, State};

use crate::{database::kanji::KanjiDictionaryPtr, models::kanji::KanjiDetailModel};

#[get("/id/<id>")]
pub fn get_by_id(
    id: u32,
    kanji_dictionary: &State<KanjiDictionaryPtr>,
) -> Option<Json<KanjiDetailModel>> {
    match kanji_dictionary.get_by_id(id) {
        Some(k) => Some(Json(KanjiDetailModel::new(k))),
        None => None,
    }
}

#[get("/entry/id/<id>")]
pub fn get_entry_by_id(
    id: u32,
    kanji_dictionary: &State<KanjiDictionaryPtr>,
) -> Option<Json<&kanjidic::Kanji>> {
    match kanji_dictionary.get_by_id(id) {
        Some(k) => Some(Json(k)),
        None => None,
    }
}
