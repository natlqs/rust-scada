use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

use crate::core::value::Value;
use crate::core::quality::Quality;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendDefinition {
    pub id: String,
    pub name: String,
    pub tag_ids: Vec<String>,
    pub time_range_seconds: u32,
    pub update_interval_ms: u32,
    pub y_axis_min: Option<f64>,
    pub y_axis_max: Option<f64>,
    pub auto_scale: bool,
    pub show_grid: bool,
    pub show_legend: bool,
    pub line_width: f32,
    pub colors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendData {
    pub tag_id: String,
    pub samples: Vec<TrendSample>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendSample {
    pub timestamp: DateTime<Utc>,
    pub value: f64,
    pub quality: Quality,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalQuery {
    pub tag_ids: Vec<String>,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub aggregation: AggregationType,
    pub interval_seconds: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AggregationType {
    Raw,
    Average,
    Min,
    Max,
    Count,
    Sum,
    First,
    Last,
}
