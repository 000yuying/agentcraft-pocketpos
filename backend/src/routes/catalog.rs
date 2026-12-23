use laravel::prelude::*;

use crate::http::handlers::{pos_categories, pos_category_orders, pos_product_prices, pos_products};

pub fn routes(route: &mut Router) {
    route.get("/pos-categories", pos_categories::index);
    route.post("/pos-categories", pos_categories::store);
    route.put("/pos-categories/{category}", pos_categories::update);
    route.delete("/pos-categories/{category}", pos_categories::destroy);
    route.put("/pos-category-order", pos_category_orders::update);

    route.get("/pos-products", pos_products::index);
    route.post("/pos-products", pos_products::store);
    route.get("/pos-products/{product}", pos_products::show);
    route.put("/pos-products/{product}", pos_products::update);
    route.delete("/pos-products/{product}", pos_products::destroy);
    route.post("/pos-products/{product}/prices", pos_product_prices::store);
}
