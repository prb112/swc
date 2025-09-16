//! Stub implementation for wasix_runtime when wasmer_support is not enabled

#![allow(unused)]

use std::path::PathBuf;

/// Stub implementation for build_wasi_runtime
pub fn build_wasi_runtime(_fs_cache_path: Option<PathBuf>) -> Option<()> {
    None
}

/// Stub implementation for new_store
pub(crate) fn new_store() -> () {
    ()
}

// Made with Bob
