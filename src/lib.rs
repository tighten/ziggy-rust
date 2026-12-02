//! Use your Laravel Rust routes in JavaScript with [Ziggy](https://github.com/tighten/ziggy).
//!
//! This crate reads your application's route table and writes the config object that the
//! `ziggy-js` npm package reads, so `route('posts.show', { post: 1 })` works in your frontend.
//!
//! ```no_run
//! use laravel::Application;
//! use ziggy::ZiggyExt;
//!
//! fn main() -> std::process::ExitCode {
//!     Application::configure().with_ziggy().run()
//! }
//! ```
//!
//! Then run `laravel ziggy:generate` to write `resources/js/ziggy.js`.
//!
//! Laravel Rust routes have no names, so each route is named after its handler: the handler
//! prefix (`app::http::handlers::` by default) is stripped and `::` becomes `.`, so
//! `app::http::handlers::users::show` is `users.show`.

mod command;
pub mod config;
pub mod discover;
pub mod filter;
pub mod naming;
pub mod output;
mod provider;
pub mod route;

use std::fmt;

use laravel::foundation::ApplicationBuilder;

pub use command::Generate;
pub use config::{NameOverride, ZiggyConfig};
pub use naming::{Collision, Skipped};
pub use output::Ziggy;
pub use provider::ZiggyServiceProvider;
pub use route::{RawRoute, ZiggyRoute};

use crate::filter::FilterError;
use crate::naming::{NamedRoute, SkipReason};

/// Adds Ziggy to an [`ApplicationBuilder`].
pub trait ZiggyExt {
    /// Register Ziggy's service provider, which adds the `ziggy:generate` command.
    #[must_use]
    fn with_ziggy(self) -> Self;

    /// Adjust Ziggy's configuration.
    ///
    /// ```no_run
    /// use laravel::Application;
    /// use ziggy::ZiggyExt;
    ///
    /// Application::configure()
    ///     .with_ziggy()
    ///     .with_ziggy_config(|ziggy| {
    ///         ziggy.except(["admin.*"]).types(true);
    ///     });
    /// ```
    #[must_use]
    fn with_ziggy_config(self, configure: impl FnOnce(&mut ZiggyConfig) + 'static) -> Self;
}

impl ZiggyExt for ApplicationBuilder {
    fn with_ziggy(self) -> Self {
        self.with_providers(|providers| {
            providers.add(ZiggyServiceProvider);
        })
    }

    fn with_ziggy_config(self, configure: impl FnOnce(&mut ZiggyConfig) + 'static) -> Self {
        self.with_config(move |config, _| {
            if config.get::<ZiggyConfig>().is_none() {
                config.set(ZiggyConfig::default());
            }
            configure(config.section_mut::<ZiggyConfig>());
        })
    }
}

/// Ziggy's config, and the routes left out of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    /// The config object for `ziggy-js`.
    pub ziggy: Ziggy,
    /// The routes without a name, which are left out.
    pub skipped: Vec<Skipped>,
}

/// Why Ziggy's config can't be generated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Several routes resolve to the same name.
    Collisions(Vec<Collision>),
    /// The configured filters are invalid.
    Filter(FilterError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Collisions(collisions) => {
                let messages: Vec<String> = collisions.iter().map(ToString::to_string).collect();
                f.write_str(&messages.join("\n"))
            }
            Self::Filter(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

/// Generate Ziggy's config from routes, without booting an application.
///
/// ```
/// use ziggy::{RawRoute, ZiggyConfig, generate};
///
/// let routes = [RawRoute::new("app::http::handlers::posts::show", "/posts/{post}", &["GET", "HEAD"])];
/// let generated = generate(&routes, &ZiggyConfig::default(), "http://localhost", None).unwrap();
///
/// assert!(generated.ziggy.to_json().contains(r#""posts.show":{"uri":"posts\/{post}""#));
/// ```
///
/// # Errors
///
/// Fails when two routes resolve to the same name, or the filters are invalid.
pub fn generate(
    routes: &[RawRoute],
    config: &ZiggyConfig,
    url: &str,
    group: Option<&str>,
) -> Result<Generated, Error> {
    let naming = naming::name_routes(routes, &config.handler_prefix, &config.names)
        .map_err(Error::Collisions)?;
    let mut skipped = naming.skipped;

    let named = filter::apply(
        naming.routes,
        |route: &NamedRoute| &route.name,
        config,
        group,
    )
    .map_err(Error::Filter)?;

    let mut translated = Vec::with_capacity(named.len());
    for NamedRoute { name, route } in named {
        match route::translate(&route) {
            Ok(ziggy_route) => translated.push((name, ziggy_route)),
            Err(error) => skipped.push(Skipped {
                route,
                reason: SkipReason::Unsupported(error.to_string()),
            }),
        }
    }

    Ok(Generated {
        ziggy: Ziggy::new(url, translated),
        skipped,
    })
}
