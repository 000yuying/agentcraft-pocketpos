use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::{
    actions::shifts,
    models::{ShiftTransaction, User},
};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreTransaction {
    #[validate(required)]
    request_key: String,
    #[validate(required)]
    cash_amount: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTransaction {
    #[validate(required)]
    cash_amount: i64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<StoreTransaction>,
) -> laravel::Result<Json<ShiftTransaction>> {
    Ok(Json(
        shifts::store_transaction(&user, id, &input.request_key, input.cash_amount).await?,
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((id, transaction_id)): Params<(i64, i64)>,
    Valid(input): Valid<UpdateTransaction>,
) -> laravel::Result<Json<ShiftTransaction>> {
    Ok(Json(
        shifts::update_transaction(&user, id, transaction_id, input.cash_amount).await?,
    ))
}
