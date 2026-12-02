use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_routing(|routing, _| {
            // Public pages and the collector's endpoints run no session and no CSRF check, so a
            // visitor never gets a cookie. Only the admin sign-in and admin pages use `web`.
            routing
                .routes(routes::public::routes)
                .web(routes::web::routes)
                .health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
