//! # Error Handling - Beautiful, Informative Errors
//!
//! Comprehensive error types that make debugging easy
//! and provide clear user feedback.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ScadaError {
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    #[error("Tag not found: {0}")]
    TagNotFound(String),
    
    #[error("Device not found: {0}")]
    DeviceNotFound(String),
    
    #[error("Communication error: {0}")]
    CommunicationError(String),
    
    #[error("Protocol error: {0}")]
    ProtocolError(String),
    
    #[error("Database error: {0}")]
    DatabaseError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    
    #[error("Internal error: {0}")]
    InternalError(String),
    
    #[error("Plugin error: {0}")]
    PluginError(String),
    
    #[error("Authentication error: {0}")]
    AuthError(String),
    
    #[error("Validation error: {0}")]
    ValidationError(String),
}

pub type Result<T> = std::result::Result<T, ScadaError>;

// Extension trait for convenient error wrapping
pub trait ErrorExt<T, E> {
    fn context<C>(self, context: C) -> Result<T>
    where
        C: std::fmt::Display;
}

impl<T, E> ErrorExt<T, E> for std::result::Result<T, E>
where
    E: std::fmt::Display,
{
    fn context<C>(self, context: C) -> Result<T>
    where
        C: std::fmt::Display,
    {
        self.map_err(|e| ScadaError::InternalError(format!("{}: {}", context, e)))
    }
}
