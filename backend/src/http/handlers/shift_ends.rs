use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::{actions::shift_ends, models::User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(shift_ends::store(&user, id).await?))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(shift_ends::show(&user, id).await?))
}
