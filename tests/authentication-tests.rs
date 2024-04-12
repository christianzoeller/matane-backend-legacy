extern crate matane_rs;

use matane_rs::database;

#[tokio::test]
async fn registering_and_deleting_users_works() {
    let authentication_service = match database::authentication::new_authentication_service().await
    {
        Ok(service) => service,
        Err(_) => panic!("Failed to create authentication service."),
    };

    let (user_id, token) = authentication_service
        .register("test-user", "test-password")
        .await
        .expect("Failed to register user.");

    authentication_service
        .delete_user(user_id, &*token)
        .await
        .expect("Failed to delete user.");
}
