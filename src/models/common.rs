use rocket::serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct DefaultContext<T> {
    pub page_title: String,
    pub search_endpoint: String,
    pub model: T,
}

#[derive(Serialize, Deserialize)]
pub struct Pagination {
    pub current_offset: u32,
    pub limit: u8,
    pub next_offset: u32,
    pub total_records: u32,
}
