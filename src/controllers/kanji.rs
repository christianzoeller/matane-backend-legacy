use rocket::{get, State};
use rocket_dyn_templates::{context, Template};
use matane::kanjidic;
use crate::models::kanji::KanjiDetailModel;

#[get("/kanji/<id>")]
pub fn get_by_id(id: u32, kanji: &State<&Vec<kanjidic::Kanji>>) -> Template {
    let k = kanji.iter().find(|&k| k.id == id);

    return if k.is_some() {
        let context = KanjiDetailModel::new(k.unwrap());
        Template::render("kanji_detail", context! {kanji: &context})
    } else {
        Template::render("error/404", context! {})
    }
}