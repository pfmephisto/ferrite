mod app;
mod backend;
mod server;
mod session;
mod state;
mod ui;

use std::sync::{Arc, Mutex};

use anyhow::Result;
use russh::server::Server;

fn load_or_create_host_key(path: &str) -> Result<russh_keys::key::KeyPair> {
    if std::path::Path::new(path).exists() {
        Ok(russh_keys::load_secret_key(path, None)?)
    } else {
        let key = russh_keys::key::KeyPair::generate_ed25519()
            .ok_or_else(|| anyhow::anyhow!("failed to generate host key"))?;
        russh_keys::encode_pkcs8_pem(&key, std::fs::File::create(path)?)?;
        log::info!("Generated new host key → {path}");
        Ok(key)
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    let db_path = std::env::var("FERRITE_DB").unwrap_or_else(|_| "ferrite.db".to_string());
    let port: u16 = std::env::var("FERRITE_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(2222);
    let host = std::env::var("FERRITE_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());

    let shared_state = Arc::new(Mutex::new(state::SharedState::new(&db_path)?));

    let key_path = std::env::var("FERRITE_HOST_KEY")
        .unwrap_or_else(|_| "ferrite_host_key".to_string());
    let key_pair = load_or_create_host_key(&key_path)?;

    let config = Arc::new(russh::server::Config {
        keys: vec![key_pair],
        inactivity_timeout: Some(std::time::Duration::from_secs(600)),
        auth_rejection_time: std::time::Duration::from_secs(1),
        auth_rejection_time_initial: Some(std::time::Duration::from_secs(0)),
        ..Default::default()
    });

    let addr = format!("{host}:{port}");
    log::info!("Ferrite Dashboard starting on {}", addr);
    eprintln!("Ferrite Dashboard listening on {addr}");

    let mut server = server::DashboardServer::new(shared_state);
    server
        .run_on_address(config, &*addr)
        .await?;

    Ok(())
}
