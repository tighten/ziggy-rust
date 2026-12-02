use laravel::http::Method;
use laravel::prelude::*;

use crate::http::handlers::{welcome, ziggy_cases as cases};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/posts", cases::index);
    route.get("/articles", cases::index);
    route.get("/blog/{post:slug}", cases::show);
    route.put("/posts/{post}", cases::update);
    route.get("/files/{*path}", cases::files);
    route.get("/archive/{year?}/{month?}", cases::archive);
    route.on(&[Method::GET, Method::POST], "/search", cases::search);
    route.any("/webhooks/stripe", cases::webhook);
    route.prefix("/admin").group(|route| {
        route.get("/users", cases::admin::users);
    });
    route.domain("{account}.example.com").group(|route| {
        route.get("/users/{user}", cases::tenant);
    });
    route.inertia("/pricing", "Pricing");
    route.view("/about", "about");

    route.fallback(async || laravel::abort(404));
}
