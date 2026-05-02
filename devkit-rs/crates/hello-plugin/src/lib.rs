use anyhow::Result;
use devkit_plugin::{Plugin, PluginRegistrar, export_plugin};

struct HelloPlugin;

impl Plugin for HelloPlugin {
    fn name(&self) -> &str {
        "hello"
    }

    fn description(&self) -> &str {
        "A simple hello world plugin"
    }

    fn execute(&self, args: Vec<String>) -> Result<()> {
        println!("Hello from the plugin! Args: {:?}", args);
        Ok(())
    }
}

pub unsafe extern "C" fn register_plugin(registrar: &mut dyn PluginRegistrar) {
    registrar.register_plugin(Box::new(HelloPlugin));
}

export_plugin!(register_plugin);
