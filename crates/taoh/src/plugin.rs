//! First-class plugin architecture for Taoh applications.
//!
//! A [`Plugin`] bundles related routes, middleware, services, config defaults, migrations,
//! console commands, scheduled tasks, events, and views into a self-contained unit that an
//! application installs via [`ApplicationBuilder::with_plugin`](crate::foundation::ApplicationBuilder::with_plugin)
//! or [`ApplicationBuilder::with_plugins`](crate::foundation::ApplicationBuilder::with_plugins).

use std::future::Future;

use serde::Serialize;

use crate::config::{Config, Env};
use crate::console::{Console, clap};
use crate::container::{Container, Registrar};
use crate::error::Result;
use crate::foundation::{Application, Providers, ServiceProvider};

/// Static metadata describing a Taoh plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginMeta {
    /// Stable unique plugin identifier (for example, `"system-info"` or `"acme/audit"`).
    pub id: &'static str,
    /// Human-readable display name.
    pub name: &'static str,
    /// Semantic version string.
    pub version: &'static str,
    /// Short summary of what the plugin provides.
    pub description: &'static str,
}

/// Extension point for modular Taoh plugins.
///
/// Plugins run through three deterministic lifecycle phases:
///
/// 1. [`Plugin::config`] — sets default configuration values from environment variables.
/// 2. [`Plugin::register`] — binds services and registers routes, middleware, commands,
///    migrations, events, views, and custom drivers via [`Registrar`].
/// 3. [`Plugin::boot`] — validates configuration or initializes integrations after all
///    plugins and application callbacks have registered.
pub trait Plugin: Send + Sync + 'static {
    /// Metadata identifying this plugin in [`PluginRegistry`] and `taoh plugins:list`.
    fn meta(&self) -> PluginMeta;

    /// Set default configuration sections for the plugin.
    fn config(&self, config: &mut Config, env: &Env) {
        let _ = (config, env);
    }

    /// Register database migrations bundled with this plugin.
    #[cfg(feature = "database")]
    fn migrations(&self, migrations: &mut crate::db::Migrations) {
        let _ = migrations;
    }

    /// Register scheduled tasks owned by this plugin.
    fn schedule(&self, schedule: &mut crate::schedule::Schedule) {
        let _ = schedule;
    }

    /// Register services, routes, middleware, commands, views, or events.
    fn register(&self, app: &mut Registrar) {
        let _ = app;
    }

    /// Run startup initialization or validation when the application boots.
    fn boot(&self, app: &Container) -> impl Future<Output = Result<()>> + Send {
        let _ = app;
        async { Ok(()) }
    }
}

/// Container singleton holding metadata for every registered plugin.
///
/// Inject it into handlers, commands, or services as `Inject<PluginRegistry>` or resolve it
/// via `taoh::resolve::<PluginRegistry>().await`.
#[derive(Debug, Default, Clone)]
pub struct PluginRegistry {
    plugins: Vec<PluginMeta>,
}

impl PluginRegistry {
    pub(crate) fn push(&mut self, meta: PluginMeta) {
        if !self.plugins.iter().any(|existing| existing.id == meta.id) {
            self.plugins.push(meta);
        }
    }

    /// Returns metadata for all registered plugins in registration order.
    #[must_use]
    pub fn all(&self) -> &[PluginMeta] {
        &self.plugins
    }

    /// Returns the number of registered plugins.
    #[must_use]
    pub fn len(&self) -> usize {
        self.plugins.len()
    }

    /// Returns `true` when no plugins are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
    }

    /// Returns `true` if a plugin with the given `id` is registered.
    #[must_use]
    pub fn has(&self, id: &str) -> bool {
        self.plugins.iter().any(|plugin| plugin.id == id)
    }

    /// Finds a registered plugin by its `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&PluginMeta> {
        self.plugins.iter().find(|plugin| plugin.id == id)
    }
}

/// Collector passed to [`ApplicationBuilder::with_plugins`](crate::foundation::ApplicationBuilder::with_plugins).
#[derive(Debug)]
pub struct Plugins<'a> {
    providers: &'a mut Providers,
}

impl<'a> Plugins<'a> {
    pub(crate) fn new(providers: &'a mut Providers) -> Self {
        Self { providers }
    }

    /// Register a plugin with the application.
    pub fn add<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        self.providers.add(PluginProvider(plugin));
        self
    }
}

/// Adapts any [`Plugin`] into a [`ServiceProvider`].
#[derive(Debug)]
pub struct PluginProvider<P>(pub P);

impl<P: Plugin> ServiceProvider for PluginProvider<P> {
    fn config(&self, config: &mut Config, env: &Env) {
        self.0.config(config, env);
    }

    fn register(&self, app: &mut Registrar) {
        app.builder::<PluginRegistry>().push(self.0.meta());
        #[cfg(feature = "database")]
        self.0.migrations(app.migrations());
        self.0.schedule(app.schedule());
        self.0.register(app);
    }

    async fn boot(&self, app: &Container) -> Result<()> {
        self.0.boot(app).await
    }
}

/// Ensures [`PluginRegistry`] is always available in the container even when no plugins are added.
pub(crate) struct PluginServiceProvider;

impl ServiceProvider for PluginServiceProvider {
    fn register(&self, app: &mut Registrar) {
        let _ = app.builder::<PluginRegistry>();
    }
}

/// List registered Taoh plugins.
#[derive(clap::Parser)]
#[command(name = "plugins:list")]
pub(crate) struct PluginsList {
    /// Print the plugins as JSON.
    #[arg(long)]
    json: bool,
}

#[crate::console::command]
impl PluginsList {
    async fn handle(self, app: &Application, console: &mut Console) -> crate::Result<()> {
        let registry = app.resolve::<PluginRegistry>().await;

        if self.json {
            let output = serde_json::to_string_pretty(registry.all())?;
            console.line(output);
            return Ok(());
        }

        if registry.is_empty() {
            console.info("No plugins are registered.");
            return Ok(());
        }

        let headers = ["ID", "Name", "Version", "Description"];
        let rows: Vec<[&str; 4]> = registry
            .all()
            .iter()
            .map(|plugin| [plugin.id, plugin.name, plugin.version, plugin.description])
            .collect();

        console.table(headers, rows);
        Ok(())
    }
}
