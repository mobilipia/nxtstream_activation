use actix_web::{
    web::{Data, Json},
    HttpResponse, Result, post, get, put, delete,
};
use argon2::{
    Argon2,
    PasswordHash,
    PasswordVerifier,
    PasswordHasher
};
use jsonwebtoken::{encode, EncodingKey, Header};
use chrono::{Utc, Duration};
use argon2::password_hash::{
    SaltString
};
use tracing::{info, warn};
use crate::AppState;
use crate::app::users::model::{Claims, User, LoginRequest, CreateUserResponse, CreateUserRequest, DeleteUserRequest};
use sqlx::Row;

#[post("/login")]
pub async fn login(
    state: Data<AppState>,
    request: Json<LoginRequest>,
) -> Result<HttpResponse> {
    let username = request.username.clone();
    let password = request.password.clone();

    let row = sqlx::query("SELECT * FROM users WHERE username = $1 OR email=$1")
        .bind(username)
        .fetch_optional(&state.db)
        .await;

    match row {
        Ok(Some(row)) => {
            let user = User {
                id: row.get("id"),
                fullname: row.get("fullname"),
                username: row.get("username"),
                password: row.get("password"),
                secret: row.get("secret"),
                status: row.get("status"),
                isemailverified: row.get("isemailverified"),
                isphoneverified: row.get("isphoneverified"),
                email: row.get("email"),
                phone: row.get("phone"),
                is_active: row.get("is_active"),
                create_date: row.get("create_date"),
            };

            let parsed_hash = PasswordHash::new(&user.password).unwrap();
            let is_valid = Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok();
            if is_valid {
                let exp = (Utc::now() + Duration::days(1)).timestamp() as usize;
                let claims = Claims { sub: user.id.to_string(), exp };
                let token = encode(&Header::default(), &claims, &EncodingKey::from_secret(state.jwt_secret.as_ref())).unwrap();
                Ok(HttpResponse::Ok().json(serde_json::json!({ "token": token, "user": user })))
            } else {
                Ok(HttpResponse::Unauthorized().json("Invalid credentials"))
            }
        }
        Ok(None) => Ok(HttpResponse::Unauthorized().json("Invalid credentials")),
        Err(e) => {
            warn!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[post("/create")]
pub async fn create_user(
    state: Data<AppState>,
    request: Json<CreateUserRequest>,
) -> Result<HttpResponse> {
    info!(
        "User Creation Request for:fullname {:?}, username: {}, email: {}, phone: {:?}",
        request.fullname, request.username, request.email, request.phone
    );

    let salt = SaltString::generate(&mut rand::thread_rng());
    let password_hash = Argon2::default().hash_password(request.password.as_bytes(), &salt).unwrap().to_string();

    let result = sqlx::query("INSERT INTO users ( fullname, username, password, email, phone) VALUES ($1, $2, $3, $4, $5) RETURNING id")
        .bind(request.fullname.clone())
        .bind(request.username.clone())
        .bind(password_hash)
        .bind(request.email.clone())
        .bind(request.phone.clone())
        .fetch_one(&state.db)
        .await;

    match result {
        Ok(_) => {
            let response = CreateUserResponse {
                status: true,
                message: "successfully created user".to_string()
            };
            info!("User result: {}", response.status);
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            warn!("User error: {}", e);
            let response = CreateUserResponse {
                status: false,
                message: e.to_string()
            };
            Ok(HttpResponse::Ok().json(response))
        }
    }
}

#[post("/update")]
pub async fn update_user(state: Data<AppState>, request: Json<User>) -> Result<HttpResponse> {
    let user = sqlx::query!(
        "UPDATE users SET fullname = $1, username = $2, email = $3, phone = $4, is_active = $5 WHERE id = $6",
        request.fullname,
        request.username,
        request.email,
        request.phone,
        request.is_active,
        request.id
    )
    .execute(&state.db)
    .await;

    match user {
        Ok(_) => Ok(HttpResponse::Ok().finish()),
        Err(_) => Ok(HttpResponse::InternalServerError().finish()),
    }
}

#[get("/list")]
pub async fn list_user(state: Data<AppState>) -> Result<HttpResponse> {
    let rows = sqlx::query("SELECT * FROM users")
        .fetch_all(&state.db)
        .await;

    match rows {
        Ok(rows) => {
            let users: Vec<User> = rows
                .iter()
                .map(|row| User {
                    id: row.get("id"),
                    fullname: row.get("fullname"),
                    username: row.get("username"),
                    password: row.get("password"),
                    secret: row.get("secret"),
                    status: row.get("status"),
                    isemailverified: row.get("isemailverified"),
                    isphoneverified: row.get("isphoneverified"),
                    email: row.get("email"),
                    phone: row.get("phone"),
                    is_active: row.get("is_active"),
                    create_date: row.get("create_date"),
                })
                .collect();

            Ok(HttpResponse::Ok().json(serde_json::json!({
                "data": users,
                "success": true
            })))
        }
        Err(e) => {
            warn!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[delete("/delete")]
pub async fn delete_user(state: Data<AppState>, request: Json<DeleteUserRequest>) -> Result<HttpResponse> {
    let result = sqlx::query!("DELETE FROM users WHERE id = $1", request.id)
        .execute(&state.db)
        .await;

    match result {
        Ok(_) => Ok(HttpResponse::Ok().finish()),
        Err(_) => Ok(HttpResponse::InternalServerError().finish()),
    }
}