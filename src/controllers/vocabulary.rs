use matane::dictionary::vocabulary::VocabularyOverview;
use rocket::{get, State};
use rocket_dyn_templates::{context, Template};

use crate::{
    database::vocabulary::JapaneseDictionaryPtr,
    models::{
        common::DefaultContext,
        vocabulary::{
            VocabularyDetailModel, VocabularySearchEmptyModel, VocabularySearchResultsModel,
        },
    },
};

#[get("/id/<id>")]
pub fn get_by_id(id: u32, japanese_dictionary: &State<JapaneseDictionaryPtr>) -> Template {
    match japanese_dictionary.get_by_id(id) {
        Some(e) => {
            let main_word = match e.main_word() {
                Some(w) => w,
                None => "".to_string(),
            };

            let unrestricted_readings = if !e.is_kana_only() {
                Some(e.unrestricted_readings().join(", "))
            } else {
                None
            };

            let word_readings_groups = e.word_readings_groups();

            let context = DefaultContext {
                page_title: format!("Entry for {main_word}"),
                search_endpoint: "../search".to_owned(),
                model: VocabularyDetailModel {
                    main_word,
                    unrestricted_readings,
                    meaning_groups: e.meaning_groups(),
                    has_variants: word_readings_groups.len() > 1,
                    word_readings_groups,
                },
            };
            Template::render("vocabulary_detail", context! {context: &context})
        }
        None => Template::render("error/404", context! {}),
    }
}

#[get("/search?<query>")]
pub fn search(query: &str, japanese_dictionary: &State<JapaneseDictionaryPtr>) -> Template {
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

            let context = DefaultContext {
                page_title: format!("Search results for {query}"),
                search_endpoint: "./search".to_owned(),
                model: VocabularySearchResultsModel {
                    query: query.to_string(),
                    results,
                },
            };
            Template::render("vocabulary_search_results", context! {context: &context})
        }
        None => {
            let context = DefaultContext {
                page_title: format!("Search results for {query}"),
                search_endpoint: "./search".to_owned(),
                model: VocabularySearchEmptyModel {
                    query: query.to_string(),
                },
            };
            Template::render("vocabulary_search_empty", context! {context: &context})
        }
    }
}
