use std::collections::HashSet;

use matane::dictionary::radical::{RadicalDetail, RadicalOverview};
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
            next_offset: next_offset,
            total_records,
        },
        radicals: radicals,
    };

    return Some(Json(model));
}

#[get("/all")]
pub fn get_all(radical_dictionary: &State<RadicalDictionaryPtr>) -> Json<Vec<RadicalOverview>> {
    let total_records = radical_dictionary.get_number_of_radicals() as u8;
    let radicals = radical_dictionary.list(0, total_records);
    return Json(radicals);
}

#[get("/kanji-containing-radicals?<literals>")]
pub fn get_kanji_containing_radicals(
    literals: Vec<String>,
    radical_dictionary: &State<RadicalDictionaryPtr>,
) -> Option<Json<Vec<String>>> {
    let radicals = literals
        .into_iter()
        .map(|l| radical_dictionary.get_by_literal(&l))
        .collect::<Option<Vec<&RadicalDetail>>>();
    match radicals {
        Some(radicals) => {
            let kanji = radicals
                .into_iter()
                .map(|r| r.kanji.iter().map(|k| k).collect::<Vec<&String>>())
                .collect::<Vec<Vec<&String>>>();
            let shared_kanji = intersection(&kanji);
            let response = shared_kanji.map(|k| Json(k));
            return response;
        }
        None => {
            return None;
        }
    }
}

fn intersection(vecs: &Vec<Vec<&String>>) -> Option<Vec<String>> {
    if vecs.is_empty() {
        return None;
    }

    let mut result = vecs[0].clone();
    for vec in &vecs[1..] {
        let set: HashSet<&String> = vec.iter().copied().collect();
        result.retain(|s| set.contains(s));
    }

    let owned_result = result
        .into_iter()
        .map(|s| s.to_owned())
        .collect::<Vec<String>>();
    return Some(owned_result);
}
