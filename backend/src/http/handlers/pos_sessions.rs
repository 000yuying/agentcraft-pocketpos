use crate::actions::pin_login;
use crate::models::User;
use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> Redirect {
    Redirect::to(format!("{}/login", crate::config::local_ports::app_origin()))
}

pub async fn show(auth: Auth<User>) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({ "user": auth.user().await? })))
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<Login>,
) -> laravel::Result<Json<serde_json::Value>> {
    let user = auth.attempt(&form.email, &form.password).await?;
    // 登入會保留既有工作階段資料；改用密碼登入後不再受 PIN 工作階段限制。
    session.forget(pin_login::SESSION_KEY);
    Ok(Json(serde_json::json!({ "user": user })))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Json<serde_json::Value>> {
    auth.logout().await?;
    Ok(Json(serde_json::json!({ "user": null })))
}

pub async fn manager(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    if user.role != "manager" {
        return Err(laravel::abort(403));
    }
    Ok(Json(serde_json::json!({ "allowed": true })))
}

pub async fn protected(_user: Authenticated<User>) -> Redirect {
    Redirect::to(format!("{}/", crate::config::local_ports::app_origin()))
}
