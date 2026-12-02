//! Registering Ziggy with the application.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::command::Generate;
use crate::config::ZiggyConfig;

/// Registers Ziggy's configuration and the `ziggy:generate` command.
///
/// [`with_ziggy`](crate::ZiggyExt::with_ziggy) adds it for you.
pub struct ZiggyServiceProvider;

impl ServiceProvider for ZiggyServiceProvider {
    fn config(&self, config: &mut Config, _env: &Env) {
        if config.get::<ZiggyConfig>().is_none() {
            config.set(ZiggyConfig::default());
        }
    }

    fn register(&self, app: &mut Registrar) {
        app.commands().add::<Generate>();
    }
}
