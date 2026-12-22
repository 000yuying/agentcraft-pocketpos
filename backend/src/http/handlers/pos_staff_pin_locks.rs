use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::{actions::staff, models::User};

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(staff::unlock_pin(&user, id).await?))
}
