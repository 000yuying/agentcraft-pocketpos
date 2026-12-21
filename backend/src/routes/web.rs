use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{pos_sessions, pos_transactions, welcome};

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

    route.get("/pos-transactions", pos_transactions::index);
    route.post("/pos-transactions", pos_transactions::store);
    route.get("/pos-transactions/{transaction}", pos_transactions::show);
    route
        .post("/pos-transactions/{transaction}/refund", pos_transactions::refund)
        .middleware(Throttle::per_minute(5).bucket("pos-refund"));

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
