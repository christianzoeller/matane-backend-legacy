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
