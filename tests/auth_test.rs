use axum::{extract::State, Json, http::StatusCode};
use sqlx::postgres::PgPoolOptions;
use serde_json::json;

use crab_cafe::handler::users::{CreateUserRequest, LoginRequest, create_users, login_users};

#[tokio::test]
async fn create_users_conflict_test() {
    let pool = PgPoolOptions::new()
        .connect("postgresql://crab:change_me@127.0.0.1:5432/crab_cafe")
        .await
        .unwrap();

    // Give this run its own email so it cannot conflict with other tests.
    let mut random_bytes = [0u8; 16];
    getrandom::getrandom(&mut random_bytes).unwrap();
    let payload = CreateUserRequest {
        email: format!("conflict-{:032x}@example.com", u128::from_be_bytes(random_bytes)),
        password: "testpassword".to_string(),
    };
    let email = payload.email.clone();

    let (created_status, _) = create_users(State(pool.clone()), Json(payload))
        .await
        .expect("Test user should be created successfully");

    let duplicate_payload = CreateUserRequest {
        email: email.clone(),
        password: "testpassword".to_string(),
    };
    let result = create_users(State(pool.clone()), Json(duplicate_payload)).await;

    // Remove only the user created by this test, before checking assertions.
    sqlx::query("DELETE FROM users WHERE email = $1")
        .bind(&email)
        .execute(&pool)
        .await
        .unwrap();

    assert_eq!(created_status, StatusCode::CREATED);
    let (status, Json(body)) = result.unwrap_err();
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, json!({
        "status": "error",
        "message": "Email already registered",
        "code": 409
    }));
}

#[tokio::test]
async fn create_users_database_error_test() {
    // Port 0 is invalid for a database server, so the INSERT will fail to connect.
    let pool = PgPoolOptions::new()
        .acquire_timeout(std::time::Duration::from_secs(1))
        .connect_lazy("postgresql://crab:change_me@127.0.0.1:0/crab_cafe")
        .unwrap();

    let payload = CreateUserRequest {
        email: "database-error@example.com".to_string(),
        password: "testpassword".to_string(),
    };

    let (status, Json(body)) = create_users(State(pool), Json(payload))
        .await
        .unwrap_err();

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, json!({
        "status": "error",
        "message": "Failed to register user",
        "code": 500
    }));
}

#[tokio::test]
async fn create_users_test() {

    let pool = PgPoolOptions::new()
        .connect("postgresql://crab:change_me@127.0.0.1:5432/crab_cafe")
        .await
        .unwrap();

    let payload = CreateUserRequest {
        email: "minecraft-steav@gmail".to_string(),
        password: "testpassword".to_string()
    };
    /* bitach ass code bruh this mf suck */
    let mail = payload.email.clone();

    let result = create_users(
        State(pool.clone()),
        Json(payload)
    ).await;

    /* delete after assert well we already clone it so what ? */
    sqlx::query("DELETE FROM users WHERE email = $1")
    .bind(&mail)
    .execute(&pool)
    .await
    .unwrap();


    let (status, Json(body)) = result.unwrap();

    let expected = Json(json!({
        "status": "success",
        "message": "User registered",
        "code": 201
    }));

    assert_eq!(body, expected.0);
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn create_users_fail_password_test() {

    let pool = PgPoolOptions::new()
        .connect("postgresql://crab:change_me@127.0.0.1:5432/crab_cafe")
        .await
        .unwrap();

    let payload = CreateUserRequest {
        email: "hongmeiling@gmail.com".to_string(),
        password: "".to_string()
    };

    let result = create_users(
        State(pool),
        Json(payload)
    ).await;

    let (status, Json(body)) = result.unwrap_err();

    let expected = Json(json!({
        "status": "error",
        "message": "missing field",
        "code": 400
    }));

    assert_eq!(body, expected.0);
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn create_users_fail_email_test() {

    let pool = PgPoolOptions::new()
        .connect("postgresql://crab:change_me@127.0.0.1:5432/crab_cafe")
        .await
        .unwrap();

    let payload = CreateUserRequest {
        email: "".to_string(),
        password: "testpassword".to_string()
    };

    let result = create_users(
        State(pool),
        Json(payload)
    ).await;

    let (status, Json(body)) = result.unwrap_err();

    let expected = Json(json!({
        "status": "error",
        "message": "missing field",
        "code": 400
    }));

    assert_eq!(body, expected.0);
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]

async fn login_users_test() {

    let pool = PgPoolOptions::new()
        .connect("postgresql://crab:change_me@127.0.0.1:5432/crab_cafe")
        .await
        .unwrap();

    let user_signin = CreateUserRequest {
        email: "test_users@gmail.com".to_string(),
        password: "testpassword".to_string()
    };
    let email = user_signin.email.clone();

    let sigined = create_users(
            State(pool.clone()),
            Json(user_signin)
        ).await;

    let (status, Json(body)) = sigined.unwrap();

    let expected_creation = Json(json!({
        "status": "success",
        "message": "User registered",
        "code": 201
    }));

    assert_eq!(body, expected_creation.0);
    assert_eq!(status, StatusCode::CREATED);

    let user_login = LoginRequest {
        email: email.clone(),
        password: "testpassword".to_string()
    };

    let login = login_users(
        State(pool.clone()),
        Json(user_login)
    ).await;

    // Sessions reference users, so remove them before deleting the test user.
    let mut cleanup = pool.begin().await.unwrap();
    sqlx::query("DELETE FROM sessions WHERE user_id IN (SELECT id FROM users WHERE email = $1)")
        .bind(&email)
        .execute(&mut *cleanup)
        .await
        .unwrap();
    sqlx::query("DELETE FROM users WHERE email = $1")
        .bind(&email)
        .execute(&mut *cleanup)
        .await
        .unwrap();
    cleanup.commit().await.unwrap();

    let (status, Json(body)) = login.unwrap();

    assert_eq!(body["message"], "Login successful");
    assert_eq!(status, StatusCode::OK);


}
