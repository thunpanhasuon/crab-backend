use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header::AUTHORIZATION},
};
use rust_decimal::Decimal;
use sqlx::postgres::PgPoolOptions;

use crab_cafe::handler::{
    orders::{CreateOrderRequest, create_order},
    users::{CreateUserRequest, LoginRequest, create_users, login_users},
};

#[tokio::test]
async fn create_order_test() {

    let pool = PgPoolOptions::new()
        .connect("postgresql://crab:change_me@127.0.0.1:5432/crab_cafe")
        .await
        .unwrap();

    let email = "kevin@gmail.com".to_string();

    let (created_status, _) = create_users(
        State(pool.clone()), Json(
            CreateUserRequest {
                email: email.clone(),
                password: "testpassword".to_string()
            }
    )).await.unwrap();
    assert_eq!(created_status, StatusCode::CREATED);

    let (_, Json(body)) = login_users(
        State(pool.clone()),
        Json(
            LoginRequest {
                email: email.clone(),
                password: "testpassword".to_string()
            }
        )

    ).await.unwrap();


    let order = CreateOrderRequest {
        coffees_id: 1,
        quantity: 100
    };

    let token = body["token"].as_str().unwrap();

    let mut headers = HeaderMap::new();
    headers.insert(
        AUTHORIZATION,
        HeaderValue::from_str(&format!("Bearer {token}")).unwrap(),
    );

    let result = create_order(
        State(pool.clone()),
        headers,
        Json(order)
    )
    .await;

    let Json(order_item) = result.expect("Order creation should succeed");
    assert!(order_item.id > 0, "Order item should have a generated ID");
    assert!(order_item.order_id > 0, "Order should have a generated ID");
    assert_eq!(order_item.coffee.id, 1);
    assert_eq!(order_item.quantity, 100);
    assert_eq!(order_item.unit_price, order_item.coffee.price * Decimal::from(100));
}
