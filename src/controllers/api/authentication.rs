use rocket::{delete, post, serde::json::Json, State};

use crate::{
    database::authentication::AuthenticationServicePtr,
    models::authentication::{
        AuthenticationResponseModel, DeleteRequestModel, LoginRequestModel, RegisterRequestModel,
        UserModel,
    },
};

// TODO evaluate whether Option is the correct response type here

#[post("/register", format = "json", data = "<register_request>")]
pub async fn register(
    register_request: Json<RegisterRequestModel>,
    authentication_service: &State<AuthenticationServicePtr>,
) -> Option<Json<AuthenticationResponseModel>> {
    match authentication_service
        .register(&register_request.user_name, &register_request.password)
        .await
    {
        Ok((user_id, token)) => {
            let response = AuthenticationResponseModel {
                user: UserModel {
                    id: user_id,
                    user_name: register_request.user_name.clone(),
                },
                token,
            };

            // TODO remove later on
            match authentication_service.print_user_info().await {
                Ok(_) => {}
                Err(e) => println!("{:?}", e),
            };

            return Some(Json(response));
        }
        Err(_) => return None,
    }
}

#[post("/login", format = "json", data = "<login_request>")]
pub async fn login(
    login_request: Json<LoginRequestModel>,
    authentication_service: &State<AuthenticationServicePtr>,
) -> Option<Json<AuthenticationResponseModel>> {
    match authentication_service
        .login(&login_request.user_name, &login_request.password)
        .await
    {
        Ok((user_id, token)) => {
            let response = AuthenticationResponseModel {
                user: UserModel {
                    id: user_id,
                    user_name: login_request.user_name.clone(),
                },
                token,
            };

            // TODO remove later on
            match authentication_service.print_user_info().await {
                Ok(_) => {}
                Err(e) => println!("{:?}", e),
            };

            return Some(Json(response));
        }
        Err(_) => return None,
    }
}

#[delete("/delete", format = "json", data = "<delete_request>")]
pub async fn delete_user(
    delete_request: Json<DeleteRequestModel>,
    authentication_service: &State<AuthenticationServicePtr>,
) -> Json<bool> {
    match authentication_service
        .delete_user(delete_request.id, &delete_request.token)
        .await
    {
        Ok(_) => {
            // TODO remove later on
            match authentication_service.print_user_info().await {
                Ok(_) => {}
                Err(e) => println!("{:?}", e),
            };

            Json(true)
        }
        Err(_) => Json(false),
    }
}
