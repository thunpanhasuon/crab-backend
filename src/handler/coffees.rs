use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use super::schema::coffee::Coffee;

type ApiError = (StatusCode, String);

pub async fn get_coffees(State(pool): State<PgPool>) -> Result<Json<Vec<Coffee>>, ApiError> {
    let coffees = sqlx::query_as::<_, Coffee>("SELECT id, name, price FROM menu ORDER BY id")
        .fetch_all(&pool)
        .await
        .map_err(internal_error)?;

    Ok(Json(coffees))
}

fn internal_error(error: sqlx::Error) -> ApiError {
    (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
}
