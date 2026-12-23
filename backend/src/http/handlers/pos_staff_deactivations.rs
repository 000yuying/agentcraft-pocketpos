use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::{actions::staff, models::User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(staff::deactivate(&user, id).await?))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(staff::reactivate(&user, id).await?))
}
