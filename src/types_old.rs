//! # Core Types - The Foundation of Future-Proof SCADA
//!
//! All data in RustSCADA flows through these carefully designed types.
//! No more type confusion or runtime errors!

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::fmt;
// use std::borrow::Borrow;
use std::ops::Deref;

// ==========================================
// Quality Status - The Heart of Industrial IoT
// ==========================================

/// Quality of a tag's value - compliant with OPC UA & ISA-88 standards
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Quality {
    /// Good quality - valid, reliable data
    Good = 0x00,
    /// Quality is uncertain - maybe stale or approximated
    Uncertain = 0x40,
    /// Bad quality - no connection, error, or out-of-range
    Bad = 0x80,
}

impl Quality {
    pub fn is_good(&self) -> bool {
        matches!(self, Quality::Good)
    }
    
    pub fn is_bad(&self) -> bool {
        matches!(self, Quality::Bad)
    }
    
    pub fn to_severity(&self) -> u8 {
        match self {
            Quality::Good => 0,
            Quality::Uncertain => 1,
            Quality::Bad => 2,
        }
    }
}

impl fmt::Display for Quality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

// ==========================================
// Data Types - Universal Tag Types
// ==========================================

/// Supported data types - comprehensive yet simple
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum DataType {
    /// Single bit - on/off, true/false
    Bool,
    /// 8-bit unsigned integer
    Byte,
    /// 8-bit signed integer
    SByte,
    /// 16-bit unsigned integer
    Word,
    /// 16-bit signed integer
    Int,
    /// 32-bit unsigned integer
    DWord,
    /// 32-bit signed integer
    DInt,
    /// 32-bit floating point
    Real,
    /// 64-bit floating point
    LReal,
    /// UTF-8 string
    String,
    /// Date & time
    DateTime,
    /// Raw binary data
    Blob,
}

impl DataType {
    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            DataType::Byte
            | DataType::SByte
            | DataType::Word
            | DataType::Int
            | DataType::DWord
            | DataType::DInt
            | DataType::Real
            | DataType::LReal
        )
    }
    
    pub fn default_value(&self) -> Value {
        match self {
            DataType::Bool => Value::Bool(false),
            DataType::Byte | DataType::Word | DataType::DWord => Value::Int(0),
            DataType::SByte | DataType::Int | DataType::DInt => Value::Int(0),
            DataType::Real | DataType::LReal => Value::Real(0.0),
            DataType::String => Value::String(String::new()),
            DataType::DateTime => Value::DateTime(Utc::now()),
            DataType::Blob => Value::Blob(vec![]),
        }
    }
}

// ==========================================
// Value Type - Polymorphic & Safe
// ==========================================

/// Tagged union for all possible tag values
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum Value {
    Bool(bool),
    Int(i64),
    Real(f64),
    String(String),
    DateTime(DateTime<Utc>),
    Blob(Vec<u8>),
}

impl Value {
    pub fn data_type(&self) -> DataType {
        match self {
            Value::Bool(_) => DataType::Bool,
            Value::Int(_) => DataType::DInt,
            Value::Real(_) => DataType::LReal,
            Value::String(_) => DataType::String,
            Value::DateTime(_) => DataType::DateTime,
            Value::Blob(_) => DataType::Blob,
        }
    }
    
    pub fn to_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(v) => Some(*v),
            Value::Int(v) => Some(*v != 0),
            Value::Real(v) => Some(v.abs() > 1e-9),
            _ => None,
        }
    }
    
    pub fn to_i64(&self) -> Option<i64> {
        match self {
            Value::Int(v) => Some(*v),
            Value::Bool(v) => Some(if *v { 1 } else { 0 }),
            Value::Real(v) => Some(*v as i64),
            _ => None,
        }
    }
    
    pub fn to_f64(&self) -> Option<f64> {
        match self {
            Value::Real(v) => Some(*v),
            Value::Int(v) => Some(*v as f64),
            Value::Bool(v) => Some(if *v { 1.0 } else { 0.0 }),
            _ => None,
        }
    }
    
    pub fn to_string(&self) -> String {
        match self {
            Value::Bool(v) => if *v { "TRUE" } else { "FALSE" }.to_string(),
            Value::Int(v) => format!("{}", v),
            Value::Real(v) => format!("{:.6}", v),
            Value::String(s) => s.clone(),
            Value::DateTime(dt) => dt.to_rfc3339(),
            Value::Blob(_) => "<binary>".to_string(),
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Real(a), Value::Real(b)) => a == b || (a.is_nan() && b.is_nan()),
            (Value::String(a), Value::String(b)) => a == b,
            (Value::DateTime(a), Value::DateTime(b)) => a == b,
            (Value::Blob(a), Value::Blob(b)) => a == b,
            _ => false,
        }
    }
}

// ==========================================
// Tag Definition - The Heart of SCADA
// ==========================================

/// Unique identifier for tags
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TagId(pub Uuid);

impl TagId {
    pub fn new() -> Self {
        TagId(Uuid::new_v4())
    }
    
    pub fn from_str(s: &str) -> Result<Self, uuid::Error> {
        Ok(TagId(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for TagId {
    fn from(u: Uuid) -> Self {
        TagId(u)
    }
}

impl AsRef<Uuid> for TagId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl Deref for TagId {
    type Target = Uuid;
    
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl fmt::Display for TagId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A single "Tag" - represents one process value or output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: TagId,
    pub name: String,
    pub description: String,
    pub data_type: DataType,

    // Configuration
    pub address: String,
    pub device_id: String,
    pub scan_rate_ms: u32,
    pub enabled: bool,
    pub read_only: bool,

    // Current state
    pub value: Value,
    pub quality: Quality,
    pub timestamp: DateTime<Utc>,

    // Metadata for display
    pub engineering_unit: Option<String>,
    pub scale_min: Option<f64>,
    pub scale_max: Option<f64>,
    pub format: Option<String>,
}

impl Tag {
    pub fn new(
        name: String,
        description: String,
        data_type: DataType,
        address: String,
        device_id: String,
    ) -> Self {
        Self {
            id: TagId::new(),
            name,
            description,
            data_type,
            address,
            device_id,
            scan_rate_ms: 1000,
            enabled: true,
            read_only: false,
            value: data_type.default_value(),
            quality: Quality::Bad,
            timestamp: Utc::now(),
            engineering_unit: None,
            scale_min: None,
            scale_max: None,
            format: None,
        }
    }
    
    pub fn update(&mut self, value: Value, quality: Quality) {
        self.value = value;
        self.quality = quality;
        self.timestamp = Utc::now();
    }
    
    pub fn format_value(&self) -> String {
        let raw = self.value.to_string();
        match (&self.format, &self.engineering_unit) {
            (Some(fmt), Some(unit)) => format!("{} {}", fmt.replace("{}", &raw), unit),
            (Some(fmt), None) => fmt.replace("{}", &raw),
            (None, Some(unit)) => format!("{} {}", raw, unit),
            (None, None) => raw,
        }
    }
}

// ==========================================
// Device & Driver Types
// ==========================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub protocol: String,
    pub config: serde_json::Value,
    pub enabled: bool,
    pub connected: bool,
}

// ==========================================
// HMI Types - Visualization & Display
// ==========================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HmiPage {
    pub id: String,
    pub name: String,
    pub widgets: Vec<HmiWidget>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HmiWidget {
    pub id: String,
    pub widget_type: WidgetType,
    pub config: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WidgetType {
    Text,
    Gauge,
    Bar,
    Trend,
    Button,
    Image,
    Container,
    Custom { name: String },
}
