//! SigmaOS service discovery for mDNS/zeroconf service registration and discovery.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur in service discovery.
#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Invalid service: {0}")]
    InvalidService(String),
    #[error("Service not found: {0}")]
    ServiceNotFound(String),
    #[error("Network error: {0}")]
    NetworkError(String),
}

/// Service type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServiceType {
    Http,
    Https,
    Ftp,
    Ssh,
    Printer,
    FileSharing,
    MediaServer,
    Custom(String),
}

impl ServiceType {
    /// Returns the service type string.
    pub fn as_str(&self) -> &str {
        match self {
            ServiceType::Http => "_http._tcp",
            ServiceType::Https => "_https._tcp",
            ServiceType::Ftp => "_ftp._tcp",
            ServiceType::Ssh => "_ssh._tcp",
            ServiceType::Printer => "_ipp._tcp",
            ServiceType::FileSharing => "_smb._tcp",
            ServiceType::MediaServer => "_daap._tcp",
            ServiceType::Custom(s) => s.as_str(),
        }
    }

    /// Parses a service type from string.
    pub fn from_str(s: &str) -> Self {
        match s {
            "_http._tcp" => ServiceType::Http,
            "_https._tcp" => ServiceType::Https,
            "_ftp._tcp" => ServiceType::Ftp,
            "_ssh._tcp" => ServiceType::Ssh,
            "_ipp._tcp" => ServiceType::Printer,
            "_smb._tcp" => ServiceType::FileSharing,
            "_daap._tcp" => ServiceType::MediaServer,
            _ => ServiceType::Custom(s.to_string()),
        }
    }
}

impl PartialEq for ServiceType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ServiceType::Http, ServiceType::Http) => true,
            (ServiceType::Https, ServiceType::Https) => true,
            (ServiceType::Ftp, ServiceType::Ftp) => true,
            (ServiceType::Ssh, ServiceType::Ssh) => true,
            (ServiceType::Printer, ServiceType::Printer) => true,
            (ServiceType::FileSharing, ServiceType::FileSharing) => true,
            (ServiceType::MediaServer, ServiceType::MediaServer) => true,
            (ServiceType::Custom(a), ServiceType::Custom(b)) => a == b,
            _ => false,
        }
    }
}

/// Service status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ServiceStatus {
    Online,
    Offline,
    Degraded,
    Unknown,
}

/// Service configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Service {
    pub id: String,
    pub name: String,
    pub service_type: ServiceType,
    pub host: String,
    pub port: u16,
    pub ip_address: Option<Ipv4Addr>,
    pub status: ServiceStatus,
    pub txt_records: HashMap<String, String>,
    pub priority: u16,
    pub weight: u16,
    pub ttl: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_seen: Option<DateTime<Utc>>,
}

impl Service {
    /// Creates a new service.
    pub fn new(name: String, service_type: ServiceType, host: String, port: u16) -> Self {
        let now = Utc::now();
        let id = format!("svc-{}-{}", now.timestamp(), now.timestamp_subsec_nanos());
        Self {
            id,
            name,
            service_type,
            host,
            port,
            ip_address: None,
            status: ServiceStatus::Unknown,
            txt_records: HashMap::new(),
            priority: 0,
            weight: 0,
            ttl: 120,
            created_at: now,
            updated_at: now,
            last_seen: None,
        }
    }

    /// Sets the IP address.
    pub fn set_ip_address(&mut self, ip: Ipv4Addr) {
        self.ip_address = Some(ip);
        self.updated_at = Utc::now();
    }

    /// Sets the status.
    pub fn set_status(&mut self, status: ServiceStatus) {
        self.status = status;
        self.updated_at = Utc::now();
        self.last_seen = Some(Utc::now());
    }

    /// Adds a TXT record.
    pub fn add_txt_record(&mut self, key: String, value: String) {
        self.txt_records.insert(key, value);
        self.updated_at = Utc::now();
    }

    /// Removes a TXT record.
    pub fn remove_txt_record(&mut self, key: &str) {
        self.txt_records.remove(key);
        self.updated_at = Utc::now();
    }

    /// Sets priority.
    pub fn set_priority(&mut self, priority: u16) {
        self.priority = priority;
        self.updated_at = Utc::now();
    }

    /// Sets weight.
    pub fn set_weight(&mut self, weight: u16) {
        self.weight = weight;
        self.updated_at = Utc::now();
    }

