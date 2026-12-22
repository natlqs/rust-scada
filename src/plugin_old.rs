//! # Plugin System - Extend Everything!
//!
//! Plugin architecture to support future protocols without core changes.

pub trait ProtocolPlugin: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
}

// More plugin system coming soon!
