use crate::{DEVKIT_VERSION, Plugin, PluginDeclaration, PluginRegistrar, RUSTC_VERSION};
use anyhow::{Context, Result, anyhow};
use libloading::{Library, Symbol};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

pub struct PluginManager {
    pub plugins: HashMap<String, Arc<dyn Plugin>>,
    libraries: Vec<Library>,
}

impl PluginManager {
    pub fn new() -> Self {
        Self {
            plugins: HashMap::new(),
            libraries: Vec::new(),
        }
    }

    /// Load a plugin from a shared library file.
    pub unsafe fn load<P: AsRef<OsStr>>(&mut self, library_path: P) -> Result<()> {
        let library = unsafe {
            Library::new(library_path.as_ref())
                .with_context(|| format!("Failed to load library {:?}", library_path.as_ref()))?
        };

        // Find the plugin declaration
        let decl: Symbol<*mut PluginDeclaration> = unsafe {
            library
                .get(b"plugin_declaration\0")
                .with_context(|| "Failed to find plugin_declaration symbol")?
        };
        let decl = unsafe { &**decl };

        // Check compatibility
        if decl.rustc_version != RUSTC_VERSION {
            return Err(anyhow!(
                "Plugin rustc version mismatch: expected {}, got {}",
                RUSTC_VERSION,
                decl.rustc_version
            ));
        }

        if decl.devkit_version != DEVKIT_VERSION {
            // We might allow minor version differences, but for now be strict
            log::warn!(
                "Plugin devkit version mismatch: host={}, plugin={}",
                DEVKIT_VERSION,
                decl.devkit_version
            );
        }

        let mut registrar = PluginProxy {
            plugins: Vec::new(),
        };

        unsafe {
            (decl.register)(&mut registrar);
        }

        for plugin in registrar.plugins {
            log::info!("Registered plugin: {}", plugin.name());
            self.plugins
                .insert(plugin.name().to_string(), Arc::from(plugin));
        }

        self.libraries.push(library);

        Ok(())
    }

    /// Discover and load all plugins in a directory.
    pub unsafe fn load_all<P: AsRef<Path>>(&mut self, directory: P) -> Result<()> {
        let directory = directory.as_ref();
        if !directory.exists() {
            return Ok(());
        }

        for entry in std::fs::read_dir(directory)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension() {
                    if ext == "so" || ext == "dylib" || ext == "dll" {
                        unsafe {
                            if let Err(e) = self.load(&path) {
                                log::error!("Failed to load plugin {:?}: {}", path, e);
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

struct PluginProxy {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginRegistrar for PluginProxy {
    fn register_plugin(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }
}
