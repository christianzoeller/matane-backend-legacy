use rocket::serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct VocabularyDetailModel {
    pub id: u32,
}
