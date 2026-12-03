use axum::{
    Router,
    routing::{get, post},
};
use sqlx::postgres::PgPoolOptions;

use crab_cafe::handler::coffees::get_coffees;
use crab_cafe::handler::orders::{create_order, get_order_by_id};
use crab_cafe::handler::users::{create_users, login_users};


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = "postgresql://crab:change_me@127.0.0.1:5432/crab_cafe";

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    println!("db is connected");
    let protected_routes = Router::new()
        .route("/coffees", get(get_coffees))
        .route("/orders", post(create_order))
        .route("/orders/{id}", get(get_order_by_id));

    let public_routes = Router::new()
        .route("/users", post(create_users))
        .route("/login", post(login_users));

    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .nest("/api/v1", protected_routes)
        .nest("/api/v1", public_routes)
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Listening on http://localhost:3000/api/v1/coffees");
    axum::serve(listener, app).await?;

    Ok(())
}
