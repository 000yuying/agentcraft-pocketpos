use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::{actions::invoice_tracks, models::User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreNumber {
    #[validate(required, max_length(100))]
    request_key: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(track_id): Params<i64>,
    Valid(input): Valid<StoreNumber>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(
        invoice_tracks::assign_number(&user, track_id, input.request_key.trim()).await?,
    ))
}
