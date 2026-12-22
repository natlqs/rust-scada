use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

use super::quality::Quality;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DataType {
    Bool,
    Byte,
    SByte,
    Word,
    Int,
    DWord,
    DInt,
    Real,
    LReal,
    String,
    DateTime,
    Blob,
    Array { element_type: Box<DataType>, length: usize },
    Struct { fields: Vec<(String, DataType)> },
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

    pub fn size_bytes(&self) -> usize {
        match self {
            DataType::Bool => 1,
            DataType::Byte | DataType::SByte => 1,
            DataType::Word | DataType::Int => 2,
            DataType::DWord | DataType::DInt | DataType::Real => 4,
            DataType::LReal => 8,
            DataType::String => 256,
            DataType::DateTime => 8,
            DataType::Blob => 0,
            DataType::Array { element_type, length } => element_type.size_bytes() * length,
            DataType::Struct { fields } => fields.iter().map(|(_, t)| t.size_bytes()).sum(),
        }
    }

    pub fn default_value(&self) -> Value {
        match self {
            DataType::Bool => Value::Bool(false),
            DataType::Byte | DataType::Word | DataType::DWord => Value::UInt(0),
            DataType::SByte | DataType::Int | DataType::DInt => Value::Int(0),
            DataType::Real | DataType::LReal => Value::Real(0.0),
            DataType::String => Value::String(String::new()),
            DataType::DateTime => Value::DateTime(Utc::now()),
            DataType::Blob => Value::Blob(vec![]),
            DataType::Array { .. } => Value::Array(vec![]),
            DataType::Struct { .. } => Value::Struct(std::collections::HashMap::new()),
        }
    }
}

impl fmt::Display for DataType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DataType::Bool => write!(f, "BOOL"),
            DataType::Byte => write!(f, "BYTE"),
            DataType::SByte => write!(f, "SByte"),
            DataType::Word => write!(f, "WORD"),
            DataType::Int => write!(f, "INT"),
            DataType::DWord => write!(f, "DWORD"),
            DataType::DInt => write!(f, "DINT"),
            DataType::Real => write!(f, "REAL"),
            DataType::LReal => write!(f, "LREAL"),
            DataType::String => write!(f, "STRING"),
            DataType::DateTime => write!(f, "DATETIME"),
            DataType::Blob => write!(f, "BLOB"),
            DataType::Array { element_type, length } => write!(f, "ARRAY[0..{}] OF {}", length - 1, element_type),
            DataType::Struct { .. } => write!(f, "STRUCT"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum Value {
    Bool(bool),
    UInt(u64),
    Int(i64),
    Real(f64),
    String(String),
    DateTime(DateTime<Utc>),
    Blob(Vec<u8>),
    Array(Vec<Value>),
    Struct(std::collections::HashMap<String, Value>),
}

impl Value {
    pub fn data_type(&self) -> DataType {
        match self {
            Value::Bool(_) => DataType::Bool,
            Value::UInt(_) => DataType::DWord,
            Value::Int(_) => DataType::DInt,
            Value::Real(_) => DataType::LReal,
            Value::String(_) => DataType::String,
            Value::DateTime(_) => DataType::DateTime,
            Value::Blob(_) => DataType::Blob,
            Value::Array(arr) if !arr.is_empty() => DataType::Array {
                element_type: Box::new(arr[0].data_type()),
                length: arr.len(),
            },
            Value::Array(_) => DataType::Array { element_type: Box::new(DataType::Real), length: 0 },
            Value::Struct(fields) => DataType::Struct {
                fields: fields.iter().map(|(k, v)| (k.clone(), v.data_type())).collect(),
            },
        }
    }

    pub fn to_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(v) => Some(*v),
            Value::Int(v) => Some(*v != 0),
            Value::UInt(v) => Some(*v != 0),
            Value::Real(v) => Some(v.abs() > 1e-9),
            Value::String(s) => match s.to_lowercase().as_str() {
                "true" | "1" | "on" | "yes" | "high" => Some(true),
                "false" | "0" | "off" | "no" | "low" => Some(false),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn to_i64(&self) -> Option<i64> {
        match self {
            Value::Int(v) => Some(*v),
            Value::UInt(v) => Some(*v as i64),
            Value::Bool(v) => Some(if *v { 1 } else { 0 }),
            Value::Real(v) => Some(*v as i64),
            Value::String(s) => s.parse().ok(),
            _ => None,
        }
    }

    pub fn to_u64(&self) -> Option<u64> {
        match self {
            Value::UInt(v) => Some(*v),
            Value::Int(v) => Some(*v as u64),
            Value::Bool(v) => Some(if *v { 1 } else { 0 }),
            Value::Real(v) => Some(*v as u64),
            Value::String(s) => s.parse().ok(),
            _ => None,
        }
    }

    pub fn to_f64(&self) -> Option<f64> {
        match self {
            Value::Real(v) => Some(*v),
            Value::Int(v) => Some(*v as f64),
            Value::UInt(v) => Some(*v as f64),
            Value::Bool(v) => Some(if *v { 1.0 } else { 0.0 }),
            Value::String(s) => s.parse().ok(),
            _ => None,
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            Value::Bool(v) => if *v { "TRUE".to_string() } else { "FALSE".to_string() },
            Value::Int(v) => format!("{}", v),
            Value::UInt(v) => format!("{}", v),
            Value::Real(v) => format!("{:.6}", v),
            Value::String(s) => s.clone(),
            Value::DateTime(dt) => dt.to_rfc3339(),
            Value::Blob(_) => "<binary>".to_string(),
            Value::Array(arr) => format!("[{}]", arr.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")),
            Value::Struct(fields) => {
                let entries: Vec<String> = fields.iter()
                    .map(|(k, v)| format!("{}: {}", k, v.to_string()))
                    .collect();
                format!("{{{}}}", entries.join(", "))
            }
        }
    }

    pub fn format_with_precision(&self, precision: Option<usize>) -> String {
        match self {
            Value::Real(v) => {
                if let Some(p) = precision {
                    format!("{:.1$}", v, p)
                } else {
                    format!("{:.2}", v)
                }
            }
            _ => self.to_string(),
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::UInt(a), Value::UInt(b)) => a == b,
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Real(a), Value::Real(b)) => a == b || (a.is_nan() && b.is_nan()),
            (Value::String(a), Value::String(b)) => a == b,
            (Value::DateTime(a), Value::DateTime(b)) => a == b,
            (Value::Blob(a), Value::Blob(b)) => a == b,
            (Value::Array(a), Value::Array(b)) => a == b,
            (Value::Struct(a), Value::Struct(b)) => a == b,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagValue {
    pub value: Value,
    pub quality: Quality,
    pub timestamp: DateTime<Utc>,
}

impl TagValue {
    pub fn new(value: Value, quality: Quality) -> Self {
        Self {
            value,
            quality,
            timestamp: Utc::now(),
        }
    }

    pub fn good(value: Value) -> Self {
        Self::new(value, Quality::Good)
    }

    pub fn bad() -> Self {
        Self::new(Value::Int(0), Quality::Bad)
    }
}
