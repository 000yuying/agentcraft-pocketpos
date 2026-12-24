use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{pos_pin_sessions, pos_staff_deactivations, pos_staff_pin_locks, pos_staff_pins};
use crate::http::handlers::{pos_refunds, pos_sessions, pos_transactions, welcome};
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
    route.get("/pos-permissions", crate::http::handlers::pos_permissions::show);

    route
        .post("/pos-pin-session", pos_pin_sessions::store)
        .middleware(Throttle::per_minute(5).bucket("pos-pin-login"));
    route.put("/pos-staff/{user}/pin", pos_staff_pins::update);
    route.delete("/pos-staff/{user}/pin-lock", pos_staff_pin_locks::destroy);
    route.post("/pos-staff/{user}/deactivation", pos_staff_deactivations::store);
    route.delete("/pos-staff/{user}/deactivation", pos_staff_deactivations::destroy);

    route.post("/pos-shifts", shifts::store);
    route.get("/pos-shifts/current", shifts::current);
    route.get("/pos-shifts/{shift}", shifts::show);
    route.post("/pos-shifts/{shift}/transactions", shift_transactions::store);
    route.put(
        "/pos-shifts/{shift}/transactions/{transaction}",
        shift_transactions::update,
    );
    route.post("/pos-shifts/{shift}/close", shift_closes::store);
    route.get("/pos-shifts/{shift}/close", shift_closes::show);
    route.post("/pos-shifts/{shift}/end", crate::http::handlers::shift_ends::store);
    route.get("/pos-shifts/{shift}/end", crate::http::handlers::shift_ends::show);

    crate::routes::invoice_tracks::routes(route);

    route.get("/pos-transactions", pos_transactions::index);
    route.post("/pos-transactions", pos_transactions::store);
    route.get("/pos-transactions/{transaction}", pos_transactions::show);
    route
        .post("/pos-transactions/{transaction}/refund", pos_refunds::store)
        .middleware(Throttle::per_minute(5).bucket("pos-refund"));

    crate::routes::catalog::routes(route);

    route.post("/pos-time-clock", time_clock::store);
    route.get("/pos-time-clock", time_clock::show);
    route.get("/pos-time-clock/users/{user}", time_clock::show_user);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
