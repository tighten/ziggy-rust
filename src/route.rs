//! Translating a Laravel Rust route into the route entry `ziggy-js` reads.

use std::fmt;

/// The methods a route registered with `Router::any` answers, in the order PHP Laravel lists them.
const ANY: &[&str] = &["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"];

/// A route as the framework reports it, independent of the framework's own types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawRoute {
    /// The handler path, such as `app::http::handlers::users::show`, or a description such as
    /// `view about` for a route without a handler.
    pub handler: String,
    /// The URI pattern, such as `/users/{user}`.
    pub uri: String,
    /// The HTTP methods, such as `["GET", "HEAD"]`, or `["ANY"]`.
    pub methods: Vec<String>,
    /// The domain pattern, such as `{account}.example.com`.
    pub domain: Option<String>,
}

impl RawRoute {
    /// Create a route on any host.
    pub fn new(handler: impl Into<String>, uri: impl Into<String>, methods: &[&str]) -> Self {
        Self {
            handler: handler.into(),
            uri: uri.into(),
            methods: methods.iter().map(|method| (*method).to_owned()).collect(),
            domain: None,
        }
    }

    /// Restrict the route to a domain pattern.
    #[must_use]
    pub fn domain(mut self, domain: impl Into<String>) -> Self {
        self.domain = Some(domain.into());
        self
    }

    /// Whether this is a fallback route, which `Router::fallback` registers on `{fallback}`.
    ///
    /// The route list reports a fallback's handler by name like any other route, so it's
    /// recognized by its URI and methods instead.
    #[must_use]
    pub fn is_fallback(&self) -> bool {
        self.uri.ends_with("{fallback}") && self.methods == ["ANY"]
    }
}

/// A route entry in Ziggy's config, in the shape PHP Ziggy emits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZiggyRoute {
    /// The URI without its leading slash, or `/` for the root.
    pub uri: String,
    /// The HTTP methods, including `HEAD` for a `GET` route.
    pub methods: Vec<String>,
    /// Regular expressions that parameters must match, in URI order.
    pub wheres: Vec<(String, String)>,
    /// The domain pattern, such as `{account}.example.com`.
    pub domain: Option<String>,
    /// The parameter names: domain parameters first, then path parameters in URI order.
    pub parameters: Vec<String>,
    /// The model fields that bound parameters are found by, in URI order.
    pub bindings: Vec<(String, String)>,
}

/// Why a route can't be expressed in Ziggy's config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranslateError {
    /// The URI has a literal brace, written `{{` or `}}`, which `ziggy-js` would read as a
    /// parameter.
    LiteralBrace { uri: String },
}

impl fmt::Display for TranslateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LiteralBrace { uri } => {
                write!(
                    f,
                    "`{uri}` has a literal brace, which ziggy-js can't express"
                )
            }
        }
    }
}

impl std::error::Error for TranslateError {}

/// Translate a framework route into a Ziggy route entry.
///
/// # Errors
///
/// Fails when the URI can't be expressed in Ziggy's config.
pub fn translate(route: &RawRoute) -> Result<ZiggyRoute, TranslateError> {
    if route.uri.contains("{{") || route.uri.contains("}}") {
        return Err(TranslateError::LiteralBrace {
            uri: route.uri.clone(),
        });
    }

    let mut parameters: Vec<String> = route
        .domain
        .as_deref()
        .map(domain_parameters)
        .unwrap_or_default();
    let mut wheres = Vec::new();
    let mut bindings = Vec::new();
    let mut segments = Vec::new();

    for segment in route.uri.split('/').filter(|segment| !segment.is_empty()) {
        let Some((text, placeholder)) = segment
            .strip_suffix('}')
            .and_then(|rest| rest.split_once('{'))
        else {
            segments.push(segment.to_owned());
            continue;
        };

        let (name, optional) = placeholder
            .strip_suffix('?')
            .map_or((placeholder, false), |name| (name, true));
        let (name, wildcard) = name
            .strip_prefix('*')
            .map_or((name, false), |name| (name, true));
        let (name, field) = name
            .split_once(':')
            .map_or((name, None), |(name, field)| (name, Some(field)));

        if wildcard {
            wheres.push((name.to_owned(), ".*".to_owned()));
        }
        // Only explicit keys are known: the route list doesn't expose handler argument types, so
        // other model parameters are left to `ziggy-js`'s default `id`.
        if let Some(field) = field {
            bindings.push((name.to_owned(), field.to_owned()));
        }
        parameters.push(name.to_owned());
        segments.push(format!(
            "{text}{{{name}{}}}",
            if optional { "?" } else { "" }
        ));
    }

    let uri = if segments.is_empty() {
        "/".to_owned()
    } else {
        segments.join("/")
    };

    Ok(ZiggyRoute {
        uri,
        methods: methods(&route.methods),
        wheres,
        domain: route.domain.clone(),
        parameters,
        bindings,
    })
}

