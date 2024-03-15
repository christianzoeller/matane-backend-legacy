use matane::lesson::Lesson;
use rocket::{get, serde::json::Json, State};

use crate::database::lesson::LessonCollectionPtr;

#[get("/id/<id>")]
pub fn get_by_id(id: u32, lesson_collection: &State<LessonCollectionPtr>) -> Option<Json<&Lesson>> {
    match lesson_collection.get_by_id(id) {
        Some(l) => Some(Json(l)),
        None => None,
    }
}

#[get("/all")]
pub fn get_all(lesson_collection: &State<LessonCollectionPtr>) -> Json<&Vec<&Lesson>> {
    Json(lesson_collection.get_all())
}
