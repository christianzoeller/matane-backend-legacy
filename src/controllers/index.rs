use rocket::get;
use rocket_dyn_templates::context;
use rocket_dyn_templates::Template;

use crate::models::common::DefaultContext;

#[get("/")]
pub fn index() -> Template {
    let context = DefaultContext {
        page_title: "Matane".to_owned(),
        search_endpoint: "vocabulary/search".to_owned(),
        model: 0,
    };
    Template::render("index", context! {context: &context})
}

#[get("/about")]
pub fn about() -> Template {
    let context = DefaultContext {
        page_title: "About Matane".to_owned(),
        search_endpoint: "../vocabulary/search".to_owned(),
        model: 0,
    };
    Template::render("about", context! {context: &context})
}
