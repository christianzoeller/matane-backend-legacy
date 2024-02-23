use rocket::{get, State};
use rocket_dyn_templates::{context, Template};
use matane::kanjidic::Kanji;

#[get("/kanji/<ucs>")]
pub fn get_by_id(ucs: &str, kanji: &State<&Vec<Kanji>>) -> Template {
    let k = kanji.iter().find(|&k| {
        let code_point = k.codepoints.iter().find(|&c| c.code_point_type == "ucs");
        return if code_point.is_some() {
            code_point.unwrap().code_point == ucs
        } else { false }
    });

    return if k.is_some() {
        Template::render("kanji_detail", context! {kanji: &k})
    } else {
        Template::render("error/404", context! {})
    }
}