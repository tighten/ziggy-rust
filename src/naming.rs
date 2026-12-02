//! Deriving Ziggy route names from handler paths.

use std::collections::HashSet;
use std::fmt;

use crate::config::NameOverride;
use crate::route::RawRoute;

/// A route and the name it's known by in Ziggy's config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedRoute {
    pub name: String,
    pub route: RawRoute,
}

/// A route that has no name, so it's left out of Ziggy's config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub route: RawRoute,
    pub reason: SkipReason,
}

/// Why a route has no name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkipReason {
    /// The route has no handler function, such as a closure, view, Inertia, or redirect route.
    NoHandler,
    /// The handler's path doesn't start with the handler prefix, such as a package's handler.
    OutsidePrefix,
    /// The route is a fallback.
    Fallback,
    /// The handler already named a route on another URI.
    DuplicateHandler { name: String, uri: String },
    /// The route can't be expressed in Ziggy's config.
    Unsupported(String),
}

impl fmt::Display for Skipped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { route, reason } = self;
        let reason = match reason {
            SkipReason::NoHandler => "it has no handler function".to_owned(),
            SkipReason::OutsidePrefix => "its handler is outside the handler prefix".to_owned(),
            SkipReason::Fallback => "it is a fallback".to_owned(),
            SkipReason::DuplicateHandler { name, uri } => {
                format!("its handler already names `{name}` on {uri}")
            }
            SkipReason::Unsupported(problem) => problem.clone(),
        };
        write!(
            f,
            "{} {} ({}): {reason}",
            route.methods.join("|"),
            route.uri,
            route.handler
        )
    }
}

/// Two routes that resolve to the same name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collision {
    pub name: String,
    pub first: RawRoute,
    pub second: RawRoute,
}

