use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::{actions::pos_transactions, models::User, pos_sale::SaleLine};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreTransaction {
    #[validate(required, max_length(255))]
    receipt_id: String,
    #[validate(required)]
    payment_method: String,
    #[validate(required, min_value(0))]
    paid: i64,
    #[validate(required)]
    lines: Vec<Line>,
    /// 收銀台結帳時間；斷線補傳時使用，未提供則採收件時間。
    sold_at: Option<Timestamp>,
    /// 結帳當時的班次；未開班則省略，不計入任何日結。
    shift_id: Option<i64>,
}

#[laravel::input]
pub struct Line {
    #[validate(required, max_length(255))]
    id: String,
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, min_value(0))]
    price: i64,
    #[validate(required, min_value(1), max_value(99))]
    quantity: i64,
}

/// 不認得或空白的篩選值一律忽略，回到預設。
#[laravel::query]
pub struct Filters {
    #[default]
    q: String,
    #[default]
    filter: String,
    #[default = 1]
    #[validate(min_value(1))]
    page: i64,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<Filters>,
) -> laravel::Result<Json<serde_json::Value>> {
    let filter = match filters.filter.as_str() {
        value @ ("cash" | "card_or_mobile" | "refunded") => value,
        _ => "all",
    };
    Ok(Json(
        pos_transactions::index(&user, filter, &filters.q, filters.page).await?,
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTransaction>,
) -> laravel::Result<Json<serde_json::Value>> {
    let lines = input
        .lines
        .into_iter()
        .map(|line| SaleLine {
            id: line.id,
            name: line.name,
            price: line.price,
            quantity: line.quantity,
        })
        .collect();
    Ok(Json(
        pos_transactions::store(
            &user,
            &input.receipt_id,
            &input.payment_method,
            input.paid,
            lines,
            input.sold_at,
            input.shift_id,
        )
        .await?,
    ))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(pos_transactions::show(&user, id).await?))
}
