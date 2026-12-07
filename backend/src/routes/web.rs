use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{pos_sessions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/login", pos_sessions::create);
    route.get("/pos-session", pos_sessions::show);
    route
        .post("/pos-session", pos_sessions::store)
        .middleware(Throttle::per_minute(5).bucket("pos-login"));
    route.delete("/pos-session", pos_sessions::destroy);
    route.get("/pos-manager", pos_sessions::manager);
    route.get("/pos-protected", pos_sessions::protected);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
