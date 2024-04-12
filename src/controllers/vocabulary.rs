use matane::dictionary::transformations;
use rocket::{get, State};
use rocket_dyn_templates::{context, Template};

use crate::{
    database::{kanji::KanjiDictionaryPtr, vocabulary::JapaneseDictionaryPtr},
    models::{
        common::DefaultContext,
        vocabulary::{
            VocabularyDetailModel, VocabularySearchEmptyModel, VocabularySearchResultsModel,
        },
    },
};

#[get("/id/<id>")]
pub fn get_by_id(
    id: u32,
    japanese_dictionary: &State<JapaneseDictionaryPtr>,
    kanji_dictionary: &State<KanjiDictionaryPtr>,
) -> Option<Template> {
    match japanese_dictionary.get_by_id(id) {
        Some(e) => {
            let model =
                match VocabularyDetailModel::new(e, |id| kanji_dictionary.get_by_literal(id)) {
                    Some(m) => m,
                    None => return None,
                };

            let context = DefaultContext {
                page_title: format!("Entry for {:?}", model.main_word),
                search_endpoint: "../search".to_owned(),
                model,
            };

            Some(Template::render(
                "vocabulary_detail",
                context! {context: &context},
            ))
        }
        None => None,
    }
}

#[get("/search?<query>")]
pub fn search(query: &str, japanese_dictionary: &State<JapaneseDictionaryPtr>) -> Template {
    let entries = japanese_dictionary.search(query);
    let results = transformations::entries_to_overviews(&entries);

    if !results.is_empty() {
        let context = DefaultContext {
            page_title: format!("Search results for {query}"),
            search_endpoint: "./search".to_owned(),
            model: VocabularySearchResultsModel {
                query: query.to_string(),
                results,
            },
        };
        Template::render("vocabulary_search_results", context! {context: &context})
    } else {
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
