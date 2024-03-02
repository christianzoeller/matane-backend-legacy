use rocket::{get, State};
use rocket_dyn_templates::{context, Template};

use crate::{
    database::vocabulary::JapaneseDictionaryPtr,
    models::{common::DefaultContext, vocabulary::VocabularyDetailModel},
};

#[get("/id/<id>")]
pub fn get_by_id(id: u32, japanese_dictionary: &State<JapaneseDictionaryPtr>) -> Template {
    match japanese_dictionary.get_by_id(id) {
        Some(e) => {
            let context = DefaultContext {
                page_title: format!("Entry for {:?}", e.id),
                model: VocabularyDetailModel { id: e.id },
            };
            Template::render("kanji_detail", context! {context: &context})
        }
        None => Template::render("error/404", context! {}),
    }
}
