pub mod core;
pub mod drivers;
pub mod hmi;
pub mod project;
pub mod security;
pub mod db;

pub use core::*;
pub use drivers::*;
pub use hmi::*;

use std::sync::Arc;
use parking_lot::RwLock;
use once_cell::sync::Lazy;

pub static ENGINE: Lazy<Arc<RwLock<core::engine::ScadaEngine>>> = Lazy::new(|| {
    Arc::new(RwLock::new(core::engine::ScadaEngine::new()))
});

pub fn get_engine() -> Arc<RwLock<core::engine::ScadaEngine>> {
    ENGINE.clone()
}
