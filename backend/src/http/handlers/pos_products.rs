use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::catalog::{self, PriceTiming, ProductDetails};
use crate::models::{Product, User};

#[laravel::query]
pub struct ProductFilters {
    category_id: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreProduct {
    #[validate(required, max_length(255))]
    request_key: String,
    #[validate(required)]
    category_id: i64,
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(255))]
    barcode: Option<String>,
    #[validate(required, min_value(0))]
    price: i64,
    on_sale: Option<bool>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProduct {
    #[validate(required)]
    category_id: i64,
    #[validate(required, max_length(255))]
    name: String,
    #[validate(present, max_length(255))]
    barcode: Option<String>,
    #[validate(required)]
    on_sale: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangePrice {
    #[validate(required, min_value(0))]
    price: i64,
    #[validate(required, one_of("now", "tomorrow"))]
    effective: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ProductFilters>,
) -> laravel::Result<Json<Vec<Product>>> {
    Ok(Json(catalog::products(&user, filters.category_id).await?))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<Product>> {
    Ok(Json(catalog::product(&user, id).await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreProduct>,
) -> laravel::Result<Json<Product>> {
    let details = ProductDetails {
        category_id: input.category_id,
        name: input.name,
        barcode: input.barcode,
        on_sale: input.on_sale.unwrap_or(true),
    };
    Ok(Json(
        catalog::create_product(&user, &input.request_key, details, input.price).await?,
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<UpdateProduct>,
) -> laravel::Result<Json<Product>> {
    let details = ProductDetails {
        category_id: input.category_id,
        name: input.name,
        barcode: input.barcode,
        on_sale: input.on_sale,
    };
    Ok(Json(catalog::update_product(&user, id, details).await?))
}

pub async fn change_price(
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

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<serde_json::Value>> {
    catalog::delete_product(&user, id).await?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}
