use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::{
    actions::invoice_tracks::{self, NewTrack},
    models::User,
};

#[laravel::query]
pub struct ListTracks {
    #[validate(min_value(0))]
    low_threshold: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreTrack {
    #[validate(required, max_length(100))]
    request_key: String,
    #[validate(required, max_length(10))]
    track: String,
    #[validate(max_length(50))]
    period: Option<String>,
    #[validate(required, min_value(0), max_value(99_999_999))]
    start_number: i64,
    #[validate(required, min_value(0), max_value(99_999_999))]
    end_number: i64,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ListTracks>,
) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(invoice_tracks::index(&user, query.low_threshold).await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTrack>,
) -> laravel::Result<Json<serde_json::Value>> {
    let new = NewTrack {
        request_key: input.request_key.trim(),
        track: input.track.trim(),
        period: input
            .period
            .as_deref()
            .map(str::trim)
            .filter(|period| !period.is_empty()),
        start_number: input.start_number,
        end_number: input.end_number,
    };
    Ok(Json(invoice_tracks::store(&user, new).await?))
}
