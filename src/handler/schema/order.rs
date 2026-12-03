use rust_decimal::Decimal;
use serde::Serialize;

use super::coffee::Coffee;

#[derive(Debug, Serialize)]
pub struct OrderItem {
    pub id: i32,
    pub order_id: i32,
    pub coffee: Coffee,
    pub quantity: i32,
    pub unit_price: Decimal,
}
