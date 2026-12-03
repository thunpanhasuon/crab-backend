use rust_decimal::Decimal;
use serde::Serialize;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Coffee {
    pub id: i32,
    pub name: String,
    pub price: Decimal,
}
