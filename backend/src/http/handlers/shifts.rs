use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::{
    actions::shifts,
    models::{Shift, User},
};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreShift {
    #[validate(required)]
    request_key: String,
    #[validate(required, min_value(0))]
    opening_cash: i64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreShift>,
) -> laravel::Result<Json<Shift>> {
    Ok(Json(
        shifts::store(&user, &input.request_key, input.opening_cash).await?,
    ))
}

pub async fn current(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({ "shift": shifts::current(&user).await? })))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<Shift>> {
    Ok(Json(shifts::show(&user, id).await?))
}
