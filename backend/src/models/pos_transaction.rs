use laravel::{db, time::Timestamp};

/// 交易與收銀員、退款資料的查詢結果。
#[derive(db::FromRow)]
pub struct PosTransactionRow {
    pub id: i64,
    pub user_id: u64,
    pub shift_id: Option<i64>,
    pub cashier_name: String,
    pub receipt_id: String,
    pub payment_method: String,
    pub total: i64,
    pub paid: i64,
    pub change_amount: i64,
    pub lines: String,
    pub sold_at: Timestamp,
    pub created_at: Timestamp,
    pub refund_amount: Option<i64>,
    pub refund_shift_id: Option<i64>,
    pub refund_request_key: Option<String>,
    pub refunded_at: Option<Timestamp>,
    pub approved_by: Option<u64>,
    pub approver_name: Option<String>,
}