/// The methods as PHP Ziggy lists them: `ANY` expanded, and `HEAD` added to a `GET` route.
fn methods(methods: &[String]) -> Vec<String> {
    if methods.iter().any(|method| method == "ANY") {
        return ANY.iter().map(|method| (*method).to_owned()).collect();
    }

    let mut methods = methods.to_vec();
    if methods.iter().any(|method| method == "GET")
        && !methods.iter().any(|method| method == "HEAD")
    {
        let get = methods
            .iter()
            .position(|method| method == "GET")
            .unwrap_or_default();
        methods.insert(get + 1, "HEAD".to_owned());
    }
    methods
}

/// The parameter names in a domain pattern, such as `account` in `{account}.example.com`.
fn domain_parameters(domain: &str) -> Vec<String> {
    domain
        .split('.')
        .filter_map(|label| label.strip_prefix('{')?.strip_suffix('}'))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(uri: &str) -> ZiggyRoute {
        translate(&RawRoute::new(
            "app::http::handlers::x::show",
            uri,
            &["GET", "HEAD"],
        ))
        .unwrap()
    }

    fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn the_leading_slash_is_stripped() {
        let route = get("/users/{user}");

        assert_eq!(route.uri, "users/{user}");
        assert_eq!(route.parameters, ["user"]);
        assert!(route.wheres.is_empty());
        assert!(route.bindings.is_empty());
        assert_eq!(route.domain, None);
    }

    #[test]
    fn the_root_route_is_a_slash() {
        let route = get("/");

        assert_eq!(route.uri, "/");
        assert!(route.parameters.is_empty());
    }

    #[test]
    fn optional_parameters_pass_through() {
        let route = get("/archive/{year?}/{month?}");

        assert_eq!(route.uri, "archive/{year?}/{month?}");
        assert_eq!(route.parameters, ["year", "month"]);
    }

    #[test]
    fn custom_keys_become_bindings() {
        let route = get("/blog/{post:slug}");

        assert_eq!(route.uri, "blog/{post}");
        assert_eq!(route.parameters, ["post"]);
        assert_eq!(route.bindings, pairs(&[("post", "slug")]));
    }

    #[test]
    fn wildcards_match_anything() {
        let route = get("/files/{*path}");

        assert_eq!(route.uri, "files/{path}");
        assert_eq!(route.parameters, ["path"]);
        assert_eq!(route.wheres, pairs(&[("path", ".*")]));
    }

    #[test]
    fn domain_parameters_come_first() {
        let route = translate(
            &RawRoute::new(
                "app::http::handlers::users::show",
                "/users/{user}",
                &["GET", "HEAD"],
            )
            .domain("{account}.example.com"),
        )
        .unwrap();

        assert_eq!(route.uri, "users/{user}");
        assert_eq!(route.domain.as_deref(), Some("{account}.example.com"));
        assert_eq!(route.parameters, ["account", "user"]);
    }

    #[test]
    fn prefixes_are_part_of_the_uri() {
        assert_eq!(get("/api/users").uri, "api/users");
        assert_eq!(
            get("/admin/users/{user}/posts").uri,
            "admin/users/{user}/posts"
        );
    }

    #[test]
    fn text_before_a_parameter_is_kept() {
        let route = get("/posts/post-{id}");

        assert_eq!(route.uri, "posts/post-{id}");
        assert_eq!(route.parameters, ["id"]);
    }

    #[test]
    fn several_parameters_keep_their_order() {
        let route = get("/posts/{post:slug}/comments/{comment}");

        assert_eq!(route.uri, "posts/{post}/comments/{comment}");
        assert_eq!(route.parameters, ["post", "comment"]);
        assert_eq!(route.bindings, pairs(&[("post", "slug")]));
    }

    #[test]
    fn get_routes_also_answer_head() {
        let route = translate(&RawRoute::new("h", "/search", &["GET", "POST"])).unwrap();

        assert_eq!(route.methods, ["GET", "HEAD", "POST"]);
        assert_eq!(get("/").methods, ["GET", "HEAD"]);
    }

    #[test]
    fn any_routes_list_every_method() {
        let route = translate(&RawRoute::new("h", "/webhooks", &["ANY"])).unwrap();

        assert_eq!(
            route.methods,
            ["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"]
        );
    }

    #[test]
    fn other_methods_pass_through() {
        let route = translate(&RawRoute::new("h", "/photos/{photo}", &["PUT", "PATCH"])).unwrap();

        assert_eq!(route.methods, ["PUT", "PATCH"]);
    }

    #[test]
    fn literal_braces_are_rejected() {
        let error = translate(&RawRoute::new("h", "/{{literal}}", &["GET"])).unwrap_err();

        assert!(error.to_string().contains("literal brace"));
    }

    #[test]
    fn fallbacks_are_recognized() {
        assert!(RawRoute::new("h", "/{fallback}", &["ANY"]).is_fallback());
        assert!(RawRoute::new("h", "/api/{fallback}", &["ANY"]).is_fallback());
        assert!(!RawRoute::new("h", "/{fallback}", &["GET", "HEAD"]).is_fallback());
    }
}
