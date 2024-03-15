use matane_rs::{controllers, database};
use rocket::response::Redirect;
use rocket::{get, routes};
use rocket_dyn_templates::handlebars::handlebars_helper;
use rocket_dyn_templates::Template;

handlebars_helper!(is_some_string: |optional: Option<String>| optional.is_some());
handlebars_helper!(unwrap_string: |optional: Option<String>| optional.unwrap());

#[get("/")]
fn index() -> Redirect {
    Redirect::to("/kanji/default")
}

#[rocket::main]
async fn main() {
    let kanji_dictionary = match database::kanji::new_kanji_dictionary() {
        Ok(dictionary) => dictionary,
        Err(_) => panic!("Failed to create kanji dictionary."),
    };

    let japanese_dictionary = match database::vocabulary::new_japanese_dictionary() {
        Ok(dictionary) => dictionary,
        Err(_) => panic!("Failed to create japanese dictionary."),
    };

    rocket::build()
        .manage(kanji_dictionary)
        .manage(japanese_dictionary)
        .mount("/", routes![index])
        .mount(
            "/api/kanji/",
            routes![
                controllers::api::kanji::get_by_id,
                controllers::api::kanji::get_entry_by_id
            ],
        )
        .mount(
            "/api/vocabulary/",
            routes![
                controllers::api::vocabulary::get_by_id,
                controllers::api::vocabulary::get_entry_by_id
            ],
        )
        .mount(
            "/kanji/",
            routes![
                controllers::kanji::get_by_id,
                controllers::kanji::get_most_common,
                controllers::kanji::list_default,
            ],
        )
        .mount(
            "/vocabulary/",
            routes![
                controllers::vocabulary::get_by_id,
                controllers::vocabulary::search,
            ],
        )
        .attach(Template::custom(|engines| {
            engines
                .handlebars
                .register_helper("is_some_string", Box::new(is_some_string));

            engines
                .handlebars
                .register_helper("unwrap_string", Box::new(unwrap_string));
        }))
        .launch()
        .await
        .expect("Failed to await server start.");
}
