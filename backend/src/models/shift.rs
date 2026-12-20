use laravel::{db, time::Timestamp};
use serde::Serialize;

#[derive(db::FromRow, Serialize)]
pub struct Shift {
    pub id: i64,
    pub user_id: u64,
    pub request_key: String,
    pub opening_cash: i64,
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(db::FromRow, Serialize)]
pub struct ShiftTransaction {
    pub id: i64,
    pub shift_id: i64,
    pub request_key: String,
    pub cash_amount: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(db::FromRow)]
pub struct ShiftClose {
    pub shift_id: i64,
    pub closed_by: u64,
    pub reconciliation: String,
    pub closed_at: Timestamp,
}
