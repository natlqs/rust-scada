use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use crate::data::variable::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendArchive {
    pub id: String,
    pub name: String,
    pub variable_ids: Vec<String>,
    pub sample_interval_ms: u32,
    pub retention_days: u32,
    pub enabled: bool,
}

impl TrendArchive {
    pub fn new(
        id: String,
        name: String,
        variable_ids: Vec<String>,
        sample_interval_ms: u32,
    ) -> Self {
        Self {
            id,
            name,
            variable_ids,
            sample_interval_ms,
            retention_days: 30,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendSample {
    pub timestamp: DateTime<Utc>,
    pub values: Vec<SampleValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SampleValue {
    pub variable_id: String,
    pub value: Value,
}

impl TrendSample {
    pub fn new(timestamp: DateTime<Utc>, values: Vec<SampleValue>) -> Self {
        Self { timestamp, values }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendQuery {
    pub archive_id: String,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub variable_ids: Option<Vec<String>>,
    pub max_samples: Option<usize>,
}

impl Default for TrendQuery {
    fn default() -> Self {
        Self {
            archive_id: String::new(),
            start_time: None,
            end_time: None,
            variable_ids: None,
            max_samples: Some(1000),
        }
    }
}
