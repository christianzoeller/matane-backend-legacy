use rocket::serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct UserModel {
    pub id: i64,
    pub user_name: String,
}

#[derive(Serialize, Deserialize)]
pub struct RegisterRequestModel {
    pub user_name: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct LoginRequestModel {
    pub user_name: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct DeleteRequestModel {
    pub id: i64,
    pub token: String,
}

#[derive(Serialize, Deserialize)]
pub struct AuthenticationResponseModel {
    pub user: UserModel,
    pub token: String,
}