    /// Sets TTL.
    pub fn set_ttl(&mut self, ttl: u32) {
        self.ttl = ttl;
        self.updated_at = Utc::now();
    }

    /// Checks if service is online.
    pub fn is_online(&self) -> bool {
        self.status == ServiceStatus::Online
    }

    /// Checks if service is offline.
    pub fn is_offline(&self) -> bool {
        self.status == ServiceStatus::Offline
    }

    /// Gets the service URI.
    pub fn uri(&self) -> String {
        match self.service_type {
            ServiceType::Http => format!("http://{}:{}", self.host, self.port),
            ServiceType::Https => format!("https://{}:{}", self.host, self.port),
            ServiceType::Ftp => format!("ftp://{}:{}", self.host, self.port),
            ServiceType::Ssh => format!("ssh://{}:{}", self.host, self.port),
            _ => format!(
                "{}://{}:{}",
                self.service_type.as_str(),
                self.host,
                self.port
            ),
        }
    }
}

/// Discovered service instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredService {
    pub service: Service,
    pub discovered_at: DateTime<Utc>,
    pub source_ip: Option<Ipv4Addr>,
    pub interface: String,
}

/// Service discovery configuration state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceDiscoveryState {
    pub services: HashMap<String, Service>,
    pub discovered_services: HashMap<String, DiscoveredService>,
    pub enabled: bool,
    pub mdns_enabled: bool,
    pub broadcast_enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ServiceDiscoveryState {
    /// Creates a new service discovery state.
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            services: HashMap::new(),
            discovered_services: HashMap::new(),
            enabled: true,
            mdns_enabled: true,
            broadcast_enabled: true,
            created_at: now,
            updated_at: now,
        }
    }

    /// Enables service discovery.
    pub fn enable(&mut self) {
        self.enabled = true;
        self.updated_at = Utc::now();
    }

    /// Disables service discovery.
    pub fn disable(&mut self) {
        self.enabled = false;
        self.updated_at = Utc::now();
    }

    /// Enables mDNS.
    pub fn enable_mdns(&mut self) {
        self.mdns_enabled = true;
        self.updated_at = Utc::now();
    }

    /// Disables mDNS.
    pub fn disable_mdns(&mut self) {
        self.mdns_enabled = false;
        self.updated_at = Utc::now();
    }

    /// Enables broadcast.
    pub fn enable_broadcast(&mut self) {
        self.broadcast_enabled = true;
        self.updated_at = Utc::now();
    }

    /// Disables broadcast.
    pub fn disable_broadcast(&mut self) {
        self.broadcast_enabled = false;
        self.updated_at = Utc::now();
    }
}

impl Default for ServiceDiscoveryState {
    fn default() -> Self {
        Self::new()
    }
}

/// Service discovery manager.
pub struct ServiceDiscoveryManager {
    pub state: ServiceDiscoveryState,
    pub state_path: PathBuf,
}

impl ServiceDiscoveryManager {
    /// Creates a new service discovery manager.
    pub fn new(state_path: PathBuf) -> Result<Self, ServiceError> {
        let state = if state_path.exists() {
            let content = fs::read_to_string(&state_path)?;
            serde_json::from_str(&content)?
        } else {
            ServiceDiscoveryState::new()
        };

        Ok(Self { state, state_path })
    }

