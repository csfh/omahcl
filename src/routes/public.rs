use laravel::prelude::*;

use crate::http::handlers::{cards, pages};

pub fn routes(route: &mut Router) {
    route.get("/", pages::home);
    // One route for the card page and its PNG: the router does not allow text after a
    // parameter, so the handler reads the optional `.png` itself.
    route.get("/cards/{key}", cards::show);
    route.get("/_spike/ip", pages::spike_ip);
}
