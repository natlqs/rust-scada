use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;

use super::trait_def::*;

pub struct DriverRegistry {
    drivers: Arc<RwLock<HashMap<String, Box<dyn DriverClone>>>>,
    configs: Arc<RwLock<HashMap<String, DeviceConfig>>>,
}

impl Default for DriverRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl DriverRegistry {
    pub fn new() -> Self {
        Self {
            drivers: Arc::new(RwLock::new(HashMap::new())),
            configs: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn register(&self, id: String, driver: Box<dyn DriverClone>, config: DeviceConfig) {
        let mut drivers = self.drivers.write();
        let mut configs = self.configs.write();
        drivers.insert(id.clone(), driver);
        configs.insert(id, config);
    }

    pub fn get(&self, id: &str) -> Option<Box<dyn DriverClone>> {
        let drivers = self.drivers.read();
        drivers.get(id).cloned()
    }

    pub fn get_config(&self, id: &str) -> Option<DeviceConfig> {
        let configs = self.configs.read();
        configs.get(id).cloned()
    }

    pub fn list(&self) -> Vec<String> {
        let drivers = self.drivers.read();
        drivers.keys().cloned().collect()
    }

    pub fn list_with_info(&self) -> Vec<(String, String, String, bool)> {
        let drivers = self.drivers.read();
        let mut result = Vec::new();
        for (id, driver) in drivers.iter() {
            result.push((
                id.clone(),
                driver.name().to_string(),
                driver.protocol().to_string(),
                false,
            ));
        }
        result
    }

    pub fn remove(&self, id: &str) -> bool {
        let mut drivers = self.drivers.write();
        let mut configs = self.configs.write();
        configs.remove(id);
        drivers.remove(id).is_some()
    }

    pub fn count(&self) -> usize {
        self.drivers.read().len()
    }
}

pub trait DriverClone: Driver {
    fn clone_box(&self) -> Box<dyn DriverClone>;
}

impl<T> DriverClone for T
where
    T: Driver + Clone + 'static,
{
    fn clone_box(&self) -> Box<dyn DriverClone> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn DriverClone> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}
