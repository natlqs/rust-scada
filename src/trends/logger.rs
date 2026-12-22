use crate::config::TrendConfig;
use crate::data::variable::{Value, VariableStore};
use crate::error::Result;
use crate::trends::archive::{SampleValue, TrendArchive, TrendSample};
use chrono::Utc;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::broadcast;

pub struct TrendLogger {
    archives: Arc<RwLock<HashMap<String, TrendArchive>>>,
    samples: Arc<RwLock<HashMap<String, Vec<TrendSample>>>>,
    notifier: broadcast::Sender<TrendSample>,
}

impl Default for TrendLogger {
    fn default() -> Self {
        Self::new()
    }
}

impl TrendLogger {
    pub fn new() -> Self {
        let (notifier, _) = broadcast::channel(1024);
        Self {
            archives: Arc::new(RwLock::new(HashMap::new())),
            samples: Arc::new(RwLock::new(HashMap::new())),
            notifier: Arc::new(notifier),
        }
    }

    pub fn add_archive(&self, config: &TrendConfig) {
        let archive = TrendArchive {
            id: config.id.clone(),
            name: config.name.clone(),
            variable_ids: config.variable_ids.clone(),
            sample_interval_ms: config.sample_interval_ms,
            retention_days: config.retention_days,
            enabled: config.enabled,
        };
        self.archives.write().insert(archive.id.clone(), archive);
        self.samples.write().insert(config.id.clone(), Vec::new());
    }

    pub fn get_archive(&self, id: &str) -> Option<TrendArchive> {
        self.archives.read().get(id).cloned()
    }

    pub fn get_all_archives(&self) -> Vec<TrendArchive> {
        self.archives.read().values().cloned().collect()
    }

    pub fn sample(&self, variable_store: &VariableStore) {
        let archives = self.archives.read().clone();
        drop(archives);

        for (id, archive) in self.archives.read().iter() {
            if !archive.enabled {
                continue;
            }

            let mut sample_values = Vec::new();
            for var_id in &archive.variable_ids {
                if let Some(var) = variable_store.get(var_id) {
                    sample_values.push(SampleValue {
                        variable_id: var_id.clone(),
                        value: var.value.clone(),
                    });
                }
            }

            if !sample_values.is_empty() {
                let sample = TrendSample::new(Utc::now(), sample_values);
                self.add_sample(id, sample);
            }
        }
    }

    fn add_sample(&self, archive_id: &str, sample: TrendSample) {
        let mut samples = self.samples.write();
        if let Some(archive_samples) = samples.get_mut(archive_id) {
            archive_samples.push(sample.clone());
            let _ = self.notifier.send(sample);
        }
    }

    pub fn query(
        &self,
        archive_id: &str,
        start_time: Option<chrono::DateTime<Utc>>,
        end_time: Option<chrono::DateTime<Utc>>,
        max_samples: Option<usize>,
    ) -> Vec<TrendSample> {
        let samples = self.samples.read();
        let archive_samples = match samples.get(archive_id) {
            Some(s) => s,
            None => return Vec::new(),
        };

        let start = start_time.unwrap_or_else(|| Utc::now() - chrono::Duration::hours(1));
        let end = end_time.unwrap_or_else(Utc::now);
        let max = max_samples.unwrap_or(1000);

        archive_samples
            .iter()
            .filter(|s| s.timestamp >= start && s.timestamp <= end)
            .take(max)
            .cloned()
            .collect()
    }

    pub fn get_latest(&self, archive_id: &str) -> Option<TrendSample> {
        self.samples.read().get(archive_id).and_then(|s| s.last().cloned())
    }

    pub fn export_csv(&self, archive_id: &str) -> Option<String> {
        let samples = self.samples.read().get(archive_id)?;
        if samples.is_empty() {
            return None;
        }

        let mut csv = String::from("timestamp");
        if let Some(first) = samples.first() {
            for sv in &first.values {
                csv.push_str(&format!(",{}", sv.variable_id));
            }
        }
        csv.push('\n');

        for sample in samples {
            csv.push_str(&sample.timestamp.to_rfc3339());
            for sv in &sample.values {
                csv.push(',');
                csv.push_str(&value_to_string(&sv.value));
            }
            csv.push('\n');
        }

        Some(csv)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<TrendSample> {
        self.notifier.subscribe()
    }

    pub fn cleanup_old_samples(&self) {
        let archives = self.archives.read().clone();
        let cutoff = Utc::now() - chrono::Duration::days(365);
        let mut samples = self.samples.write();

        for (id, archive) in archives.iter() {
            if let Some(archive_samples) = samples.get_mut(id) {
                let retention = chrono::Duration::days(archive.retention_days as i64);
                let cutoff = Utc::now() - retention;
                archive_samples.retain(|s| s.timestamp > cutoff);
            }
        }
    }
}

fn value_to_string(value: &Value) -> String {
    match value {
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Real(r) => r.to_string(),
        Value::String(s) => s.clone(),
    }
}
