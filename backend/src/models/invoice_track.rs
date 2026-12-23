use laravel::{db, time::Timestamp};
use serde::Serialize;

#[derive(db::FromRow)]
pub struct InvoiceTrack {
    pub id: i64,
    pub created_by: u64,
    pub request_key: String,
    pub track: String,
    pub period: Option<String>,
    pub start_number: i64,
    pub end_number: i64,
    pub next_number: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(db::FromRow, Serialize)]
pub struct InvoiceNumber {
    pub id: i64,
    pub track_id: i64,
    pub user_id: u64,
    pub request_key: String,
    pub number: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
