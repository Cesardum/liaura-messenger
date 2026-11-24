#![allow(unreachable_code)]
use futures::StreamExt;
use libp2p::{
    identity, mdns, noise,
    swarm::{NetworkBehaviour, SwarmEvent},
    tcp, yamux, Multiaddr, PeerId,
};
use serde::Serialize;
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, RwLock},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredPeer {
    pub peer_id: String,
    pub short_peer_id: String,
    pub addresses: Vec<String>,
    pub source: String,
    pub last_seen_epoch: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalNodeInfo {
    pub peer_id: String,
    pub short_peer_id: String,
    pub listening_addresses: Vec<String>,
    pub listening_port: Option<u16>,
    pub status: String,
}

#[derive(Debug)]
pub enum DiscoveryCommand {
    Dial(Multiaddr),
}

#[derive(Clone)]
pub struct DiscoveryState {
    pub local_info: Arc<RwLock<LocalNodeInfo>>,
    pub peers: Arc<RwLock<HashMap<String, DiscoveredPeer>>>,
    pub cmd_tx: mpsc::Sender<DiscoveryCommand>,
}

#[allow(unreachable_code)]
#[derive(NetworkBehaviour)]
struct LiAuraDiscoveryBehaviour {
    mdns: mdns::tokio::Behaviour,
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn format_short_peer_id(peer_id: &str) -> String {
    if peer_id.len() <= 14 {
        return peer_id.to_string();
    }
    format!("{}...{}", &peer_id[..6], &peer_id[peer_id.len() - 6..])
}

/// Valida rigorosamente um endereço manual `IP:PORTA` ou `Multiaddr` (`/ip4/.../tcp/...`).
pub fn parse_manual_address(raw: &str) -> Result<Multiaddr, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return Err("Endereço inválido.".to_string());
    }
    if trimmed.starts_with('/') {
        return trimmed
            .parse::<Multiaddr>()
            .map_err(|_| "Multiaddr inválido. Use /ip4/192.168.1.10/tcp/4001".to_string());
    }
    let sock: SocketAddr = trimmed
        .parse()
        .map_err(|_| "Formato inválido. Use IP:PORTA (ex.: 192.168.1.10:4001)".to_string())?;
    let multi = match sock {
        SocketAddr::V4(v4) => format!("/ip4/{}/tcp/{}", v4.ip(), v4.port()),
        SocketAddr::V6(v6) => format!("/ip6/{}/tcp/{}", v6.ip(), v6.port()),
    };
    multi
        .parse::<Multiaddr>()
        .map_err(|e| format!("Falha ao converter endereço: {e}"))
}

fn extract_tcp_port(addr: &Multiaddr) -> Option<u16> {
    addr.iter().find_map(|p| match p {
        libp2p::multiaddr::Protocol::Tcp(port) => Some(port),
        _ => None,
    })
}

