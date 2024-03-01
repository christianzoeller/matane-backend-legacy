use crate::{database::kanji::KanjiDictionaryPtr, models::kanji::KanjiDetailModel};
use rocket::{get, State};
use rocket_dyn_templates::{context, Template};

#[get("/kanji/<id>")]
pub fn get_by_id(id: u32, kanji_dictionary: &State<KanjiDictionaryPtr>) -> Template {
    let k = kanji_dictionary.get_by_id(id);

    if let Some(k) = k {
        let context = KanjiDetailModel::new(k);
        Template::render("kanji_detail", context! {kanji: &context})
    } else {
        Template::render("error/404", context! {})
    }
}
