use std::net::{IpAddr, Ipv4Addr};

use matane_rs::{controllers, database};
use rocket::routes;
use rocket_dyn_templates::handlebars::handlebars_helper;
use rocket_dyn_templates::Template;

handlebars_helper!(is_some_string: |optional: Option<String>| optional.is_some());
handlebars_helper!(unwrap_string: |optional: Option<String>| optional.unwrap());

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

    let radical_dictionary = match database::radical::new_radical_dicationary() {
        Ok(dictionary) => dictionary,
        Err(_) => panic!("Failed to create radical dictionary."),
    };

    //let lesson_collection = match database::lesson::new_lesson_collection() {
    //    Ok(collection) => collection,
    //    Err(_) => panic!("Failed to create lesson collection."),
    //};

    let config = rocket::Config {
        address: IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0)),
        port: 8080,
        ..Default::default()
    };

    rocket::build()
        .configure(&config)
        .manage(kanji_dictionary)
        .manage(japanese_dictionary)
        .manage(radical_dictionary)
        //.manage(lesson_collection)
        /*
        .mount(
            "/",
            routes![controllers::index::index, controllers::index::about],
        )
        */
        .mount(
            "/api/kanji/",
            routes![
                controllers::api::kanji::get_by_id,
                controllers::api::kanji::get_by_literal,
                controllers::api::kanji::get_entry_by_id,
                controllers::api::kanji::get_most_frequent
            ],
        )
        //.mount(
        //    "/api/lesson/",
        //    routes![
        //        controllers::api::lesson::get_by_id,
        //        controllers::api::lesson::get_all
        //    ],
        //)
        .mount(
            "/api/radical/",
            routes![
                controllers::api::radical::get_all,
                controllers::api::radical::get_by_literal,
                controllers::api::radical::list,
                controllers::api::radical::get_kanji_containing_radicals
            ],
        )
        .mount(
            "/api/vocabulary/",
            routes![
                controllers::api::vocabulary::get_by_id,
                controllers::api::vocabulary::get_entry_by_id,
                controllers::api::vocabulary::search
            ],
        )
        /*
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
        */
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
