use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::prelude::*;

use crate::{actions::pos_transactions, models::User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreRefund {
    #[transform(lowercase)]
    #[validate(required, max_length(255))]
    manager_account: String,
    #[validate(required)]
    manager_password: Password,
    /// 每次退款操作的識別；重送時沿用。
    #[validate(max_length(255))]
    request_key: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<StoreRefund>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(
        pos_transactions::refund(
            &user,
            id,
            &input.manager_account,
            &input.manager_password,
            input.request_key.as_deref(),
        )
        .await?,
    ))
}
