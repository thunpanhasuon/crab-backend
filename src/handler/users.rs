use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use axum::{
    extract::{Json, State},
    http::StatusCode,
};
use sqlx::PgPool;
use serde::Deserialize;
use serde_json::{Value, json};
use getrandom::getrandom;
use base64::prelude::*;

#[derive(Deserialize)]
pub struct CreateUserRequest {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(sqlx::FromRow)]
struct User {
    id: i32,
    password_hash: String,
}

pub async fn login_users(
    State(pool): State<PgPool>,
    Json(payload): Json<LoginRequest>
) ->  Result<(StatusCode, Json<Value>), StatusCode> {

    /* quary and get registers users users */
    let quary_usr = sqlx::query_as::<_, User>("SELECT id, password_hash FROM users WHERE email = $1")
        .bind(&payload.email)
        .fetch_optional(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    /* turn the String to hash object */
    let parsed_hash = PasswordHash::new(&quary_usr.password_hash)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    /* verify or return an () from verify_password or just Err(...) */
    Argon2::default()
        .verify_password(payload.password.as_bytes(), &parsed_hash)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    /* genearted a random key and convert to base64 */
    let mut key = [0u8; 32];
    getrandom(&mut key)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let session_token: String = BASE64_STANDARD.encode(key);

    /* save user session */
    sqlx::query("INSERT INTO sessions (token_hash, user_id, expires_at)
VALUES ($1, $2, NOW() + INTERVAL '24 hours');")
        .bind(&session_token)
        .bind(quary_usr.id)
        .execute(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let response = json!({
        "message": "Login successful",
        "token": session_token
    });

    /* ether return okay () or just Err(...) */
    Ok((StatusCode::OK, Json(response)))
}
pub async fn create_users(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    /* check for bad registered */

    if payload.email.trim().is_empty() || payload.password.trim().is_empty() {
        return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "status": "error",
                    "message": "missing field",
                    "code": 400
                })),

            ));
    }


    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2
        .hash_password(payload.password.as_bytes(), &salt)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "status": "error",
                    "message": "Failed to hash password",
                    "code": 500
                })),
            )
        })?
        .to_string();
    sqlx::query("INSERT INTO users (email, password_hash) VALUES ($1, $2)")
        .bind(&payload.email)
        .bind(&password_hash)
        .execute(&pool)
        .await
        .map_err(|err| {
            if err
                .as_database_error()
                .is_some_and(|db_err| db_err.is_unique_violation())
            {
                return (
                    StatusCode::CONFLICT,
                    Json(json!({
                        "status": "error",
                        "message": "Email already registered",
                        "code": 409
                    })),
                );
            }

            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "status": "error",
                    "message": "Failed to register user",
                    "code": 500
                })),
            )
        })?;

    let respond = Json(json!({
        "status": "success",
        "message": "User registered",
        "code": 201
    }));

    Ok((StatusCode::CREATED, respond))
}
