use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::demo;

pub fn routes(route: &mut Router) {
    route.get("/demo", demo::show);
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.fallback(async || laravel::abort(404));
}
