use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::{
    actions::time_clock,
    models::{TimeClockEvent, User},
};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreTimeClockEvent {
    #[validate(required, max_length(100))]
    request_key: String,
    #[validate(required)]
    kind: String,
    #[validate(required, max_length(64))]
    device_code: String,
    occurred_at: Timestamp,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTimeClockEvent>,
) -> laravel::Result<Json<TimeClockEvent>> {
    Ok(Json(
        time_clock::store(
            &user,
            &input.request_key,
            &input.kind,
            &input.device_code,
            input.occurred_at,
        )
        .await?,
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(time_clock::show(&user, user.id).await?))
}

pub async fn show_user(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(time_clock::show(&user, id).await?))
}
