use std::{env, fmt};

use sqlx::postgres::PgPool;
use uuid::Uuid;

// TODO keep track of whether we can at some point create a trait for this
// to achieve consistency with the other services
pub struct PersistentAuthenticationService {
    pg_pool: PgPool,
}

unsafe impl Send for PersistentAuthenticationService {}
unsafe impl Sync for PersistentAuthenticationService {}

pub type AuthenticationServicePtr = Box<PersistentAuthenticationService>;

pub async fn new_authentication_service() -> Result<AuthenticationServicePtr> {
    match PersistentAuthenticationService::new().await {
        Ok(service) => Ok(Box::new(service)),
        Err(e) => {
            println!("Failed to create authentication service: {:?}", e);
            Err(e)
        }
    }
}

type Result<T> = std::result::Result<T, AuthenticationServiceError>;

#[derive(Debug, Clone, Copy)]
pub enum AuthenticationServiceError {
    FailedToReadEnvironmentVariables,
    FailedToConnectToDatabase,
    FailedToRegisterUser,
    FailedToCreateAuthenticationToken,
    FailedToLoginUser,
    FailedToGetAuthenticationToken,
    FailedToAuthenticateUser,
    FailedToDeleteUser,
    FailedToQueryUsers,
}

impl fmt::Display for AuthenticationServiceError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            AuthenticationServiceError::FailedToReadEnvironmentVariables => {
                write!(f, "failed to read environment variables")
            }
            AuthenticationServiceError::FailedToConnectToDatabase => {
                write!(f, "failed to connect to database")
            }
            AuthenticationServiceError::FailedToRegisterUser => {
                write!(f, "failed to register user")
            }
            AuthenticationServiceError::FailedToCreateAuthenticationToken => {
                write!(f, "failed to create authentication token")
            }
            AuthenticationServiceError::FailedToLoginUser => {
                write!(f, "failed to login user")
            }
            AuthenticationServiceError::FailedToGetAuthenticationToken => {
                write!(f, "failed to get authentication token")
            }
            AuthenticationServiceError::FailedToAuthenticateUser => {
                write!(f, "failed to authenticate user")
            }
            AuthenticationServiceError::FailedToDeleteUser => {
                write!(f, "failed to delete user")
            }
            AuthenticationServiceError::FailedToQueryUsers => {
                write!(f, "failed to query users")
            }
        }
    }
}

struct Token {
    id: i64,
    token: String,
    user_id: i64,
}

impl PersistentAuthenticationService {
    pub async fn new() -> Result<Self> {
        let database_url = match env::var("DATABASE_URL") {
            Ok(url) => url,
            Err(_) => return Err(AuthenticationServiceError::FailedToReadEnvironmentVariables),
        };

        let pg_pool = match PgPool::connect(&*database_url).await {
            Ok(pool) => pool,
            Err(_) => return Err(AuthenticationServiceError::FailedToConnectToDatabase),
        };

        Ok(PersistentAuthenticationService { pg_pool })
    }

    pub async fn register(&self, user_name: &str, password: &str) -> Result<(i64, String)> {
        // TODO check if user name is already present in db
        let query_result = sqlx::query!(
            r#"
    INSERT INTO users ( name, password )
    VALUES ( $1, $2 )
    RETURNING id
            "#,
            user_name,
            password
        )
        .fetch_one(&self.pg_pool)
        .await;

        match query_result {
            Ok(record) => match self.create_token_for_user(record.id).await {
                Ok(token) => Ok((record.id, token)),
                Err(e) => Err(e),
            },
            Err(_) => Err(AuthenticationServiceError::FailedToRegisterUser),
        }
    }

    pub async fn login(&self, user_name: &str, password: &str) -> Result<(i64, String)> {
        let query_result = sqlx::query!(
            r#"
    SELECT id
    FROM users
    WHERE name = $1 AND password = $2
            "#,
            user_name,
            password
        )
        .fetch_one(&self.pg_pool)
        .await;

        match query_result {
            Ok(record) => match self.get_token_for_user(record.id).await {
                Some(token) => Ok((record.id, token.token)),
                None => Err(AuthenticationServiceError::FailedToGetAuthenticationToken),
            },
            Err(_) => Err(AuthenticationServiceError::FailedToLoginUser),
        }
    }

    pub async fn delete_user(&self, id: i64, token: &str) -> Result<()> {
        if !self.is_authenticated(id, token).await {
            return Err(AuthenticationServiceError::FailedToAuthenticateUser);
        }

        let result = sqlx::query!(
            r#"
    DELETE FROM users
    WHERE id = $1
            "#,
            id
        )
        .execute(&self.pg_pool)
        .await;

        match result {
            Ok(_) => Ok(()),
            Err(_) => Err(AuthenticationServiceError::FailedToDeleteUser),
        }
    }

    pub async fn print_user_info(&self) -> Result<()> {
        let query_result = sqlx::query!(
            r#"
    SELECT name
    FROM users
            "#,
        )
        .fetch_all(&self.pg_pool)
        .await;

        match query_result {
            Ok(records) => {
                for record in records {
                    println!("User: {}", record.name);
                }

                Ok(())
            }
            Err(_) => Err(AuthenticationServiceError::FailedToQueryUsers),
        }
    }

    pub async fn is_authenticated(&self, user_id: i64, token: &str) -> bool {
        match self.get_token_for_user(user_id).await {
            Some(t) => t.token == token,
            None => false,
        }
    }

    async fn create_token_for_user(&self, user_id: i64) -> Result<String> {
        let token = Uuid::new_v4().to_string();

        let result = sqlx::query!(
            r#"
    INSERT INTO tokens ( token, user_id )
    VALUES ( $1, $2 )
            "#,
            token,
            user_id
        )
        .execute(&self.pg_pool)
        .await;

        match result {
            Ok(_) => Ok(token),
            Err(_) => Err(AuthenticationServiceError::FailedToCreateAuthenticationToken),
        }
    }

    async fn get_token_for_user(&self, user_id: i64) -> Option<Token> {
        let query_result = sqlx::query_as!(
            Token,
            r#"
    SELECT id, token, user_id
    FROM tokens
    WHERE user_id = $1
            "#,
            user_id
        )
        .fetch_one(&self.pg_pool)
        .await;

        match query_result {
            Ok(token) => Some(token),
            Err(_) => None,
        }
    }
}
