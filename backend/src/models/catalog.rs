use laravel::{db, time::Timestamp};
use serde::Serialize;

#[derive(db::FromRow, Serialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub position: i64,
    pub product_count: i64,
}

#[derive(db::FromRow)]
pub struct ProductRow {
    pub id: i64,
    pub category_id: i64,
    pub request_key: String,
    pub name: String,
    pub barcode: Option<String>,
    pub on_sale: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, db::FromRow)]
pub struct PriceRow {
    pub id: i64,
    pub product_id: i64,
    pub price: i64,
    pub effective_at: Timestamp,
    pub changed_by: u64,
}

#[derive(Serialize)]
pub struct Product {
    pub id: i64,
    pub category_id: i64,
    pub name: String,
    pub barcode: Option<String>,
    pub on_sale: bool,
    pub price: i64,
    pub scheduled_price: Option<ScheduledPrice>,
    pub last_price_change: Option<PriceChange>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Serialize)]
pub struct ScheduledPrice {
    pub price: i64,
    pub effective_at: Timestamp,
    pub changed_by: u64,
}

#[derive(Serialize)]
pub struct PriceChange {
    pub price: i64,
    pub previous_price: i64,
    pub effective_at: Timestamp,
    pub changed_by: u64,
}
