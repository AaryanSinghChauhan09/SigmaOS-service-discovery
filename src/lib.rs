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
    pub fn parse(s: &str) -> Self {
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

    /// Discovers services via mDNS (`avahi-browse`) when available,
    /// otherwise by enumerating local listening sockets via `ss`.
    pub fn discover_services(&mut self) -> Result<Vec<DiscoveredService>, ServiceError> {
        let discovered = if command_available("avahi-browse") {
            discover_mdns().unwrap_or_else(|_| discover_listeners())
        } else {
            discover_listeners()
        };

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

/// Checks whether `cmd` exists and is executable on PATH.
fn command_available(cmd: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| {
        let p = dir.join(cmd);
        p.is_file()
            && std::fs::metadata(&p)
                .map(|m| {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        m.permissions().mode() & 0o111 != 0
                    }
                    #[cfg(not(unix))]
                    {
                        true
                    }
                })
                .unwrap_or(false)
    })
}

/// Browses mDNS services via `avahi-browse -a -t -r` (terminates after
/// the initial browse). Returns discovered services; `Err` on failure.
fn discover_mdns() -> Result<Vec<DiscoveredService>, ServiceError> {
    let out = std::process::Command::new("timeout")
        .args(["15", "avahi-browse", "-a", "-t", "-r"])
        .output()
        .map_err(|e| ServiceError::NetworkError(format!("avahi-browse: {e}")))?;
    if !out.status.success() {
        return Err(ServiceError::NetworkError(
            "avahi-browse exited nonzero".to_string(),
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut discovered = Vec::new();
    for line in text.lines() {
        // "= eth0 IPv4 Name _service._tcp domain host port [addr]"
        let fields: Vec<&str> = line.split_whitespace().collect();
        if !line.starts_with('=') || fields.len() < 8 {
            continue;
        }
        let name = fields[3];
        let service_type = ServiceType::parse(fields[4]);
        let host = fields[6];
        let port: u16 = match fields[7].parse() {
            Ok(p) => p,
            Err(_) => continue,
        };
        let source_ip = fields.get(8).and_then(|s| s.parse::<Ipv4Addr>().ok());
        let mut service = Service::new(name.to_string(), service_type, host.to_string(), port);
        service.ip_address = source_ip;
        service.last_seen = Some(Utc::now());
        discovered.push(DiscoveredService {
            service,
            discovered_at: Utc::now(),
            source_ip,
            interface: fields[1].to_string(),
        });
    }
    Ok(discovered)
}

/// Enumerates local TCP listeners via `ss -tlnH` and maps well-known
/// ports to service types. Fallback when mDNS is unavailable.
fn discover_listeners() -> Vec<DiscoveredService> {
    let Ok(out) = std::process::Command::new("ss").args(["-tlnH"]).output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let default_iface = default_interface();
    let text = String::from_utf8_lossy(&out.stdout);
    let mut discovered = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        // "LISTEN 0 4096 127.0.0.1:631 0.0.0.0:*"
        if fields.len() < 4 {
            continue;
        }
        let local = fields[3];
        let (addr, port) = match local.rsplit_once(':') {
            Some((a, p)) => (a.trim_start_matches('[').trim_end_matches(']'), p),
            None => continue,
        };
        let port: u16 = match port.parse() {
            Ok(p) => p,
            Err(_) => continue,
        };
        let (service_type, label) = service_for_port(port);
        let source_ip = addr.parse::<Ipv4Addr>().ok();
        let is_loopback = addr == "127.0.0.1" || addr == "::1" || addr.starts_with("127.");
        let host = if is_loopback { "localhost" } else { addr };
        let interface = if is_loopback {
            "lo".to_string()
        } else {
            default_iface.clone()
        };
        let mut service = Service::new(
            format!("{label} ({addr}:{port})"),
            service_type,
            host.to_string(),
            port,
        );
        service.ip_address = source_ip;
        service.last_seen = Some(Utc::now());
        discovered.push(DiscoveredService {
            service,
            discovered_at: Utc::now(),
            source_ip,
            interface,
        });
    }
    discovered
}

/// Maps a TCP port to a service type and display label.
fn service_for_port(port: u16) -> (ServiceType, &'static str) {
    match port {
        22 => (ServiceType::Ssh, "SSH"),
        80 | 8080 | 8000 => (ServiceType::Http, "HTTP"),
        443 | 8443 => (ServiceType::Https, "HTTPS"),
        21 | 990 => (ServiceType::Ftp, "FTP"),
        631 | 515 => (ServiceType::Printer, "Printer/IPP"),
        139 | 445 => (ServiceType::FileSharing, "SMB"),
        3689 | 5000 | 7000 | 7100 => (ServiceType::MediaServer, "Media Server"),
        _ => (ServiceType::Custom(format!("tcp/{port}")), "TCP Service"),
    }
}

/// Name of the interface owning the default IPv4 route.
fn default_interface() -> String {
    let Ok(routes) = fs::read_to_string("/proc/net/route") else {
        return String::new();
    };
    for line in routes.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        // Iface Destination Gateway Flags ... — default route has
        // Destination 00000000.
        if fields.len() > 1 && fields[1] == "00000000" {
            return fields[0].to_string();
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_service_type_parsing() {
        assert_eq!(ServiceType::parse("_http._tcp"), ServiceType::Http);
        assert_eq!(ServiceType::parse("_https._tcp"), ServiceType::Https);
        assert_eq!(ServiceType::parse("_ipp._tcp"), ServiceType::Printer);
        assert_eq!(
            ServiceType::parse("_custom._tcp"),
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
        assert_eq!(manager.state.discovered_services.len(), discovered.len());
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
