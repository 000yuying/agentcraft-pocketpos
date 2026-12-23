use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::catalog;
use crate::models::{Category, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ReorderCategories {
    #[validate(required)]
    category_ids: Vec<i64>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ReorderCategories>,
) -> laravel::Result<Json<Vec<Category>>> {
    Ok(Json(catalog::reorder_categories(&user, &input.category_ids).await?))
}
