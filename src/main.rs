#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::PathBuf;
fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/proxy.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/proxy.json"))
}
fn load() -> sigmaos_web_proxy::ProxyConfig {
    let path = state_path();
    if path.exists() {
        sigmaos_web_proxy::ProxyConfig::from_json(&fs::read_to_string(&path).unwrap())
            .unwrap_or_else(|_| sigmaos_web_proxy::ProxyConfig::new())
    } else {
        sigmaos_web_proxy::ProxyConfig::new()
    }
}
fn save(cfg: &sigmaos_web_proxy::ProxyConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!(
            "usage: sigmaos-web-proxy <command>\ncommands: add list enable disable set-port path"
        );
        return Ok(());
    }
    match args[0].as_str() {
        "add" => {
            if args.len() < 4 {
                return Err("usage: sigmaos-web-proxy add <id> <domain> <action>".into());
            }
            let mut cfg = load();
            cfg.add_rule(sigmaos_web_proxy::ProxyRule {
                id: args[1].clone(),
                domain: args[2].clone(),
                action: args[3].clone(),
            })?;
            save(&cfg)?;
            println!("rule '{}' added", args[1]);
        }
        "list" => {
            for rule in load().list_rules() {
                println!("{}: {} -> {}", rule.id, rule.domain, rule.action);
            }
        }
        "enable" => {
            let mut cfg = load();
            cfg.enabled = true;
            save(&cfg)?;
            println!("proxy enabled");
        }
        "disable" => {
            let mut cfg = load();
            cfg.enabled = false;
            save(&cfg)?;
            println!("proxy disabled");
        }
        "set-port" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-web-proxy set-port <port>".into());
            }
            let mut cfg = load();
            cfg.port = args[1].parse()?;
            save(&cfg)?;
            println!("port set to {}", args[1]);
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
