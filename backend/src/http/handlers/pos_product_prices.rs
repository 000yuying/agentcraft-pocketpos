use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::catalog::{self, PriceTiming};
use crate::models::{Product, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ChangePrice {
    #[validate(required, min_value(0))]
    price: i64,
    #[validate(required, one_of("now", "tomorrow"))]
    effective: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<ChangePrice>,
) -> laravel::Result<Json<Product>> {
    let timing = if input.effective == "tomorrow" {
        PriceTiming::Tomorrow
    } else {
        PriceTiming::Now
    };
    Ok(Json(catalog::change_price(&user, id, input.price, timing).await?))
}
