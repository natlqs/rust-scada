use crate::data::variable::{DataType, Value};
use async_trait::async_trait;

#[async_trait]
pub trait CommunicationDriver: Send + Sync {
    fn name(&self) -> &str;
    fn is_connected(&self) -> bool;
    async fn connect(&self) -> crate::error::Result<()>;
    async fn disconnect(&self) -> crate::error::Result<()>;
    async fn read(&self, address: &str, data_type: DataType) -> crate::error::Result<Value>;
    async fn write(&self, address: &str, value: &Value) -> crate::error::Result<()>;
    async fn read_multiple(
        &self,
        addresses: &[(String, DataType)],
    ) -> crate::error::Result<Vec<Value>> {
        let mut results = Vec::with_capacity(addresses.len());
        for (addr, dtype) in addresses {
            results.push(self.read(addr, dtype.clone()).await?);
        }
        Ok(results)
    }
}
