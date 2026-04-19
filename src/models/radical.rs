use matane::dictionary::radical::RadicalOverview;
use serde::{Deserialize, Serialize};

use crate::models::common::Pagination;

#[derive(Serialize, Deserialize)]
pub struct RadicalListModel {
    pub pagination: Pagination,
    pub radicals: Vec<RadicalOverview>,
}
