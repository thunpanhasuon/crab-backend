use axum::{Json, extract::Path, extract::State, http::StatusCode, http::HeaderMap};
use rust_decimal::Decimal;
use serde::Deserialize;
use sqlx::PgPool;

use super::schema::coffee::Coffee;
use super::schema::order::OrderItem;

#[derive(Deserialize)]
pub struct CreateOrderRequest {
    #[serde(alias = "coffee_id")]
    pub coffees_id: i32,
    pub quantity: i32,
}

#[derive(serde::Serialize, sqlx::FromRow)]
pub struct OrderItemRow {
    pub id: i32,
    pub order_id: i32,
    pub coffee_name: String,
    pub amount: i32,
    pub price: Decimal,
}

pub async fn get_order_by_id(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<Json<OrderItemRow>, StatusCode> {
    let order_item = sqlx::query_as::<_, OrderItemRow>("SELECT * FROM order_items WHERE id = $1")
        .bind(id)
        .fetch_optional(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(order_item))
}

pub async fn create_order(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<Json<OrderItem>, StatusCode> {
    /* etract json data */
    let auth_header = headers
        .get("authorization")
        .ok_or(StatusCode::UNAUTHORIZED)?
        .to_str()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let coffee_id = payload.coffees_id;
    let amount = payload.quantity;
    let token = auth_header.strip_prefix("Bearer ")
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

    /* quary for coffee */
    let coffee: Coffee =
        sqlx::query_as::<_, Coffee>("SELECT id, name, price FROM menu WHERE id = $1")
            .bind(coffee_id)
            .fetch_optional(&pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .ok_or(StatusCode::NOT_FOUND)?;

    /* calucated total price */
    let price_total = coffee.price * Decimal::from(amount);

    /* get user login session */
    let user_id = sqlx::query_scalar::<_, i32>("SELECT user_id FROM sessions WHERE token_hash = $1 AND expires_at > NOW();")
            .bind(token)
            .fetch_optional(&pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .ok_or(StatusCode::NOT_FOUND)?;


    /* generate order_id */
    let order_id: i32 = sqlx::query_scalar("INSERT INTO orders (user_id) VALUES ($1) RETURNING id")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    /* create order */
    let items_id: i32 = sqlx::query_scalar("INSERT INTO order_items (order_id, coffee_name, amount, price) VALUES ($1, $2, $3, $4) RETURNING id")
        .bind(order_id)
        .bind(&coffee.name)
        .bind(amount)
        .bind(price_total)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    /* return user order */
    let order = OrderItem {
        id: items_id,
        order_id,
        coffee,
        quantity: amount,
        unit_price: price_total,
    };
    Ok(Json(order))
}
