use matane::{dictionary::kanji::KanjiOverview, kanjidic};
use rocket::{get, serde::json::Json, State};

use crate::{
    database::kanji::KanjiDictionaryPtr,
    models::{
        common::Pagination,
        kanji::{KanjiDetailModel, KanjiListModel},
    },
};

#[get("/id/<id>")]
pub fn get_by_id(
    id: u32,
    kanji_dictionary: &State<KanjiDictionaryPtr>,
) -> Option<Json<KanjiDetailModel>> {
    match kanji_dictionary.get_by_id(id) {
        Some(k) => {
            let radicals = kanji_dictionary.get_radicals_for_kanji_by_literal(&k.literal);
            Some(Json(KanjiDetailModel::new(k, radicals)))
        }
        None => None,
    }
}

#[get("/literal/<literal>")]
pub fn get_by_literal(
    literal: &str,
    kanji_dictionary: &State<KanjiDictionaryPtr>,
) -> Option<Json<KanjiDetailModel>> {
    match kanji_dictionary.get_by_literal(literal) {
        Some(k) => {
            let radicals = kanji_dictionary.get_radicals_for_kanji_by_literal(literal);
            Some(Json(KanjiDetailModel::new(k, radicals)))
        }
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

#[get("/most-frequent?<offset>&<limit>")]
pub fn get_most_frequent(
    offset: u32,
    limit: u8,
    kanji_dictionary: &State<KanjiDictionaryPtr>,
) -> Option<Json<KanjiListModel>> {
    let kanji = kanji_dictionary.most_common(offset, limit as u32);
    let kanji_list: Vec<KanjiOverview> = kanji
        .iter()
        .filter_map(|k| match KanjiOverview::new(k) {
            Ok(k) => Some(k),
            Err(e) => {
                println!("Failed to create kanji overview: {:?}", e);
                None
            }
        })
        .collect();

    let total_records = 2136; // TODO this should not be hard-coded
    let next_offset = offset + limit as u32;

    let model = KanjiListModel {
        name: "Most commonly used Kanji".to_owned(), // TODO remove
        description: "".to_owned(),                  // TODO remove
        pagination: Pagination {
            current_offset: offset,
            limit,
            next_offset: next_offset, // TODO find a way to calculate this without having to code it into the dictionary
            total_records,
        },
        previous_page: None,
        next_page: None,
        kanji: kanji_list,
    };

    return Some(Json(model));
}
