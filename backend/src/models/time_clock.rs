use laravel::{db, time::Timestamp};
use serde::Serialize;

#[derive(db::FromRow, Serialize)]
pub struct TimeClockEvent {
    pub id: i64,
    pub user_id: u64,
    pub request_key: String,
    pub kind: String,
    pub device_code: String,
    pub occurred_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
