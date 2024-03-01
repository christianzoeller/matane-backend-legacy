use crate::{
    database::kanji::KanjiDictionaryPtr,
    models::{
        common::Pagination,
        kanji::{KanjiDetailModel, KanjiListModel},
    },
};
use matane::dictionary::kanji::KanjiOverview;
use rocket::{get, response::Redirect, uri, State};
use rocket_dyn_templates::{context, Template};

#[get("/id/<id>")]
pub fn get_by_id(id: u32, kanji_dictionary: &State<KanjiDictionaryPtr>) -> Template {
    let k = kanji_dictionary.get_by_id(id);

    if let Some(k) = k {
        let context = KanjiDetailModel::new(k);
        Template::render("kanji_detail", context! {kanji: &context})
    } else {
        Template::render("error/404", context! {})
    }
}

#[get("/default", rank = 1)]
pub fn list_default() -> Redirect {
    Redirect::to(uri!("/kanji", get_most_common(0, 30)))
}

#[get("/most-common?<offset>&<limit>", rank = 2)]
pub fn get_most_common(
    offset: u32,
    limit: u8,
    kanji_dictionary: &State<KanjiDictionaryPtr>,
) -> Template {
    let kanji = kanji_dictionary.most_common(offset, limit as u32);
    let kanji_list: Vec<KanjiOverview> = kanji
        .iter()
        .filter_map(|k| match KanjiOverview::new(k) {
            Ok(k) => Some(k),
            Err(e) => {
                println!("Failed to create kanji overview: {:?}", e);
                None
            }
        })
        .collect();

    let context = KanjiListModel {
        name: "Most commonly used Kanji".to_owned(),
        description: MOST_FREQUENT_DESCRIPTION.to_owned(),
        first_index: offset + 1,
        pagination: Pagination {
            current_offset: offset,
            limit,
            next_offset: 3, // TODO find a way to calculate this without having to code it into the dictionary
            total_records: 2136, // TODO see above
        },
        kanji: kanji_list,
    };
    Template::render("kanji_list", context! {kanji: &context})
}

const MOST_FREQUENT_DESCRIPTION: &str = "These are the most commonly used Kanji. The order follows the ranking \
    given by the <a href=\"https://www.edrdg.org/wiki/index.php/KANJIDIC_Project\">KANJIDIC project</a>. \
    According to the maintainers of the project: The data is based on an analysis of word frequencies in \
    the Mainichi Shimbun over 4 years by Alexandre Girardi. Note: (a) these frequencies are biased towards \
    words and kanji used in newspaper articles, and (b) the relative frequencies for the last few hundred kanji \
    so graded is quite imprecise.";
