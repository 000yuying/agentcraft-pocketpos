use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::catalog;
use crate::models::{Category, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SaveCategory {
    #[validate(required, max_length(255))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReorderCategories {
    #[validate(required)]
    category_ids: Vec<i64>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Category>>> {
    Ok(Json(catalog::categories(&user).await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SaveCategory>,
) -> laravel::Result<Json<Category>> {
    Ok(Json(catalog::create_category(&user, &input.name).await?))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<SaveCategory>,
) -> laravel::Result<Json<Category>> {
    Ok(Json(catalog::rename_category(&user, id, &input.name).await?))
}

pub async fn reorder(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ReorderCategories>,
) -> laravel::Result<Json<Vec<Category>>> {
    Ok(Json(catalog::reorder_categories(&user, &input.category_ids).await?))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<serde_json::Value>> {
    catalog::delete_category(&user, id).await?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}
