use ziggy::{RawRoute, ZiggyConfig};

/// Routes covering every row of the translation table, as `route:list --json` reports them.
pub fn routes() -> Vec<RawRoute> {
    const GET: &[&str] = &["GET", "HEAD"];

    vec![
        RawRoute::new("app::http::handlers::welcome::show", "/", GET),
        RawRoute::new("app::http::handlers::posts::index", "/posts", GET),
        RawRoute::new("app::http::handlers::posts::show", "/blog/{post:slug}", GET),
        RawRoute::new(
            "app::http::handlers::posts::update",
            "/posts/{post}",
            &["PUT", "PATCH"],
        ),
        RawRoute::new(
            "app::http::handlers::posts::comments::show",
            "/posts/{post}/comments/{comment}",
            GET,
        ),
        RawRoute::new("app::http::handlers::users::show", "/users/{user}", GET)
            .domain("{account}.example.com"),
        RawRoute::new("app::http::handlers::files::show", "/files/{*path}", GET),
        RawRoute::new(
            "app::http::handlers::archive::show",
            "/archive/{year?}/{month?}",
            GET,
        ),
        RawRoute::new(
            "app::http::handlers::search::show",
            "/search",
            &["GET", "POST", "HEAD"],
        ),
        RawRoute::new(
            "app::http::handlers::admin::users::index",
            "/admin/users",
            GET,
        ),
        RawRoute::new("app::http::handlers::api::users::index", "/api/users", GET),
        RawRoute::new(
            "app::http::handlers::webhooks::stripe",
            "/webhooks/stripe",
            &["ANY"],
        ),
        RawRoute::new("app::http::handlers::posts::index", "/articles", GET),
        RawRoute::new("inertia Pricing", "/pricing", GET),
        RawRoute::new("view about", "/about", GET),
        RawRoute::new("app::routes::api::routes::{{closure}}", "/api/version", GET),
        RawRoute::new(
            "laravel::workflow::url::accept",
            "/_workflow/resume",
            &["GET", "POST", "HEAD"],
        ),
        RawRoute::new(
            "app::routes::web::routes::{{closure}}",
            "/{fallback}",
            &["ANY"],
        ),
    ]
}

pub fn config() -> ZiggyConfig {
    let mut config = ZiggyConfig::default();
    config.name("inertia Pricing", "pricing");
    config
}
