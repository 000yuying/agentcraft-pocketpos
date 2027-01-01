use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

/// 收銀台送出請求時附上畫面上的使用者編號。
pub const HEADER: &str = "x-pos-user";

/// 同一瀏覽器的分頁共用登入；另一個分頁換人登入後，這個分頁的請求一律當成登入過期，
/// 避免交易、開班或退款記到別人名下。未附標頭的呼叫維持原行為。
#[middleware]
pub async fn check_expected_user(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(expected) = request.header(HEADER) {
        let current = auth.user().await?.map(|user| user.id.to_string());
        if current.as_deref() != Some(expected) {
            return Err(laravel::abort(401));
        }
    }
    Ok(next.run(request).await)
}
