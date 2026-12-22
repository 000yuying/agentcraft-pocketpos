use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;

use crate::actions::pin_login::{self, LOCK_MINUTES, MAX_ATTEMPTS, Outcome};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct PinLogin {
    #[transform(lowercase)]
    #[validate(required, max_length(255))]
    email: String,
    #[validate(
        required.message("請輸入 4 位數 PIN。"),
        regex(r"\A[0-9]{4}\z").message("PIN 必須是 4 位數字。"),
        invalid = "PIN 必須是 4 位數字。",
    )]
    pin: Password,
}

pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<PinLogin>) -> laravel::Result<Response> {
    match pin_login::attempt(&form.email, &form.pin).await? {
        Outcome::LoggedIn(user) => {
            auth.login(&user).await?;
            session.put(pin_login::SESSION_KEY, user.pin_version);
            Ok(Json(serde_json::json!({ "user": user })).into_response())
        }
        Outcome::Rejected { remaining } => {
            let message = format!("PIN 不正確，還可以再試 {remaining} 次。");
            Ok(Json(serde_json::json!({
                "message": message,
                "errors": { "pin": [message] },
                "remaining_attempts": remaining,
            }))
            .with_status(422))
        }
        Outcome::Locked { until } => {
            let seconds = until.duration_since(laravel::now().timestamp()).as_secs().max(0) + 1;
            Ok(Json(serde_json::json!({
                "message": format!("已連續錯 {MAX_ATTEMPTS} 次，PIN 登入暫停 {LOCK_MINUTES} 分鐘，請找店長解鎖。"),
                "locked_until": until,
            }))
            .with_status(423)
            .with_header("retry-after", seconds.to_string()))
        }
    }
}