    /// Saves the current state.
    pub fn save(&self) -> Result<(), ServiceError> {
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.state)?;
        fs::write(&self.state_path, json)?;
        Ok(())
    }

    /// Registers a service.
    pub fn register_service(&mut self, service: Service) -> Result<(), ServiceError> {
        if service.name.is_empty() {
            return Err(ServiceError::InvalidService("name cannot be empty".into()));
        }
        if service.host.is_empty() {
            return Err(ServiceError::InvalidService("host cannot be empty".into()));
        }
        self.state.services.insert(service.id.clone(), service);
        self.state.updated_at = Utc::now();
        Ok(())
    }

    /// Unregisters a service.
    pub fn unregister_service(&mut self, service_id: &str) -> Result<bool, ServiceError> {
        let removed = self.state.services.remove(service_id).is_some();
        if removed {
            self.state.updated_at = Utc::now();
        }
        Ok(removed)
    }

    /// Gets a service by ID.
    pub fn get_service(&self, service_id: &str) -> Option<&Service> {
        self.state.services.get(service_id)
    }

    /// Gets a mutable service by ID.
    pub fn get_service_mut(&mut self, service_id: &str) -> Option<&mut Service> {
        self.state.services.get_mut(service_id)
    }

    /// Lists all registered services.
    pub fn list_services(&self) -> Vec<&Service> {
        self.state.services.values().collect()
    }

    /// Lists services by type.
    pub fn list_services_by_type(&self, service_type: &ServiceType) -> Vec<&Service> {
        self.state
            .services
            .values()
            .filter(|s| &s.service_type == service_type)
            .collect()
    }

    /// Lists online services.
    pub fn list_online_services(&self) -> Vec<&Service> {
        self.state
            .services
            .values()
            .filter(|s| s.is_online())
            .collect()
    }

    /// Discovers services (simulated).
    pub fn discover_services(&mut self) -> Result<Vec<DiscoveredService>, ServiceError> {
        // Simulate service discovery
        let discovered = vec![
            DiscoveredService {
                service: Service::new(
                    "Web Server".to_string(),
                    ServiceType::Http,
                    "webserver.local".to_string(),
                    80,
                ),
                discovered_at: Utc::now(),
                source_ip: Some(Ipv4Addr::new(192, 168, 1, 100)),
                interface: "eth0".to_string(),
            },
            DiscoveredService {
                service: Service::new(
                    "Printer".to_string(),
                    ServiceType::Printer,
                    "printer.local".to_string(),
                    631,
                ),
                discovered_at: Utc::now(),
                source_ip: Some(Ipv4Addr::new(192, 168, 1, 101)),
                interface: "eth0".to_string(),
            },
        ];

        for discovered_service in &discovered {
            self.state.discovered_services.insert(
                discovered_service.service.id.clone(),
                discovered_service.clone(),
            );
        }

        self.state.updated_at = Utc::now();
        Ok(discovered)
    }

    /// Lists discovered services.
    pub fn list_discovered_services(&self) -> Vec<&DiscoveredService> {
        self.state.discovered_services.values().collect()
    }

    /// Lists discovered services by type.
    pub fn list_discovered_services_by_type(
        &self,
        service_type: &ServiceType,
    ) -> Vec<&DiscoveredService> {
        self.state
            .discovered_services
            .values()
            .filter(|d| &d.service.service_type == service_type)
            .collect()
    }

    /// Clears discovered services.
    pub fn clear_discovered_services(&mut self) {
        self.state.discovered_services.clear();
        self.state.updated_at = Utc::now();
    }

    /// Enables service discovery.
    pub fn enable(&mut self) {
        self.state.enable();
    }

    /// Disables service discovery.
    pub fn disable(&mut self) {
        self.state.disable();
    }

    /// Enables mDNS.
    pub fn enable_mdns(&mut self) {
        self.state.enable_mdns();
    }

    /// Disables mDNS.
    pub fn disable_mdns(&mut self) {
        self.state.disable_mdns();
    }

    /// Enables broadcast.
    pub fn enable_broadcast(&mut self) {
        self.state.enable_broadcast();
    }

    /// Disables broadcast.
    pub fn disable_broadcast(&mut self) {
        self.state.disable_broadcast();
    }

    /// Checks if service discovery is enabled.
    pub fn is_enabled(&self) -> bool {
        self.state.enabled
    }

    /// Checks if mDNS is enabled.
    pub fn is_mdns_enabled(&self) -> bool {
        self.state.mdns_enabled
    }

    /// Checks if broadcast is enabled.
    pub fn is_broadcast_enabled(&self) -> bool {
        self.state.broadcast_enabled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_service_type_parsing() {
        assert_eq!(ServiceType::from_str("_http._tcp"), ServiceType::Http);
        assert_eq!(ServiceType::from_str("_https._tcp"), ServiceType::Https);
        assert_eq!(ServiceType::from_str("_ipp._tcp"), ServiceType::Printer);
        assert_eq!(
            ServiceType::from_str("_custom._tcp"),
            ServiceType::Custom("_custom._tcp".to_string())
        );
    }

    #[test]
    fn test_service_creation() {
        let service = Service::new(
            "Web Server".to_string(),
            ServiceType::Http,
            "webserver.local".to_string(),
            80,
        );
        assert_eq!(service.name, "Web Server");
        assert_eq!(service.service_type, ServiceType::Http);
        assert_eq!(service.port, 80);
        assert_eq!(service.status, ServiceStatus::Unknown);
    }

    #[test]
    fn test_service_settings() {
        let mut service = Service::new(
            "Web Server".to_string(),
            ServiceType::Http,
            "webserver.local".to_string(),
            80,
        );
        service.set_ip_address(Ipv4Addr::new(192, 168, 1, 100));
        service.set_status(ServiceStatus::Online);
        service.add_txt_record("path".to_string(), "/api".to_string());
        service.set_priority(10);
        service.set_weight(5);
        service.set_ttl(300);

        assert_eq!(service.ip_address, Some(Ipv4Addr::new(192, 168, 1, 100)));
        assert_eq!(service.status, ServiceStatus::Online);
        assert_eq!(service.txt_records.get("path"), Some(&"/api".to_string()));
        assert_eq!(service.priority, 10);
        assert_eq!(service.weight, 5);
        assert_eq!(service.ttl, 300);
        assert!(service.is_online());
    }

    #[test]
    fn test_service_uri() {
        let service = Service::new(
            "Web Server".to_string(),
            ServiceType::Http,
            "webserver.local".to_string(),
            80,
        );
        assert_eq!(service.uri(), "http://webserver.local:80");

        let service = Service::new(
            "Secure Server".to_string(),
            ServiceType::Https,
            "secure.local".to_string(),
            443,
        );
        assert_eq!(service.uri(), "https://secure.local:443");
    }

    #[test]
    fn test_service_discovery_state_creation() {
        let state = ServiceDiscoveryState::new();
        assert!(state.enabled);
        assert!(state.mdns_enabled);
        assert!(state.broadcast_enabled);
        assert_eq!(state.services.len(), 0);
        assert_eq!(state.discovered_services.len(), 0);
    }

    #[test]
    fn test_service_discovery_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("discovery.json");
        let manager = ServiceDiscoveryManager::new(state_path).unwrap();
        assert_eq!(manager.state.services.len(), 0);
    }

    #[test]
    fn test_register_service() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("discovery.json");
        let mut manager = ServiceDiscoveryManager::new(state_path).unwrap();

        let service = Service::new(
            "Web Server".to_string(),
            ServiceType::Http,
            "webserver.local".to_string(),
            80,
        );
        let service_id = service.id.clone();
        manager.register_service(service).unwrap();

        assert_eq!(manager.state.services.len(), 1);
        assert!(manager.get_service(&service_id).is_some());
    }

    #[test]
    fn test_unregister_service() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("discovery.json");
        let mut manager = ServiceDiscoveryManager::new(state_path).unwrap();

        let service = Service::new(
            "Web Server".to_string(),
            ServiceType::Http,
            "webserver.local".to_string(),
            80,
        );
        let service_id = service.id.clone();
        manager.register_service(service).unwrap();
        assert_eq!(manager.state.services.len(), 1);

        let removed = manager.unregister_service(&service_id).unwrap();
        assert!(removed);
        assert_eq!(manager.state.services.len(), 0);
    }

    #[test]
    fn test_list_services_by_type() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("discovery.json");
        let mut manager = ServiceDiscoveryManager::new(state_path).unwrap();

        manager
            .register_service(Service::new(
                "Web Server".to_string(),
                ServiceType::Http,
                "webserver.local".to_string(),
                80,
            ))
            .unwrap();
        manager
            .register_service(Service::new(
                "Printer".to_string(),
                ServiceType::Printer,
                "printer.local".to_string(),
                631,
            ))
            .unwrap();

        let http_services = manager.list_services_by_type(&ServiceType::Http);
        assert_eq!(http_services.len(), 1);
        assert_eq!(http_services[0].name, "Web Server");

        let printer_services = manager.list_services_by_type(&ServiceType::Printer);
        assert_eq!(printer_services.len(), 1);
        assert_eq!(printer_services[0].name, "Printer");
    }

    #[test]
    fn test_discover_services() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("discovery.json");
        let mut manager = ServiceDiscoveryManager::new(state_path).unwrap();

        let discovered = manager.discover_services().unwrap();
        assert_eq!(discovered.len(), 2);
        assert_eq!(manager.state.discovered_services.len(), 2);
    }

    #[test]
    fn test_enable_disable() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("discovery.json");
        let mut manager = ServiceDiscoveryManager::new(state_path).unwrap();

        manager.disable();
        assert!(!manager.is_enabled());

        manager.enable();
        assert!(manager.is_enabled());

        manager.disable_mdns();
        assert!(!manager.is_mdns_enabled());

        manager.enable_mdns();
        assert!(manager.is_mdns_enabled());

        manager.disable_broadcast();
        assert!(!manager.is_broadcast_enabled());

        manager.enable_broadcast();
        assert!(manager.is_broadcast_enabled());
    }
}
