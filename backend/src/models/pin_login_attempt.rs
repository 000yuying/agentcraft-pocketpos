use laravel::{db, time::Timestamp};

#[derive(db::FromRow)]
pub struct PinLoginAttempt {
    pub failed_count: i64,
    pub locked_until: Option<Timestamp>,
}