impl fmt::Display for Collision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` names both `{}` ({}) and `{}` ({}): give one of them another name with `names`",
            self.name, self.first.handler, self.first.uri, self.second.handler, self.second.uri,
        )
    }
}

/// The result of naming an application's routes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Naming {
    /// The named routes, in registration order.
    pub routes: Vec<NamedRoute>,
    /// The routes without a name, in registration order.
    pub skipped: Vec<Skipped>,
}

/// Name each route after its handler, as `users.show` for `app::http::handlers::users::show`.
///
/// An override for the handler and URI wins first, then an override for the handler, then the
/// derived name. A handler on several URIs names only its first route; the others are skipped
/// unless an override names them.
///
/// # Errors
///
/// Fails with every pair of routes that resolve to the same name.
pub fn name_routes(
    routes: &[RawRoute],
    handler_prefix: &str,
    overrides: &[NameOverride],
) -> Result<Naming, Vec<Collision>> {
    let mut naming = Naming::default();
    let mut named_handlers: HashSet<&str> = HashSet::new();

    for route in routes {
        let exact = overrides.iter().find(|name| {
            name.handler == route.handler && name.uri.as_deref() == Some(route.uri.as_str())
        });
        let handler_override = overrides
            .iter()
            .find(|name| name.handler == route.handler && name.uri.is_none());

        let name = if let Some(name) = exact {
            Ok(name.name.clone())
        } else if let Some(first) = named_handlers
            .contains(route.handler.as_str())
            .then(|| {
                naming
                    .routes
                    .iter()
                    .find(|named| named.route.handler == route.handler)
            })
            .flatten()
        {
            Err(SkipReason::DuplicateHandler {
                name: first.name.clone(),
                uri: first.route.uri.clone(),
            })
        } else if let Some(name) = handler_override {
            named_handlers.insert(&route.handler);
            Ok(name.name.clone())
        } else if route.is_fallback() {
            Err(SkipReason::Fallback)
        } else if !is_path(&route.handler) {
            Err(SkipReason::NoHandler)
        } else if let Some(name) = derive_name(&route.handler, handler_prefix) {
            named_handlers.insert(&route.handler);
            Ok(name)
        } else {
            Err(SkipReason::OutsidePrefix)
        };

        match name {
            Ok(name) => naming.routes.push(NamedRoute {
                name,
                route: route.clone(),
            }),
            Err(reason) => naming.skipped.push(Skipped {
                route: route.clone(),
                reason,
            }),
        }
    }

    let collisions: Vec<Collision> = naming
        .routes
        .iter()
        .enumerate()
        .filter_map(|(index, second)| {
            let first = naming.routes[..index]
                .iter()
                .find(|first| first.name == second.name)?;
            Some(Collision {
                name: second.name.clone(),
                first: first.route.clone(),
                second: second.route.clone(),
            })
        })
        .collect();

    if collisions.is_empty() {
        Ok(naming)
    } else {
        Err(collisions)
    }
}

/// The name for a handler path under the prefix: `users::show` becomes `users.show`.
#[must_use]
pub fn derive_name(handler: &str, prefix: &str) -> Option<String> {
    let rest = handler.strip_prefix(prefix)?;

    (is_path(rest)).then(|| rest.replace("::", "."))
}

/// Whether the handler is a function path, rather than a closure or a description such as
/// `view about`.
fn is_path(handler: &str) -> bool {
    handler.split("::").all(|segment| {
        !segment.is_empty()
            && segment
                .chars()
                .all(|character| character.is_alphanumeric() || character == '_')
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DEFAULT_HANDLER_PREFIX;

    fn get(handler: &str, uri: &str) -> RawRoute {
        RawRoute::new(handler, uri, &["GET", "HEAD"])
    }

    fn names(naming: &Naming) -> Vec<&str> {
        naming
            .routes
            .iter()
            .map(|route| route.name.as_str())
            .collect()
    }

    fn name(routes: &[RawRoute], overrides: &[NameOverride]) -> Naming {
        name_routes(routes, DEFAULT_HANDLER_PREFIX, overrides).unwrap()
    }

    fn named(handler: &str, uri: Option<&str>, name: &str) -> NameOverride {
        NameOverride {
            handler: handler.to_owned(),
            uri: uri.map(str::to_owned),
            name: name.to_owned(),
        }
    }

    #[test]
    fn the_prefix_is_stripped() {
        let naming = name(
            &[get("app::http::handlers::users::show", "/users/{user}")],
            &[],
        );

        assert_eq!(names(&naming), ["users.show"]);
        assert!(naming.skipped.is_empty());
    }

    #[test]
    fn nested_modules_are_dotted() {
        let naming = name(
            &[get(
                "app::http::handlers::admin::users::show",
                "/admin/users/{user}",
            )],
            &[],
        );

        assert_eq!(names(&naming), ["admin.users.show"]);
    }

    #[test]
    fn the_prefix_can_be_changed() {
        let routes = [get("app::web::users::show", "/users/{user}")];
        let naming = name_routes(&routes, "app::web::", &[]).unwrap();

        assert_eq!(names(&naming), ["users.show"]);
    }

    #[test]
    fn routes_without_handlers_are_skipped() {
        let naming = name(
            &[
                get("app::routes::web::routes::{{closure}}", "/version"),
                get("view about", "/about"),
                get("inertia Pricing", "/pricing"),
                RawRoute::new("redirect 302 Found → /there", "/here", &["ANY"]),
            ],
            &[],
        );

        assert!(naming.routes.is_empty());
        assert!(
            naming
                .skipped
                .iter()
                .all(|skipped| skipped.reason == SkipReason::NoHandler)
        );
    }

    #[test]
    fn handlers_outside_the_prefix_are_skipped() {
        let naming = name(
            &[get("laravel::workflow::url::accept", "/_workflow/resume")],
            &[],
        );

        assert!(naming.routes.is_empty());
        assert_eq!(naming.skipped[0].reason, SkipReason::OutsidePrefix);
    }

    #[test]
    fn fallbacks_are_skipped() {
        let naming = name(
            &[RawRoute::new(
                "app::http::handlers::pages::missing",
                "/{fallback}",
                &["ANY"],
            )],
            &[],
        );

        assert_eq!(naming.skipped[0].reason, SkipReason::Fallback);
    }

    #[test]
    fn overrides_name_routes_without_handlers() {
        let naming = name(
            &[
                get("inertia Pricing", "/pricing"),
                get("laravel::workflow::url::accept", "/_workflow/resume"),
            ],
            &[
                named("inertia Pricing", None, "pricing"),
                named("laravel::workflow::url::accept", None, "workflow.resume"),
            ],
        );

        assert_eq!(names(&naming), ["pricing", "workflow.resume"]);
    }

    #[test]
    fn overrides_win_over_derived_names() {
        let naming = name(
            &[get("app::http::handlers::welcome::show", "/")],
            &[named("app::http::handlers::welcome::show", None, "home")],
        );

        assert_eq!(names(&naming), ["home"]);
    }

    #[test]
    fn a_handler_on_several_uris_names_only_its_first() {
        let naming = name(
            &[
                get("app::http::handlers::posts::index", "/posts"),
                get("app::http::handlers::posts::index", "/articles"),
            ],
            &[],
        );

        assert_eq!(names(&naming), ["posts.index"]);
        assert_eq!(
            naming.skipped[0].reason,
            SkipReason::DuplicateHandler {
                name: "posts.index".to_owned(),
                uri: "/posts".to_owned(),
            }
        );
        assert!(naming.skipped[0].to_string().contains("/articles"));
    }

    #[test]
    fn overrides_can_name_a_handlers_other_uris() {
        let naming = name(
            &[
                get("app::http::handlers::posts::index", "/posts"),
                get("app::http::handlers::posts::index", "/articles"),
            ],
            &[named(
                "app::http::handlers::posts::index",
                Some("/articles"),
                "articles.index",
            )],
        );

        assert_eq!(names(&naming), ["posts.index", "articles.index"]);
        assert!(naming.skipped.is_empty());
    }

    #[test]
    fn collisions_are_errors_naming_both_handlers() {
        let routes = [
            get("app::http::handlers::posts::index", "/posts"),
            get("app::http::handlers::blog::index", "/blog"),
        ];
        let collisions = name_routes(
            &routes,
            DEFAULT_HANDLER_PREFIX,
            &[named(
                "app::http::handlers::blog::index",
                None,
                "posts.index",
            )],
        )
        .unwrap_err();

        assert_eq!(collisions.len(), 1);
        let message = collisions[0].to_string();
        assert!(
            message.contains("app::http::handlers::posts::index"),
            "{message}"
        );
        assert!(
            message.contains("app::http::handlers::blog::index"),
            "{message}"
        );
    }

    #[test]
    fn derived_names_need_a_path_after_the_prefix() {
        assert_eq!(
            derive_name("app::http::handlers::users::show", DEFAULT_HANDLER_PREFIX).as_deref(),
            Some("users.show")
        );
        assert_eq!(
            derive_name("app::http::handlers::", DEFAULT_HANDLER_PREFIX),
            None
        );
        assert_eq!(
            derive_name(
                "app::http::handlers::x::{{closure}}",
                DEFAULT_HANDLER_PREFIX
            ),
            None
        );
    }
}
