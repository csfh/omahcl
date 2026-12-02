use laravel::prelude::*;

use crate::http::handlers::pages;

// Only the admin sign-in and admin pages run the `web` group (session and CSRF), so only they
// set cookies. No fallback here: a fallback in `web` would start a session, and set a cookie, on
// every unknown URL.
pub fn routes(route: &mut Router) {
    route.get("/session/new", pages::sign_in);
    route.prefix("/admin").group(|route| {
        route.get("/", pages::admin);
    });
}
