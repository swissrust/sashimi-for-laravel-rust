use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers the `sashimi:list` command, and the tools and the skill for agents. Models work
/// without it: the provider only adds what shows them.
///
/// ```no_run
/// use laravel::Application;
///
/// Application::configure().with_providers(|providers| {
///     providers.add(sashimi::SashimiServiceProvider);
/// });
/// ```
pub struct SashimiServiceProvider;

impl ServiceProvider for SashimiServiceProvider {
    fn config(&self, _config: &mut Config, _env: &Env) {}

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        crate::tools::register();
        mcp::skill("sashimi", include_str!("../skills/sashimi/SKILL.md"));
    }
}
