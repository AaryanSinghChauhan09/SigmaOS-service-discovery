use sigmaos_service_discovery::{Service, ServiceDiscoveryManager, ServiceType};
use std::path::PathBuf;
use std::process;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  register <name> <type> <host> <port> - Register a service");
        eprintln!("  unregister <id> - Unregister a service");
        eprintln!("  list - List all registered services");
        eprintln!("  list-by-type <type> - List services by type");
        eprintln!("  list-online - List online services");
        eprintln!("  discover - Discover services");
        eprintln!("  list-discovered - List discovered services");
        eprintln!("  list-discovered-by-type <type> - List discovered services by type");
        eprintln!("  clear-discovered - Clear discovered services");
        eprintln!("  enable - Enable service discovery");
        eprintln!("  disable - Disable service discovery");
        eprintln!("  enable-mdns - Enable mDNS");
        eprintln!("  disable-mdns - Disable mDNS");
        eprintln!("  enable-broadcast - Enable broadcast");
        eprintln!("  disable-broadcast - Disable broadcast");
        eprintln!("  status - Show service discovery status");
        process::exit(1);
    }

    let state_path = dirs::state_dir()
        .map(|p| p.join("sigmaos/discovery.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/discovery.json"));

    let mut manager = match ServiceDiscoveryManager::new(state_path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to initialize service discovery manager: {}", e);
            process::exit(1);
        }
    };

    let result = match args[1].as_str() {
        "register" => {
            if args.len() < 6 {
                eprintln!("Usage: {} register <name> <type> <host> <port>", args[0]);
                process::exit(1);
            }
            let name = &args[2];
            let service_type = ServiceType::from_str(&args[3]);
            let host = &args[4];
            let port: u16 = args[5].parse().unwrap_or(0);
            let service = Service::new(name.clone(), service_type, host.clone(), port);
            manager.register_service(service)?;
            manager.save()?;
            println!("Service registered successfully");
            Ok(())
        }
        "unregister" => {
            if args.len() < 3 {
                eprintln!("Usage: {} unregister <id>", args[0]);
                process::exit(1);
            }
            let removed = manager.unregister_service(&args[2])?;
            if removed {
                manager.save()?;
                println!("Service unregistered successfully");
            } else {
                eprintln!("Service not found");
                process::exit(1);
            }
            Ok(())
        }
        "list" => {
            let services = manager.list_services();
            println!("Registered Services:");
            for service in services {
                println!(
                    "  {}: {} ({:?}) - {}:{} - {:?}",
                    service.id,
                    service.name,
                    service.service_type,
                    service.host,
                    service.port,
                    service.status
                );
            }
            Ok(())
        }
        "list-by-type" => {
            if args.len() < 3 {
                eprintln!("Usage: {} list-by-type <type>", args[0]);
                process::exit(1);
            }
            let service_type = ServiceType::from_str(&args[2]);
            let services = manager.list_services_by_type(&service_type);
            println!("Services of type {}:", service_type.as_str());
            for service in services {
                println!(
                    "  {}: {} - {}:{} - {:?}",
                    service.id, service.name, service.host, service.port, service.status
                );
            }
            Ok(())
        }
        "list-online" => {
            let services = manager.list_online_services();
            println!("Online Services:");
            for service in services {
                println!(
                    "  {}: {} ({:?}) - {}:{}",
                    service.id, service.name, service.service_type, service.host, service.port
                );
            }
            Ok(())
        }
        "discover" => {
            let discovered = manager.discover_services()?;
            manager.save()?;
            println!("Discovered {} services:", discovered.len());
            for service in discovered {
                println!(
                    "  {}: {} ({:?}) - {}:{}",
                    service.service.id,
                    service.service.name,
                    service.service.service_type,
                    service.service.host,
                    service.service.port
                );
            }
            Ok(())
        }
        "list-discovered" => {
            let discovered = manager.list_discovered_services();
            println!("Discovered Services:");
            for service in discovered {
                println!(
                    "  {}: {} ({:?}) - {}:{} - from {}",
                    service.service.id,
                    service.service.name,
                    service.service.service_type,
                    service.service.host,
                    service.service.port,
                    service
                        .source_ip
                        .map(|ip| ip.to_string())
                        .unwrap_or_else(|| "unknown".to_string())
                );
            }
            Ok(())
        }
        "list-discovered-by-type" => {
            if args.len() < 3 {
                eprintln!("Usage: {} list-discovered-by-type <type>", args[0]);
                process::exit(1);
            }
            let service_type = ServiceType::from_str(&args[2]);
            let discovered = manager.list_discovered_services_by_type(&service_type);
            println!("Discovered services of type {}:", service_type.as_str());
            for service in discovered {
                println!(
                    "  {}: {} - {}:{}",
                    service.service.id,
                    service.service.name,
                    service.service.host,
                    service.service.port
                );
            }
            Ok(())
        }
        "clear-discovered" => {
            manager.clear_discovered_services();
            manager.save()?;
            println!("Discovered services cleared");
            Ok(())
        }
        "enable" => {
            manager.enable();
            manager.save()?;
            println!("Service discovery enabled");
            Ok(())
        }
        "disable" => {
            manager.disable();
            manager.save()?;
            println!("Service discovery disabled");
            Ok(())
        }
        "enable-mdns" => {
            manager.enable_mdns();
            manager.save()?;
            println!("mDNS enabled");
            Ok(())
        }
        "disable-mdns" => {
            manager.disable_mdns();
            manager.save()?;
            println!("mDNS disabled");
            Ok(())
        }
        "enable-broadcast" => {
            manager.enable_broadcast();
            manager.save()?;
            println!("Broadcast enabled");
            Ok(())
        }
        "disable-broadcast" => {
            manager.disable_broadcast();
            manager.save()?;
            println!("Broadcast disabled");
            Ok(())
        }
        "status" => {
            println!("Service Discovery Status:");
            println!("  Enabled: {}", manager.is_enabled());
            println!("  mDNS: {}", manager.is_mdns_enabled());
            println!("  Broadcast: {}", manager.is_broadcast_enabled());
            println!("  Registered services: {}", manager.list_services().len());
            println!(
                "  Discovered services: {}",
                manager.list_discovered_services().len()
            );
            Ok(())
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    };

    result
}
