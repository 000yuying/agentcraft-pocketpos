use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::models::User;
use crate::permissions::{self, Role};

/// 目前登入者的角色與權限清單；資料庫角色不是三種之一時回 403。
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let role = Role::parse(&user.role).ok_or_else(|| laravel::abort(403))?;
    Ok(Json(permissions::summary(role)))
}
