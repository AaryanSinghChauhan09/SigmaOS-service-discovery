//! SigmaOS service discovery (mDNS/zeroconf).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum ServiceError { InvalidService(String), }
impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::InvalidService(e) => write!(f, "invalid service: {e}"), }
    }
}
impl std::error::Error for ServiceError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Service { pub id: String, pub name: String, pub service_type: String, pub host: String, pub port: u16 }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ServiceDiscoveryConfig { pub services: BTreeMap<String, Service> }

impl ServiceDiscoveryConfig {
    pub fn new() -> Self { Self { services: BTreeMap::new() } }
    pub fn add_service(&mut self, service: Service) -> Result<(), ServiceError> {
        if service.name.is_empty() { return Err(ServiceError::InvalidService("name empty".into())); }
        self.services.insert(service.id.clone(), service);
        Ok(())
    }
    pub fn list_services(&self) -> Vec<&Service> { self.services.values().collect() }
    pub fn to_json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { serde_json::from_str(s) }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn test_add_service() { let mut cfg = ServiceDiscoveryConfig::new(); cfg.add_service(Service { id: "1".to_string(), name: "print".to_string(), service_type: "_ipp._tcp".to_string(), host: "printer.local".to_string(), port: 631 }).unwrap(); assert_eq!(cfg.list_services().len(), 1); } }
