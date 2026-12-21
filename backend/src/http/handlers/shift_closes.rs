use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::{actions::shifts, models::User, shift_close::DenominationCount};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreClose {
    #[validate(present)]
    counts: Vec<Count>,
    difference_reason: Option<String>,
}

#[laravel::input]
pub struct Count {
    #[validate(required, min_value(1))]
    denomination: i64,
    #[validate(required, min_value(0))]
    quantity: i64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<StoreClose>,
) -> laravel::Result<Json<serde_json::Value>> {
    let counts = input
        .counts
        .into_iter()
        .map(|count| DenominationCount {
            denomination: count.denomination,
            quantity: count.quantity,
        })
        .collect();
    Ok(Json(shifts::close(&user, id, counts, input.difference_reason).await?))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(shifts::show_close(&user, id).await?))
}
