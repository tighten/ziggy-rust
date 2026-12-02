//! Ziggy's configuration section.

/// The default handler prefix that route names are derived from.
pub const DEFAULT_HANDLER_PREFIX: &str = "app::http::handlers::";

/// The default path `ziggy:generate` writes to, relative to the application's base path.
pub const DEFAULT_OUTPUT_PATH: &str = "resources/js/ziggy.js";

/// Configuration for Ziggy, set with
/// [`with_ziggy_config`](crate::ZiggyExt::with_ziggy_config).
///
/// ```
/// use ziggy::ZiggyConfig;
///
/// let mut config = ZiggyConfig::default();
/// config
///     .except(["admin.*", "debug.*"])
///     .group("public", ["posts.*", "pages.*"])
///     .name("inertia Pricing", "pricing");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZiggyConfig {
    /// The handler path prefix that is stripped to derive route names.
    pub handler_prefix: String,
    /// Name patterns to include, with `*` wildcards and `!` to exclude. Can't be combined with
    /// `except`.
    pub only: Vec<String>,
    /// Name patterns to exclude, with `*` wildcards. Can't be combined with `only`.
    pub except: Vec<String>,
    /// Named lists of patterns that `ziggy:generate --group` emits.
    pub groups: Vec<(String, Vec<String>)>,
    /// Explicit route names that win over derived names.
    pub names: Vec<NameOverride>,
    /// The path `ziggy:generate` writes to, relative to the application's base path.
    pub output_path: String,
    /// Whether `ziggy:generate` also writes TypeScript declarations by default.
    pub types: bool,
}

impl Default for ZiggyConfig {
    fn default() -> Self {
        Self {
            handler_prefix: DEFAULT_HANDLER_PREFIX.to_owned(),
            only: Vec::new(),
            except: Vec::new(),
            groups: Vec::new(),
            names: Vec::new(),
            output_path: DEFAULT_OUTPUT_PATH.to_owned(),
            types: false,
        }
    }
}

/// An explicit name for the routes of a handler, or for one of its URIs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameOverride {
    /// The handler as `route:list` prints it, such as `app::http::handlers::users::show` or
    /// `inertia Pricing`.
    pub handler: String,
    /// The URI as `route:list` prints it, such as `/users/{user}`, to name only that route.
    pub uri: Option<String>,
    /// The route name.
    pub name: String,
}

impl ZiggyConfig {
    /// Set the handler path prefix that is stripped to derive route names.
    pub fn handler_prefix(&mut self, prefix: impl Into<String>) -> &mut Self {
        self.handler_prefix = prefix.into();
        self
    }

    /// Include only routes whose names match these patterns.
    pub fn only<I, S>(&mut self, patterns: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.only = patterns.into_iter().map(Into::into).collect();
        self
    }

    /// Exclude routes whose names match these patterns.
    pub fn except<I, S>(&mut self, patterns: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.except = patterns.into_iter().map(Into::into).collect();
        self
    }

    /// Define a named group of patterns, replacing any group with the same name.
    pub fn group<I, S>(&mut self, name: impl Into<String>, patterns: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let name = name.into();
        let patterns = patterns.into_iter().map(Into::into).collect();
        self.groups.retain(|(existing, _)| *existing != name);
        self.groups.push((name, patterns));
        self
    }

    /// Name the route of a handler, as `route:list` prints the handler.
    pub fn name(&mut self, handler: impl Into<String>, name: impl Into<String>) -> &mut Self {
        self.names.push(NameOverride {
            handler: handler.into(),
            uri: None,
            name: name.into(),
        });
        self
    }

    /// Name one route of a handler that handles several URIs.
    pub fn name_uri(
        &mut self,
        handler: impl Into<String>,
        uri: impl Into<String>,
        name: impl Into<String>,
    ) -> &mut Self {
        self.names.push(NameOverride {
            handler: handler.into(),
            uri: Some(uri.into()),
            name: name.into(),
        });
        self
    }

    /// Set the path `ziggy:generate` writes to.
    pub fn output_path(&mut self, path: impl Into<String>) -> &mut Self {
        self.output_path = path.into();
        self
    }

    /// Whether `ziggy:generate` also writes TypeScript declarations by default.
    pub fn types(&mut self, types: bool) -> &mut Self {
        self.types = types;
        self
    }

    /// The patterns of the group named `name`.
    #[must_use]
    pub fn group_patterns(&self, name: &str) -> Option<&[String]> {
        self.groups
            .iter()
            .find(|(group, _)| group == name)
            .map(|(_, patterns)| patterns.as_slice())
    }
}
