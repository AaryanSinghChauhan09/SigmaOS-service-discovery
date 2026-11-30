use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/service-discovery.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/service-discovery.json")) }
fn load() -> sigmaos_service_discovery::ServiceDiscoveryConfig {
    let path = state_path();
    if path.exists() { sigmaos_service_discovery::ServiceDiscoveryConfig::from_json(&fs::read_to_string(&path).unwrap()).unwrap_or_else(|_| sigmaos_service_discovery::ServiceDiscoveryConfig::new()) }
    else { sigmaos_service_discovery::ServiceDiscoveryConfig::new() }
}
fn save(cfg: &sigmaos_service_discovery::ServiceDiscoveryConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-service-discovery <command>\ncommands: add list remove browse path"); return Ok(()); }
    match args[0].as_str() {
        "add" => {
            if args.len() < 6 { return Err("usage: sigmaos-service-discovery add <id> <name> <type> <host> <port>".into()); }
            let mut cfg = load();
            cfg.add_service(sigmaos_service_discovery::Service { id: args[1].clone(), name: args[2].clone(), service_type: args[3].clone(), host: args[4].clone(), port: args[5].parse()? })?;
            save(&cfg)?;
            println!("service '{}' added", args[1]);
        }
        "list" => { for svc in load().list_services() { println!("{}: {} ({}): {}:{} {}", svc.id, svc.name, svc.service_type, svc.host, svc.port); } }
        "remove" => {
            if args.len() != 2 { return Err("usage: sigmaos-service-discovery remove <id>".into()); }
            let mut cfg = load();
            cfg.services.remove(&args[1]);
            save(&cfg)?;
            println!("service '{}' removed", args[1]);
        }
        "browse" => { println!("browsing for services..."); }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
