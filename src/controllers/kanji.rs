use crate::models::kanji::KanjiDetailModel;
use matane::kanjidic;
use rocket::{get, State};
use rocket_dyn_templates::{context, Template};

#[get("/kanji/<id>")]
pub fn get_by_id(id: u32, kanji: &State<&Vec<kanjidic::Kanji>>) -> Template {
    let k = kanji.iter().find(|&k| k.id == id);

    if let Some(k) = k {
        let context = KanjiDetailModel::new(k);
        Template::render("kanji_detail", context! {kanji: &context})
    } else {
        Template::render("error/404", context! {})
    }
}
