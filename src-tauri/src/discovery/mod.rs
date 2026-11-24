#![allow(unreachable_code)]
use crate::identity as liaura_identity;
use crate::p2p::{now_ms, validate_incoming_envelope, WireAck, WireEnvelope, LIAURA_MSG_PROTOCOL};
use crate::storage::{self, StoredMessage};
use futures::StreamExt;
use libp2p::{
    mdns, noise,
    request_response::{self, OutboundRequestId, ProtocolSupport},
    swarm::{NetworkBehaviour, SwarmEvent},
    tcp, yamux, Multiaddr, PeerId, StreamProtocol,
};
use serde::Serialize;
use std::{
    collections::HashMap,
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, RwLock},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, oneshot};

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredPeer {
    pub peer_id: String,
    pub short_peer_id: String,
    pub display_name: Option<String>,
    pub personal_message: Option<String>,
    pub status: Option<String>,
    pub avatar_data_url: Option<String>,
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

#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum DiscoveryCommand {
    Dial(Multiaddr),
    SendMessage {
        target_peer_id: PeerId,
        envelope: WireEnvelope,
        reply_tx: oneshot::Sender<Result<WireAck, String>>,
    },
    BroadcastProfile(crate::storage::LocalProfile),
    Shutdown,
}

#[derive(Clone)]
pub struct DiscoveryState {
    pub local_info: Arc<RwLock<LocalNodeInfo>>,
    pub peers: Arc<RwLock<HashMap<String, DiscoveredPeer>>>,
    pub cmd_tx: mpsc::Sender<DiscoveryCommand>,
    pub db_path: PathBuf,
}

