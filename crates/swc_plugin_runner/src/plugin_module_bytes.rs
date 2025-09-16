use anyhow::Error;
use serde::{Deserialize, Serialize};

#[cfg(feature = "wasmer_support")]
use wasmer::{Module, Store};

#[cfg(feature = "wasmer_support")]
use crate::wasix_runtime::new_store;
#[cfg(not(feature = "wasmer_support"))]
use crate::wasix_runtime_stub::new_store;

// A trait abstracts plugin's wasm compilation and instantiation.
// Depends on the caller, this could be a simple clone from existing module, or
// load from file system cache.
pub trait PluginModuleBytes {
    // Returns a name to the module, typically either path to the plugin or its
    // package name.
    fn get_module_name(&self) -> &str;
    // Returns a compiled wasmer::Module for the plugin module.
    #[cfg(feature = "wasmer_support")]
    fn compile_module(&self) -> Result<(Store, Module), Error>;
    #[cfg(not(feature = "wasmer_support"))]
    fn compile_module(&self) -> Result<((), ()), Error>;
}

/// A struct for the plugin contains raw bytes can be compiled into Wasm Module.
#[derive(Debug, Clone, Eq, Serialize, Deserialize, PartialEq)]
pub struct RawPluginModuleBytes {
    plugin_name: String,
    bytes: Vec<u8>,
}

impl PluginModuleBytes for RawPluginModuleBytes {
    fn get_module_name(&self) -> &str {
        &self.plugin_name
    }

    #[cfg(feature = "wasmer_support")]
    fn compile_module(&self) -> Result<(Store, Module), Error> {
        let store = new_store();
        let module = Module::new(&store, &self.bytes)?;
        Ok((store, module))
    }
    
    #[cfg(not(feature = "wasmer_support"))]
    fn compile_module(&self) -> Result<((), ()), Error> {
        Err(anyhow::anyhow!("Wasmer support is not enabled. Please rebuild with the 'wasmer_support' feature."))
    }
}

impl RawPluginModuleBytes {
    pub fn new(identifier: String, bytes: Vec<u8>) -> Self {
        Self {
            plugin_name: identifier,
            bytes,
        }
    }
}

/// A struct for the plugin contains pre-compiled binary.
/// This is for the cases would like to reuse the compiled module, or either
/// load from FileSystemCache.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct CompiledPluginModuleBytes {
    plugin_name: String,
    #[cfg(feature = "wasmer_support")]
    #[serde(skip)]
    bytes: Option<wasmer::Module>,
    #[cfg(feature = "wasmer_support")]
    #[serde(skip)]
    store: Option<wasmer::Store>,
    #[cfg(not(feature = "wasmer_support"))]
    #[serde(skip)]
    bytes: Option<()>,
    #[cfg(not(feature = "wasmer_support"))]
    #[serde(skip)]
    store: Option<()>,
}

impl Eq for CompiledPluginModuleBytes {}

#[cfg(feature = "wasmer_support")]
impl Clone for CompiledPluginModuleBytes {
    fn clone(&self) -> Self {
        Self {
            plugin_name: self.plugin_name.clone(),
            bytes: self.bytes.clone(),
            store: Some(Store::new(
                self.store
                    .as_ref()
                    .expect("Store should be available")
                    .engine()
                    .clone(),
            )),
        }
    }
}

#[cfg(not(feature = "wasmer_support"))]
impl Clone for CompiledPluginModuleBytes {
    fn clone(&self) -> Self {
        Self {
            plugin_name: self.plugin_name.clone(),
            bytes: None,
            store: None,
        }
    }
}

#[cfg(feature = "wasmer_support")]
impl CompiledPluginModuleBytes {
    pub fn new(identifier: String, bytes: wasmer::Module, store: wasmer::Store) -> Self {
        Self {
            plugin_name: identifier,
            bytes: Some(bytes),
            store: Some(store),
        }
    }
}

#[cfg(not(feature = "wasmer_support"))]
impl CompiledPluginModuleBytes {
    pub fn new(identifier: String, _bytes: (), _store: ()) -> Self {
        Self {
            plugin_name: identifier,
            bytes: None,
            store: None,
        }
    }
}

// Allow to `pre` compile wasm module when there is a raw bytes, want to avoid
// to skip the compilation step per each trasform.
impl From<RawPluginModuleBytes> for CompiledPluginModuleBytes {
    fn from(raw: RawPluginModuleBytes) -> Self {
        let (store, module) = raw.compile_module().unwrap();
        Self::new(raw.plugin_name, module, store)
    }
}

impl PluginModuleBytes for CompiledPluginModuleBytes {
    fn get_module_name(&self) -> &str {
        &self.plugin_name
    }

    #[cfg(feature = "wasmer_support")]
    fn compile_module(&self) -> Result<(Store, Module), Error> {
        Ok((
            Store::new(
                self.store
                    .as_ref()
                    .expect("Store should be available")
                    .engine()
                    .clone(),
            ),
            self.bytes
                .as_ref()
                .expect("Module should be available")
                .clone(),
        ))
    }
    
    #[cfg(not(feature = "wasmer_support"))]
    fn compile_module(&self) -> Result<((), ()), Error> {
        Err(anyhow::anyhow!("Wasmer support is not enabled. Please rebuild with the 'wasmer_support' feature."))
    }
}
