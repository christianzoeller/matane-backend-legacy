use rocket::{get, State};
use rocket_dyn_templates::{context, Template};
use matane::kanjidic::Kanji;

#[get("/kanji/<id>")]
pub fn get_by_id(id: u32, kanji: &State<&Vec<Kanji>>) -> Template {
    let k = kanji.iter().find(|&k| k.id == id);

    return if k.is_some() {
        Template::render("kanji_detail", context! {kanji: &k})
    } else {
        Template::render("error/404", context! {})
    }
}