#[derive(NetworkBehaviour)]
struct LiAuraDiscoveryBehaviour {
    mdns: mdns::tokio::Behaviour,
    messaging: request_response::json::Behaviour<WireEnvelope, WireAck>,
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

pub fn compute_reconnect_backoff_ms(attempt: u32) -> u64 {
    let shift = attempt.min(6);
    (1000u64.saturating_mul(1u64 << shift)).min(60_000)
}

pub fn is_virtual_interface_name(iface: &str) -> bool {
    let lower = iface.trim().to_lowercase();
    lower == "lo"
        || lower.starts_with("docker")
        || lower.starts_with("br-")
        || lower.starts_with("veth")
        || lower.starts_with("virbr")
}

pub fn start_discovery_engine(
    app: Option<AppHandle>,
    db_path: PathBuf,
) -> Result<DiscoveryState, String> {
    let _ = storage::init_database(&db_path)?;

    let data_dir = db_path
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let local_key = liaura_identity::load_or_create_keypair(&data_dir)?;
    let local_peer_id = PeerId::from(local_key.public());
    let peer_id_str = local_peer_id.to_string();
    let short_id = format_short_peer_id(&peer_id_str);

    let mdns_behaviour = mdns::tokio::Behaviour::new(mdns::Config::default(), local_peer_id)
        .map_err(|e| format!("Falha ao inicializar mDNS: {e}"))?;

    let msg_behaviour = request_response::json::Behaviour::<WireEnvelope, WireAck>::new(
        [(
            StreamProtocol::new(LIAURA_MSG_PROTOCOL),
            ProtocolSupport::Full,
        )],
        request_response::Config::default(),
    );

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
            messaging: msg_behaviour,
        })
        .map_err(|e| format!("Falha ao configurar comportamento P2P: {e}"))?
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
    let (cmd_tx, mut cmd_rx) = mpsc::channel::<DiscoveryCommand>(64);

    let info_ref = Arc::clone(&local_info);
    let peers_ref = Arc::clone(&peers);
    let db_path_loop = db_path.clone();

    println!("[LIAURA-P2P] Local PeerId: {peer_id_str}");

    struct IncomingTransferState {
        peer_id: String,
        file_name: String,
        dest_path: std::path::PathBuf,
        part_path: std::path::PathBuf,
        file: std::fs::File,
        file_size: u64,
        total_chunks: u32,
        received_chunks: u32,
        expected_sha256: String,
        hasher: sha2::Sha256,
    }

    #[derive(Clone, Serialize)]
    struct FileTransferProgressPayload {
        transfer_id: String,
        peer_id: String,
        file_name: String,
        file_size: u64,
        progress_percent: u32,
        status: String,
        file_path: Option<String>,
    }

    tokio::spawn(async move {
        let mut pending_acks: HashMap<
            OutboundRequestId,
            (String, oneshot::Sender<Result<WireAck, String>>),
        > = HashMap::new();
        let mut incoming_transfers: HashMap<String, IncomingTransferState> = HashMap::new();

        loop {
            tokio::select! {
                        Some(cmd) = cmd_rx.recv() => {
                            match cmd {
                                DiscoveryCommand::Dial(addr) => {
                                    if let Err(e) = swarm.dial(addr.clone()) {
                                        eprintln!("[LIAURA-P2P] Falha ao discar para {addr}: {e}");
                                    }
                                }
                                DiscoveryCommand::SendMessage { target_peer_id, envelope, reply_tx } => {
                                    let msg_id = envelope.message_id.clone();
                                    let req_id = swarm.behaviour_mut().messaging.send_request(&target_peer_id, envelope);
                                    pending_acks.insert(req_id, (msg_id, reply_tx));
                                }
                                DiscoveryCommand::Shutdown => {
                                    println!("[LIAURA-P2P] Encerrando Swarm da conta atual...");
                                    break;
                                }
                                DiscoveryCommand::BroadcastProfile(prof) => {
                                    if let Ok(map) = peers_ref.read() {
                                        for pid_str in map.keys() {
                                            if let Ok(target_pid) = pid_str.parse::<PeerId>() {
                                                let env = WireEnvelope {
                                                    message_id: uuid::Uuid::new_v4().to_string(),
                                                    sender_peer_id: peer_id_str.clone(),
                                                    recipient_peer_id: pid_str.clone(),
                                                    timestamp_ms: now_ms(),
                                                    payload: "profile".to_string(),
                                                    kind: "profile".to_string(),
                                                    profile_name: Some(prof.display_name.clone()),
                                                    profile_message: Some(prof.personal_message.clone()),
                                                    profile_status: Some(prof.status.clone()),
                                                    profile_avatar: prof.avatar_data_url.clone(),
            ..Default::default()
                                                };
                                                let _ = swarm.behaviour_mut().messaging.send_request(&target_pid, env);
                                            }
                                        }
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
                                        swarm.add_peer_address(peer_id, multiaddr.clone());
                                        println!("[LIAURA-MDNS] Descoberto par {pid} em {multiaddr}");
                                        let updated = if let Ok(mut map) = peers_ref.write() {
                                            let entry = map.entry(pid.clone()).or_insert_with(|| DiscoveredPeer {
                                                peer_id: pid.clone(),
                                                short_peer_id: format_short_peer_id(&pid),
                                                display_name: None,
                                                personal_message: None,
                                                status: None,
                                                avatar_data_url: None,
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
                                SwarmEvent::Behaviour(LiAuraDiscoveryBehaviourEvent::Messaging(
                                    request_response::Event::Message { peer, message, .. }
                                )) => {
                                    match message {
                                        request_response::Message::Request { request, channel, .. } => {
                                            if storage::is_peer_blocked(&db_path_loop, &peer.to_string()) {
                                                let ack = WireAck {
                                                    message_id: request.message_id,
                                                    accepted: false,
                                                    received_at_ms: now_ms(),
                                                    reason: Some("Bloqueado".to_string()),
                                                };
                                                let _ = swarm.behaviour_mut().messaging.send_response(channel, ack);
                                                continue;
                                            }
                                            let ack = match validate_incoming_envelope(&peer, &request) {
                                                Ok(()) => {
                                                    if request.kind == "profile" {
                                                        let pid = peer.to_string();
                                                        if let Ok(mut map) = peers_ref.write() {
                                                            if let Some(entry) = map.get_mut(&pid) {
                                                                entry.display_name = request.profile_name.clone();
                                                                entry.personal_message = request.profile_message.clone();
                                                                entry.status = request.profile_status.clone();
                                                                if request.profile_avatar.is_some() {
                                                                    entry.avatar_data_url = request.profile_avatar.clone();
                                                                }
                                                            }
                                                        }
                                                        if let Some(name) = &request.profile_name {
                                                            let _ = storage::update_contact_presence(
                                                                &db_path_loop,
                                                                &pid,
                                                                name,
                                                                request.profile_message.as_deref().unwrap_or(""),
                                                                now_ms(),
                                                            );
                                                        }
                                                        if let Some(avatar) = &request.profile_avatar {
                                                            let _ = storage::update_contact_avatar(&db_path_loop, &pid, avatar);
                                                        }
                                                        if let Some(app_handle) = &app {
                                                            let _ = app_handle.emit("peer-profile-updated", pid);
                                                        }
                                                    } else if request.kind == "friend_request" {
                                                        let pid = peer.to_string();
                                                        let c = crate::storage::ContactRecord {
                                                            peer_id: pid.clone(),
                                                            display_name: request
                                                                .profile_name
                                                                .clone()
                                                                .unwrap_or_else(|| format_short_peer_id(&pid)),
                                                            personal_message: request
                                                                .profile_message
                                                                .clone()
                                                                .unwrap_or_default(),
                                                            avatar_data_url: request.profile_avatar.clone(),
                                                            group_name: "Geral".to_string(),
                                                            relationship_status: "pending_incoming".to_string(),
                                                            fingerprint_verified: false,
                                                            last_seen_ms: now_ms(),
                                                        };
                                                        let _ = storage::upsert_contact(&db_path_loop, &c);
                                                        if let Some(app_handle) = &app {
                                                            let _ = app_handle.emit("contacts://updated", pid);
                                                        }
                                                    } else if request.kind == "friend_accept" {
                                                        let pid = peer.to_string();
                                                        let _ = storage::update_relationship_status(
                                                            &db_path_loop,
                                                            &pid,
                                                            "accepted",
                                                        );
                                                        if let Some(app_handle) = &app {
                                                            let _ = app_handle.emit("contacts://updated", pid);
                                                        }
                                                    } else if request.kind == "file_offer" {
                                                        let pid = peer.to_string();
                                                        if let (Some(tid), Some(raw_name)) = (&request.transfer_id, &request.file_name) {
                                                            if let Ok(clean_name) = crate::file_transfer::sanitize_filename(raw_name) {
                                                                let downloads_dir = db_path_loop
                                                                    .parent()
                                                                    .unwrap_or_else(|| std::path::Path::new("."))
                                                                    .join("downloads");
                                                                let _ = std::fs::create_dir_all(&downloads_dir);
                                                                let mut dest_path = downloads_dir.join(&clean_name);
                                                        let mut suffix = 1u32;
                                                        while dest_path.exists() {
                                                            dest_path = downloads_dir.join(format!("{suffix}_{clean_name}"));
                                                            suffix += 1;
                                                        }
                                                                let part_path = dest_path.with_extension("part");
                                                                if let Ok(file) = std::fs::File::create(&part_path) {
                                                                    let file_size = request.file_size.unwrap_or(0);
                                                                    let total_chunks = request.total_chunks.unwrap_or(1).max(1);
                                                                    incoming_transfers.insert(
                                                                        tid.clone(),
                                                                        IncomingTransferState {
                                                                            peer_id: pid.clone(),
                                                                            file_name: clean_name.clone(),
                                                                            dest_path,
                                                                            part_path,
                                                                            file,
                                                                            file_size,
                                                                            total_chunks,
                                                                            received_chunks: 0,
                                                                            expected_sha256: request.file_sha256.clone().unwrap_or_default(),
                                                                            hasher: <sha2::Sha256 as sha2::Digest>::new(),
                                                                        },
                                                                    );
                                                                    if let Some(app_handle) = &app {
                                                                        let _ = app_handle.emit(
                                                                            "file-transfer-progress",
                                                                            FileTransferProgressPayload {
                                                                                transfer_id: tid.clone(),
                                                                                peer_id: pid,
                                                                                file_name: clean_name,
                                                                                file_size,
                                                                                progress_percent: 0,
                                                                                status: "receiving".to_string(),
                                                                                file_path: None,
                                                                            },
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    } else if request.kind == "file_chunk" {
                                                        if let (Some(tid), Some(b64)) = (&request.transfer_id, &request.chunk_data_base64) {
                                                            if let Some(state) = incoming_transfers.get_mut(tid) {
                                                                if let Ok(bytes) = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, b64) {
                                                                    use std::io::Write;
                                                                    use sha2::Digest;
                                                                    if state.file.write_all(&bytes).is_ok() {
                                                                        state.hasher.update(&bytes);
                                                                        state.received_chunks = state.received_chunks.saturating_add(1);
                                                                        let pct = ((state.received_chunks * 100) / state.total_chunks.max(1)).min(99);
                                                                        if let Some(app_handle) = &app {
                                                                            let _ = app_handle.emit(
                                                                                "file-transfer-progress",
                                                                                FileTransferProgressPayload {
                                                                                    transfer_id: tid.clone(),
                                                                                    peer_id: state.peer_id.clone(),
                                                                                    file_name: state.file_name.clone(),
                                                                                    file_size: state.file_size,
                                                                                    progress_percent: pct,
                                                                                    status: "receiving".to_string(),
                                                                                    file_path: None,
                                                                                },
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    } else if request.kind == "file_complete" {
                                                        if let Some(tid) = &request.transfer_id {
                                                            if let Some(mut state) = incoming_transfers.remove(tid) {
                                                                use std::io::Write;
                                                                use sha2::Digest;
                                                                let _ = state.file.flush();
                                                                drop(state.file);
                                                                let actual_sha = format!("{:x}", state.hasher.finalize());
                                                                let expected = request.file_sha256.as_deref().unwrap_or(&state.expected_sha256);
                                                                if actual_sha == expected && std::fs::rename(&state.part_path, &state.dest_path).is_ok() {
                                                                    let dest_str = state.dest_path.to_string_lossy().to_string();
                                                                    let stored = StoredMessage {
                                                                        message_id: request.message_id.clone(),
                                                                        peer_id: state.peer_id.clone(),
                                                                        direction: "in".to_string(),
                                                                        content: format!("[Arquivo recebido: {}] {}", state.file_name, dest_str),
                                                                        timestamp_ms: request.timestamp_ms,
                                                                        delivered: true,
                                                                        read_at_ms: None,
                                                                    };
                                                                    let _ = storage::save_p2p_message(&db_path_loop, &stored);
                                                                    if let Some(app_handle) = &app {
                                                                        let _ = app_handle.emit(
                                                                            "file-transfer-progress",
                                                                            FileTransferProgressPayload {
                                                                                transfer_id: tid.clone(),
                                                                                peer_id: state.peer_id.clone(),
                                                                                file_name: state.file_name.clone(),
                                                                                file_size: state.file_size,
                                                                                progress_percent: 100,
                                                                                status: "completed".to_string(),
                                                                                file_path: Some(dest_str),
                                                                            },
                                                                        );
                                                                        let _ = app_handle.emit("p2p://message-received", stored);
                                                                    }
                                                                } else {
                                                                    let _ = std::fs::remove_file(&state.part_path);
                                                                    if let Some(app_handle) = &app {
                                                                        let _ = app_handle.emit(
                                                                            "file-transfer-progress",
                                                                            FileTransferProgressPayload {
                                                                                transfer_id: tid.clone(),
                                                                                peer_id: state.peer_id,
                                                                                file_name: state.file_name,
                                                                                file_size: state.file_size,
                                                                                progress_percent: 0,
                                                                                status: "error".to_string(),
                                                                                file_path: None,
                                                                            },
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        let pid = peer.to_string();
                                                        let stored = StoredMessage {
                                                            message_id: request.message_id.clone(),
                                                            peer_id: pid.clone(),
                                                            direction: "in".to_string(),
                                                            content: request.payload.clone(),
                                                            timestamp_ms: request.timestamp_ms,
                                                            delivered: true,
                                                            read_at_ms: None,
                                                        };
                                                        let _ = storage::save_p2p_message(&db_path_loop, &stored);
                                                    if let Some(avatar) = &request.profile_avatar {
                                                        let _ = storage::update_contact_avatar(
                                                            &db_path_loop,
                                                            &pid,
                                                            avatar,
                                                        );
                                                        if let Some(app_handle) = &app {
                                                            let _ = app_handle.emit("contacts://updated", pid.clone());
                                                        }
                                                    }
                                                        if let Some(app_handle) = &app {
                                                            let _ = crate::window_manager::open_or_focus_secondary_window(
                                                                app_handle,
                                                                &pid,
                                                                &format!("LiAura — {}", format_short_peer_id(&pid)),
                                                            );
                                                            if request.kind == "nudge" {
                                                                if let Some(win) = tauri::Manager::get_webview_window(app_handle, &format!("chat-{pid}")) {
                                                                    let _ = win.unminimize();
                                                                    let _ = win.set_focus();
                                                                    if let Ok(pos) = win.outer_position() {
                                                                        let win_clone = win.clone();
                                                                        std::thread::spawn(move || {
                                                                            for dx in [-14, 14, -10, 10, -6, 6, 0] {
                                                                                let _ = win_clone.set_position(tauri::Position::Physical(
                                                                                    tauri::PhysicalPosition::new(pos.x + dx, pos.y),
                                                                                ));
                                                                                std::thread::sleep(std::time::Duration::from_millis(55));
                                                                            }
                                                                        });
                                                                    }
                                                                }
                                                                let _ = app_handle.emit("p2p://nudge-received", pid);
                                                            } else {
                                                                let _ = app_handle.emit("p2p://message-received", stored);
                                                            }
                                                        }
                                                    }
                                                    WireAck {
                                                        message_id: request.message_id,
                                                        accepted: true,
                                                        received_at_ms: now_ms(),
                                                        reason: None,
                                                    }
                                                }
                                                Err(reason) => {
                                                    eprintln!("[LIAURA-P2P] Envelope rejeitado de {peer}: {reason}");
                                                    WireAck {
                                                        message_id: request.message_id,
                                                        accepted: false,
                                                        received_at_ms: now_ms(),
                                                        reason: Some(reason),
                                                    }
                                                }
                                            };
                                            let _ = swarm.behaviour_mut().messaging.send_response(channel, ack);
                                        }
                                        request_response::Message::Response { request_id, response } => {
                                            if response.accepted {
                                                let _ = storage::mark_p2p_message_delivered(&db_path_loop, &response.message_id);
                                                if let Some(app_handle) = &app {
                                                    let _ = app_handle.emit("p2p://message-delivered", response.clone());
                                                }
                                            }
                                            if let Some((_, tx)) = pending_acks.remove(&request_id) {
                                                let _ = tx.send(Ok(response));
                                            }
                                        }
                                    }
                                }
                                SwarmEvent::Behaviour(LiAuraDiscoveryBehaviourEvent::Messaging(
                                    request_response::Event::OutboundFailure { request_id, error, .. }
                                )) => {
                                    let err_msg = format!("Falha no envio P2P: {error:?}");
                                    if let Some((msg_id, tx)) = pending_acks.remove(&request_id) {
                                        if let Some(app_handle) = &app {
                                            let _ = app_handle.emit("p2p://message-failed", msg_id);
                                        }
                                        let _ = tx.send(Err(err_msg));
                                    }
                                }
                                SwarmEvent::ConnectionEstablished { peer_id, endpoint, .. } => {
                                    let pid = peer_id.to_string();
                                    let remote_addr = endpoint.get_remote_address().clone();
                                    swarm.add_peer_address(peer_id, remote_addr.clone());
                                    let addr_str = remote_addr.to_string();
                                    println!("[LIAURA-P2P] Conexão Noise estabelecida com {pid} ({addr_str})");
                                    if let Ok(prof) = storage::get_local_profile(&db_path_loop) {
                                        let env = WireEnvelope {
                                            message_id: uuid::Uuid::new_v4().to_string(),
                                            sender_peer_id: peer_id_str.clone(),
                                            recipient_peer_id: pid.clone(),
                                            timestamp_ms: now_ms(),
                                            payload: "profile".to_string(),
                                            kind: "profile".to_string(),
                                            profile_name: Some(prof.display_name),
                                            profile_message: Some(prof.personal_message),
                                            profile_status: Some(prof.status),
                                            profile_avatar: prof.avatar_data_url,
            ..Default::default()
                                        };
                                        let _ = swarm.behaviour_mut().messaging.send_request(&peer_id, env);
                                    }
                                    let updated = if let Ok(mut map) = peers_ref.write() {
                                        let entry = map.entry(pid.clone()).or_insert_with(|| DiscoveredPeer {
                                            peer_id: pid.clone(),
                                            short_peer_id: format_short_peer_id(&pid),
                                            display_name: None,
                                            personal_message: None,
                                            status: None,
                                            avatar_data_url: None,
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
                                SwarmEvent::ConnectionClosed { peer_id, num_established: 0, .. } => {
                                let pid = peer_id.to_string();
                                if let Ok(mut map) = peers_ref.write() {
                                    map.remove(&pid);
                                }
                                if let Some(app_handle) = &app {
                                    let _ = app_handle.emit("lan://peer-expired", pid.clone());
                                    let _ = app_handle.emit("contacts://updated", pid);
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
        db_path,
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

    #[test]
    fn computes_exponential_backoff_and_filters_virtual_ifaces() {
        assert_eq!(compute_reconnect_backoff_ms(0), 1000);
        assert_eq!(compute_reconnect_backoff_ms(3), 8000);
        assert_eq!(compute_reconnect_backoff_ms(10), 60_000);
        assert!(is_virtual_interface_name("docker0"));
        assert!(is_virtual_interface_name("veth123ab"));
        assert!(!is_virtual_interface_name("eth0"));
        assert!(!is_virtual_interface_name("wlan0"));
    }

    #[tokio::test]
    async fn bidirectional_p2p_message_and_ack_over_noise() {
        let temp_dir = std::env::temp_dir().join(format!("liaura_p2p_e2e_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        let db_a = temp_dir.join("node_a").join("node_a.db");
        let db_b = temp_dir.join("node_b").join("node_b.db");

        let state_a = start_discovery_engine(None, db_a.clone()).expect("Nó A deve iniciar");
        let state_b = start_discovery_engine(None, db_b.clone()).expect("Nó B deve iniciar");

        tokio::time::sleep(std::time::Duration::from_millis(300)).await;

        let info_a = state_a.local_info.read().unwrap().clone();
        let info_b = state_b.local_info.read().unwrap().clone();
        let port_b = info_b.listening_port.expect("Porta B deve estar ativa");

        let addr_b: Multiaddr = format!("/ip4/127.0.0.1/tcp/{port_b}").parse().unwrap();
        state_a
            .cmd_tx
            .send(DiscoveryCommand::Dial(addr_b))
            .await
            .unwrap();

        tokio::time::sleep(std::time::Duration::from_millis(300)).await;

        let peer_b: PeerId = info_b.peer_id.parse().unwrap();
        let (tx, rx) = oneshot::channel();
        let env = WireEnvelope {
            message_id: "e2e-msg-1".to_string(),
            sender_peer_id: info_a.peer_id.clone(),
            recipient_peer_id: info_b.peer_id.clone(),
            timestamp_ms: now_ms(),
            payload: "Olá Nó B via Noise!".to_string(),
            kind: "chat".to_string(),
            profile_name: None,
            profile_message: None,
            profile_status: None,
            profile_avatar: None,
            ..Default::default()
        };
        state_a
            .cmd_tx
            .send(DiscoveryCommand::SendMessage {
                target_peer_id: peer_b,
                envelope: env,
                reply_tx: tx,
            })
            .await
            .unwrap();

        let ack = rx.await.unwrap().expect("Deve receber WireAck do Nó B");
        assert!(ack.accepted);
        assert_eq!(ack.message_id, "e2e-msg-1");

        let stored_b = storage::list_p2p_messages(&db_b, &info_a.peer_id).unwrap();
        assert_eq!(stored_b.len(), 1);
        assert_eq!(stored_b[0].content, "Olá Nó B via Noise!");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[tokio::test]
    async fn e2e_syncs_avatar_into_contacts_on_connection() {
        let temp_dir =
            std::env::temp_dir().join(format!("liaura_avatar_e2e_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        let db_a = temp_dir.join("node_a").join("node_a.db");
        let db_b = temp_dir.join("node_b").join("node_b.db");

        let state_a = start_discovery_engine(None, db_a.clone()).expect("Nó A deve iniciar");
        let state_b = start_discovery_engine(None, db_b.clone()).expect("Nó B deve iniciar");
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;

        let info_b = state_b.local_info.read().unwrap().clone();
        let avatar_b = "data:image/jpeg;base64,/9j/4AAQSkZJRg==".to_string();
        storage::update_local_profile(
            &db_b,
            &storage::LocalProfile {
                display_name: "LIA".to_string(),
                personal_message: "Online".to_string(),
                status: "online".to_string(),
                avatar_data_url: Some(avatar_b.clone()),
                email: None,
                email_verified: false,
                updated_at_ms: now_ms(),
            },
        )
        .unwrap();

        storage::upsert_contact(
            &db_a,
            &storage::ContactRecord {
                peer_id: info_b.peer_id.clone(),
                display_name: "LIA".to_string(),
                personal_message: String::new(),
                avatar_data_url: None,
                group_name: "Geral".to_string(),
                relationship_status: "accepted".to_string(),
                fingerprint_verified: false,
                last_seen_ms: 0,
            },
        )
        .unwrap();

        let port_b = info_b.listening_port.expect("Porta B ativa");
        let addr_b: Multiaddr = format!("/ip4/127.0.0.1/tcp/{port_b}").parse().unwrap();
        state_a
            .cmd_tx
            .send(DiscoveryCommand::Dial(addr_b))
            .await
            .unwrap();

        tokio::time::sleep(std::time::Duration::from_millis(500)).await;

        let contacts_a = storage::list_contacts(&db_a).unwrap();
        let found = contacts_a
            .iter()
            .find(|c| c.peer_id == info_b.peer_id)
            .expect("Contato B deve existir em A");
        assert_eq!(found.avatar_data_url.as_deref(), Some(avatar_b.as_str()));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[tokio::test]
    async fn e2e_chunked_file_transfer_reconstructs_with_matching_sha256() {
        use base64::Engine;
        use sha2::Digest;

        let temp_dir =
            std::env::temp_dir().join(format!("liaura-file-e2e-{}", uuid::Uuid::new_v4()));
        let dir_a = temp_dir.join("node_a");
        let dir_b = temp_dir.join("node_b");
        std::fs::create_dir_all(&dir_a).unwrap();
        std::fs::create_dir_all(&dir_b).unwrap();
        let db_a = dir_a.join("liaura.db");
        let db_b = dir_b.join("liaura.db");
        storage::init_database(&db_a).unwrap();
        storage::init_database(&db_b).unwrap();

        let state_a = start_discovery_engine(None, db_a).unwrap();
        let state_b = start_discovery_engine(None, db_b.clone()).unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;

        let info_a = state_a.local_info.read().unwrap().clone();
        let info_b = state_b.local_info.read().unwrap().clone();
        let peer_b: PeerId = info_b.peer_id.parse().unwrap();
        let port_b = info_b.listening_port.expect("Porta B ativa");
        let addr_b: Multiaddr = format!("/ip4/127.0.0.1/tcp/{port_b}").parse().unwrap();
        state_a
            .cmd_tx
            .send(DiscoveryCommand::Dial(addr_b))
            .await
            .unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;

        let payload_bytes: Vec<u8> = (0..(200 * 1024)).map(|i| (i % 251) as u8).collect();
        let expected_sha = format!("{:x}", sha2::Sha256::digest(&payload_bytes));
        let tid = uuid::Uuid::new_v4().to_string();
        let chunks: Vec<&[u8]> = payload_bytes.chunks(128 * 1024).collect();
        let total_chunks = chunks.len() as u32;

        let send = |env: WireEnvelope| async {
            let (tx, rx) = oneshot::channel();
            state_a
                .cmd_tx
                .send(DiscoveryCommand::SendMessage {
                    target_peer_id: peer_b,
                    envelope: env,
                    reply_tx: tx,
                })
                .await
                .unwrap();
            let ack = rx.await.unwrap().unwrap();
            assert!(ack.accepted);
        };

        send(WireEnvelope {
            message_id: uuid::Uuid::new_v4().to_string(),
            sender_peer_id: info_a.peer_id.clone(),
            recipient_peer_id: info_b.peer_id.clone(),
            timestamp_ms: now_ms(),
            payload: "[Enviando arquivo: teste_hd.bin]".to_string(),
            kind: "file_offer".to_string(),
            transfer_id: Some(tid.clone()),
            file_name: Some("teste_hd.bin".to_string()),
            file_size: Some(payload_bytes.len() as u64),
            total_chunks: Some(total_chunks),
            file_sha256: Some(expected_sha.clone()),
            ..Default::default()
        })
        .await;

        for (idx, chunk) in chunks.iter().enumerate() {
            let b64 = base64::engine::general_purpose::STANDARD.encode(chunk);
            send(WireEnvelope {
                message_id: uuid::Uuid::new_v4().to_string(),
                sender_peer_id: info_a.peer_id.clone(),
                recipient_peer_id: info_b.peer_id.clone(),
                timestamp_ms: now_ms(),
                payload: format!("chunk:{idx}"),
                kind: "file_chunk".to_string(),
                transfer_id: Some(tid.clone()),
                total_chunks: Some(total_chunks),
                chunk_index: Some(idx as u32),
                chunk_data_base64: Some(b64),
                ..Default::default()
            })
            .await;
        }

        send(WireEnvelope {
            message_id: uuid::Uuid::new_v4().to_string(),
            sender_peer_id: info_a.peer_id.clone(),
            recipient_peer_id: info_b.peer_id.clone(),
            timestamp_ms: now_ms(),
            payload: "[Arquivo enviado: teste_hd.bin]".to_string(),
            kind: "file_complete".to_string(),
            transfer_id: Some(tid),
            file_sha256: Some(expected_sha.clone()),
            ..Default::default()
        })
        .await;

        let downloaded = dir_b.join("downloads").join("teste_hd.bin");
        assert!(downloaded.exists(), "Arquivo reconstruído deve existir");
        let actual_bytes = std::fs::read(&downloaded).unwrap();
        let actual_sha = format!("{:x}", sha2::Sha256::digest(&actual_bytes));
        assert_eq!(actual_sha, expected_sha);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
