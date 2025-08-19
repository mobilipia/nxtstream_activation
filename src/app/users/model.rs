use serde::{Deserialize, Serialize};
use chrono::{NaiveDateTime,DateTime,Utc};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i32,
    pub fullname: Option<String>,
    pub username: String,
    pub password: String,
    pub secret: Option<String>,
    pub status: Option<i32>,
    pub isemailverified: Option<i32>,
    pub isphoneverified: Option<i32>,
    pub email: String,
    pub phone: Option<String>,
    pub is_active: Option<bool>,
    pub create_date: DateTime<Utc>
}


/// CreateUser request
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub fullname: Option<String>,
    pub username: String,
    pub password: String,
    pub email: String,
    pub phone: Option<String>,
}

/// CreateUser response
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateUserResponse {
    pub status: bool,
    pub message: String
}


#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct DeleteUserRequest {
    pub id: i32,
}
