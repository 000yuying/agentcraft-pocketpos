use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{pos_sessions, welcome};
use crate::http::handlers::{shift_closes, shift_transactions, shifts, time_clock};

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

    route.post("/pos-shifts", shifts::store);
    route.get("/pos-shifts/{shift}", shifts::show);
    route.post("/pos-shifts/{shift}/transactions", shift_transactions::store);
    route.put(
        "/pos-shifts/{shift}/transactions/{transaction}",
        shift_transactions::update,
    );
    route.post("/pos-shifts/{shift}/close", shift_closes::store);
    route.get("/pos-shifts/{shift}/close", shift_closes::show);

    route.post("/pos-time-clock", time_clock::store);
    route.get("/pos-time-clock", time_clock::show);
    route.get("/pos-time-clock/users/{user}", time_clock::show_user);
    crate::routes::invoice_tracks::routes(route);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
