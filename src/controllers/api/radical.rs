use matane::dictionary::radical::RadicalDetail;
use rocket::{get, serde::json::Json, State};

use crate::{
    database::radical::RadicalDictionaryPtr,
    models::{common::Pagination, radical::RadicalListModel},
};

#[get("/literal/<literal>")]
pub fn get_by_literal<'a>(
    literal: &str,
    radical_dictionary: &'a State<RadicalDictionaryPtr>,
) -> Option<Json<&'a RadicalDetail>> {
    match radical_dictionary.get_by_literal(literal) {
        Some(r) => Some(Json(r)),
        None => None,
    }
}

#[get("/list?<offset>&<limit>")]
pub fn list(
    offset: u32,
    limit: u8,
    radical_dictionary: &State<RadicalDictionaryPtr>,
) -> Option<Json<RadicalListModel>> {
    let radicals = radical_dictionary.list(offset, limit);

    let total_records = radical_dictionary.get_number_of_radicals();
    let next_offset = offset + limit as u32;

    let model = RadicalListModel {
        pagination: Pagination {
            current_offset: offset,
            limit,
            next_offset: next_offset, // TODO find a way to calculate this without having to code it into the dictionary
            total_records,
        },
        radicals: radicals,
    };

    return Some(Json(model));
}