pub fn start_discovery_engine(app: Option<AppHandle>) -> Result<DiscoveryState, String> {
    let local_key = identity::Keypair::generate_ed25519();
    let local_peer_id = PeerId::from(local_key.public());
    let peer_id_str = local_peer_id.to_string();
    let short_id = format_short_peer_id(&peer_id_str);

    let mdns_behaviour = mdns::tokio::Behaviour::new(mdns::Config::default(), local_peer_id)
        .map_err(|e| format!("Falha ao inicializar mDNS: {e}"))?;

    let mut swarm = libp2p::SwarmBuilder::with_existing_identity(local_key)
        .with_tokio()
        .with_tcp(
            tcp::Config::default(),
            noise::Config::new,
            yamux::Config::default,
        )
        .map_err(|e| format!("Falha ao configurar transporte TCP/Noise/Yamux: {e}"))?
        .with_behaviour(|_| LiAuraDiscoveryBehaviour {
            mdns: mdns_behaviour,
        })
        .map_err(|e| format!("Falha ao configurar comportamento mDNS: {e}"))?
        .build();

    let port: u16 = std::env::var("LIAURA_P2P_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let listen_addr: Multiaddr = format!("/ip4/0.0.0.0/tcp/{port}")
        .parse()
        .map_err(|e| format!("Endereço de escuta inválido: {e}"))?;

    swarm
        .listen_on(listen_addr)
        .map_err(|e| format!("Falha ao iniciar escuta TCP: {e}"))?;

    let local_info = Arc::new(RwLock::new(LocalNodeInfo {
        peer_id: peer_id_str.clone(),
        short_peer_id: short_id,
        listening_addresses: Vec::new(),
        listening_port: None,
        status: "Iniciando".to_string(),
    }));
    let peers: Arc<RwLock<HashMap<String, DiscoveredPeer>>> = Arc::new(RwLock::new(HashMap::new()));
    let (cmd_tx, mut cmd_rx) = mpsc::channel::<DiscoveryCommand>(32);

    let info_ref = Arc::clone(&local_info);
    let peers_ref = Arc::clone(&peers);

    println!("[LIAURA-P2P] Local PeerId: {peer_id_str}");

    tokio::spawn(async move {
        loop {
            tokio::select! {
                Some(cmd) = cmd_rx.recv() => {
                    match cmd {
                        DiscoveryCommand::Dial(addr) => {
                            if let Err(e) = swarm.dial(addr.clone()) {
                                eprintln!("[LIAURA-P2P] Falha ao discar para {addr}: {e}");
                            }
                        }
                    }
                }
                event = swarm.select_next_some() => {
                    match event {
                        SwarmEvent::NewListenAddr { address, .. } => {
                            println!("[LIAURA-P2P] Escutando em {address}");
                            if let Ok(mut guard) = info_ref.write() {
                                let addr_str = address.to_string();
                                if !guard.listening_addresses.contains(&addr_str) {
                                    guard.listening_addresses.push(addr_str);
                                }
                                if guard.listening_port.is_none() {
                                    guard.listening_port = extract_tcp_port(&address);
                                }
                                guard.status = "Ativo (LAN)".to_string();
                            }
                        }
                        SwarmEvent::Behaviour(LiAuraDiscoveryBehaviourEvent::Mdns(mdns::Event::Discovered(list))) => {
                            for (peer_id, multiaddr) in list {
                                let pid = peer_id.to_string();
                                if pid == peer_id_str {
                                    continue;
                                }
                                println!("[LIAURA-MDNS] Descoberto par {pid} em {multiaddr}");
                                let updated = if let Ok(mut map) = peers_ref.write() {
                                    let entry = map.entry(pid.clone()).or_insert_with(|| DiscoveredPeer {
                                        peer_id: pid.clone(),
                                        short_peer_id: format_short_peer_id(&pid),
                                        addresses: Vec::new(),
                                        source: "mDNS".to_string(),
                                        last_seen_epoch: now_epoch(),
                                    });
                                    let addr_str = multiaddr.to_string();
                                    if !entry.addresses.contains(&addr_str) {
                                        entry.addresses.push(addr_str);
                                    }
                                    entry.last_seen_epoch = now_epoch();
                                    Some(entry.clone())
                                } else {
                                    None
                                };
                                if let (Some(app_handle), Some(peer_data)) = (&app, updated) {
                                    let _ = app_handle.emit("lan://peer-discovered", peer_data);
                                }
                            }
                        }
                        SwarmEvent::Behaviour(LiAuraDiscoveryBehaviourEvent::Mdns(mdns::Event::Expired(list))) => {
                            for (peer_id, _multiaddr) in list {
                                let pid = peer_id.to_string();
                                let removed = if let Ok(mut map) = peers_ref.write() {
                                    map.remove(&pid).is_some()
                                } else {
                                    false
                                };
                                if removed {
                                    println!("[LIAURA-MDNS] Par expirado: {pid}");
                                    if let Some(app_handle) = &app {
                                        let _ = app_handle.emit("lan://peer-expired", pid);
                                    }
                                }
                            }
                        }
                        SwarmEvent::ConnectionEstablished { peer_id, endpoint, .. } => {
                            let pid = peer_id.to_string();
                            let addr_str = endpoint.get_remote_address().to_string();
                            println!("[LIAURA-P2P] Conexão Noise estabelecida com {pid} ({addr_str})");
                            let updated = if let Ok(mut map) = peers_ref.write() {
                                let entry = map.entry(pid.clone()).or_insert_with(|| DiscoveredPeer {
                                    peer_id: pid.clone(),
                                    short_peer_id: format_short_peer_id(&pid),
                                    addresses: Vec::new(),
                                    source: "Manual".to_string(),
                                    last_seen_epoch: now_epoch(),
                                });
                                if !entry.addresses.contains(&addr_str) {
                                    entry.addresses.push(addr_str);
                                }
                                entry.last_seen_epoch = now_epoch();
                                Some(entry.clone())
                            } else {
                                None
                            };
                            if let (Some(app_handle), Some(peer_data)) = (&app, updated) {
                                let _ = app_handle.emit("lan://peer-discovered", peer_data);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    });

    Ok(DiscoveryState {
        local_info,
        peers,
        cmd_tx,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_ipv4_port_and_multiaddr() {
        let m1 = parse_manual_address("192.168.1.25:4001").expect("IPv4:porta deve ser válido");
        assert_eq!(m1.to_string(), "/ip4/192.168.1.25/tcp/4001");

        let m2 =
            parse_manual_address("/ip4/127.0.0.1/tcp/5000").expect("Multiaddr deve ser válido");
        assert_eq!(m2.to_string(), "/ip4/127.0.0.1/tcp/5000");
    }

    #[test]
    fn rejects_malformed_addresses() {
        assert!(parse_manual_address("").is_err());
        assert!(parse_manual_address("192.168.1.25").is_err());
        assert!(parse_manual_address("not-an-ip:abc").is_err());
    }

    #[test]
    fn formats_short_peer_id() {
        let id = "12D3KooWAbCdEfGhIjKlMnOpQrStUvWxYz1234567890";
        assert_eq!(format_short_peer_id(id), "12D3Ko...567890");
    }
}
