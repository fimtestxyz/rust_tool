use anyhow::Result;
use std::any::Any;

/// The core trait that all plugins must implement.
pub trait Plugin: Any + Send + Sync {
    /// The unique name of the plugin.
    fn name(&self) -> &str;

    /// A brief description of what the plugin does.
    fn description(&self) -> &str;

    /// Execute the plugin with the provided arguments.
    fn execute(&self, args: Vec<String>) -> Result<()>;
}

/// A registrar that plugins use to register themselves with the host.
pub trait PluginRegistrar {
    fn register_plugin(&mut self, plugin: Box<dyn Plugin>);
}

/// The declaration that a plugin must export to be discoverable.
pub struct PluginDeclaration {
    pub rustc_version: &'static str,
    pub devkit_version: &'static str,
    pub register: unsafe extern "C" fn(&mut dyn PluginRegistrar),
}

/// Helper macro to export a plugin declaration.
#[macro_export]
macro_rules! export_plugin {
    ($register:expr) => {
        #[doc(hidden)]
        #[unsafe(no_mangle)]
        pub static plugin_declaration: $crate::PluginDeclaration = $crate::PluginDeclaration {
            rustc_version: $crate::RUSTC_VERSION,
            devkit_version: $crate::DEVKIT_VERSION,
            register: $register,
        };
    };
}

/// Current rustc version, used for ABI compatibility checks.
pub const RUSTC_VERSION: &str = env!("RUSTC_VERSION");

/// Current devkit-rs version.
pub const DEVKIT_VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod loader;
pub use loader::PluginManager;
