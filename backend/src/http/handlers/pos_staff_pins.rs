use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::{actions::staff, models::User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePin {
    #[validate(
        required.message("請輸入 4 位數 PIN。"),
        regex(r"\A[0-9]{4}\z").message("PIN 必須是 4 位數字。"),
        invalid = "PIN 必須是 4 位數字。",
    )]
    pin: Password,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<UpdatePin>,
) -> laravel::Result<Json<serde_json::Value>> {
    if is_guessable(input.pin.as_str()) {
        invalid!(pin => "這組 PIN 太容易猜到，請避免四碼相同或連續數字。");
    }
    Ok(Json(staff::reset_pin(&user, id, &input.pin).await?))
}

/// 四碼相同（0000）或連續遞增、遞減（1234、4321）；鎖定前可試 5 次，這類 PIN 最容易被猜中。
fn is_guessable(pin: &str) -> bool {
    [0, 1, -1].into_iter().any(|step| {
        pin.as_bytes()
            .windows(2)
            .all(|pair| i16::from(pair[1]) - i16::from(pair[0]) == step)
    })
}
