use laravel::prelude::*;

use crate::http::handlers::{invoice_numbers, invoice_tracks};

pub fn routes(route: &mut Router) {
    route.get("/pos-invoice-tracks", invoice_tracks::index);
    route.post("/pos-invoice-tracks", invoice_tracks::store);
    route.post("/pos-invoice-tracks/{track}/numbers", invoice_numbers::store);
}
