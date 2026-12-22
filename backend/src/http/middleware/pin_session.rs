use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::pin_login;
use crate::models::User;
use crate::permissions;

/// PIN 登入的工作階段在 PIN 重設、停用或角色不再適用後立即登出；仍有效者只保留收銀機權限。
#[middleware]
pub async fn check_pin_session(
    auth: Auth<User>,
    session: Session,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if session.exists(pin_login::SESSION_KEY)
        && let Some(user) = auth.user().await?
    {
        let version: Option<i64> = session.get(pin_login::SESSION_KEY);
        if user.can_use_pin() && version == Some(user.pin_version) {
            permissions::restrict_to_register();
        } else {
            auth.logout().await?;
        }
    }
    Ok(next.run(request).await)
}
