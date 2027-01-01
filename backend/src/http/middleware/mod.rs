mod expected_user;
mod handle_inertia_requests;
mod pin_session;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use expected_user::check_expected_user;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use pin_session::check_pin_session;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
