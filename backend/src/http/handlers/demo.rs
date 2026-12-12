use laravel::config::Section;
use laravel::prelude::*;

use crate::config::demo::{ACCOUNTS, Demo};

/// 公開示範資訊；非示範模式一律 404，前端依此回到一般登入畫面。
pub async fn show(demo: Section<Demo>) -> laravel::Result<Response> {
    let Some(password) = demo.active_password() else {
        return Err(laravel::abort(404));
    };
    let accounts: Vec<_> = ACCOUNTS
        .iter()
        .map(|(email, role, label)| serde_json::json!({ "email": email, "role": role, "label": label }))
        .collect();
    Ok(Json(serde_json::json!({
        "reset_minutes": demo.minutes(),
        "accounts": accounts,
        "password": password,
    }))
    .with_header("cache-control", "no-store"))
}
