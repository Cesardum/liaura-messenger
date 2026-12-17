pub mod accounts;
pub mod backup;
pub mod contacts;
pub mod discovery;
pub mod enterprise;
pub mod enterprise_server;
pub mod events;
pub mod file_transfer;
pub mod identity;
pub mod licensing;
pub mod messaging;
pub mod p2p;
pub mod presence;
pub mod rtc;
#[cfg(test)]
mod security_audit_tests;
pub mod storage;
pub mod tray;
pub mod updater;
pub mod window_manager;

use discovery::{DiscoveredPeer, DiscoveryCommand, DiscoveryState, LocalNodeInfo};
use enterprise::{ContactOrgAssignment, Department, Organization};
use libp2p::PeerId;
use p2p::{now_ms, WireAck, WireEnvelope, MAX_PAYLOAD_BYTES};
use serde::Serialize;
use std::sync::Mutex;
use storage::{ChatGroup, ContactRecord, GroupMessage, LocalProfile, StoredMessage, UiPreferences};

pub struct SessionState {
    pub discovery: Mutex<Option<DiscoveryState>>,
}

fn active_discovery(session: &State<'_, SessionState>) -> Result<DiscoveryState, String> {
    session
        .discovery
        .lock()
        .map_err(|_| "Sessão indisponível".to_string())?
        .clone()
        .ok_or_else(|| "Nenhuma conta autenticada.".to_string())
}

fn start_account_session(
    app: &AppHandle,
    session: &State<'_, SessionState>,
    acc_dir: &std::path::Path,
) -> Result<(), String> {
    let _ = std::fs::create_dir_all(acc_dir);
    storage::acquire_session_lock(acc_dir)?;

    let prev = session
        .discovery
        .lock()
        .map_err(|_| "Sessão indisponível".to_string())?
        .take();
    if let Some(old) = prev {
        let _ = old.cmd_tx.try_send(DiscoveryCommand::Shutdown);
    }

    let db_path = acc_dir.join("liaura.db");
    let handle = app.clone();
    let new_state = tauri::async_runtime::block_on(async move {
        discovery::start_discovery_engine(Some(handle), db_path)
    })?;

    let mut guard = session
        .discovery
        .lock()
        .map_err(|_| "Sessão indisponível".to_string())?;
    *guard = Some(new_state);
    Ok(())
}
use tauri::{AppHandle, Manager, State};
use tokio::sync::oneshot;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct AppStatus {
    pub app_name: String,
    pub version: String,
    pub sqlite_schema_version: String,
    pub open_windows: Vec<String>,
}

#[tauri::command]
fn get_app_status(app: AppHandle) -> Result<AppStatus, String> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Falha ao resolver app_data_dir: {e}"))?;
    let db_path = data_dir.join("liaura.db");
    let schema_version = storage::init_database(&db_path)?;

    Ok(AppStatus {
        app_name: "LiAura Messenger".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        sqlite_schema_version: schema_version,
        open_windows: window_manager::list_open_windows(&app),
    })
}

// WebView2 window creation on Windows must not run in a synchronous IPC handler.
#[tauri::command]
async fn open_secondary_window(
    app: AppHandle,
    window_id: String,
    title: String,
) -> Result<window_manager::WindowOpenResult, String> {
    window_manager::open_or_focus_secondary_window(&app, &window_id, &title)
}

#[tauri::command]
fn get_open_windows(app: AppHandle) -> Vec<String> {
    window_manager::list_open_windows(&app)
}

#[tauri::command]
fn get_local_node_info(session: State<'_, SessionState>) -> Result<LocalNodeInfo, String> {
    let state = active_discovery(&session)?;
    state
        .local_info
        .read()
        .map(|g| g.clone())
        .map_err(|_| "Falha ao ler estado do nó local".to_string())
}

#[tauri::command]
fn get_discovered_peers(session: State<'_, SessionState>) -> Result<Vec<DiscoveredPeer>, String> {
    let state = active_discovery(&session)?;
    let guard = state
        .peers
        .read()
        .map_err(|_| "Falha ao ler lista de pares".to_string())?;
    let mut list: Vec<DiscoveredPeer> = guard.values().cloned().collect();
    list.sort_by(|a, b| a.peer_id.cmp(&b.peer_id));
    Ok(list)
}

#[tauri::command]
async fn add_manual_peer(
    session: State<'_, SessionState>,
    address: String,
) -> Result<String, String> {
    let state = active_discovery(&session)?;
    let multiaddr = discovery::parse_manual_address(&address)?;
    let addr_str = multiaddr.to_string();
    state
        .cmd_tx
        .send(DiscoveryCommand::Dial(multiaddr))
        .await
        .map_err(|_| "Motor de descoberta indisponível".to_string())?;
    Ok(addr_str)
}

#[tauri::command]
async fn send_p2p_message(
    session: State<'_, SessionState>,
    target_peer_id: String,
    content: String,
) -> Result<WireAck, String> {
    let state = active_discovery(&session)?;
    let trimmed = content.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_PAYLOAD_BYTES {
        return Err("Mensagem vazia ou acima do limite permitido.".to_string());
    }
    let peer_id: PeerId = target_peer_id
        .trim()
        .parse()
        .map_err(|_| "PeerId de destino inválido.".to_string())?;

    let sender_peer_id = state
        .local_info
        .read()
        .map(|g| g.peer_id.clone())
        .map_err(|_| "Falha ao ler PeerId local".to_string())?;

    let prof = storage::get_local_profile(&state.db_path).ok();
    let message_id = Uuid::new_v4().to_string();
    let ts = now_ms();
    let envelope = WireEnvelope {
        message_id: message_id.clone(),
        sender_peer_id,
        recipient_peer_id: target_peer_id.clone(),
        timestamp_ms: ts,
        payload: trimmed.to_string(),
        kind: "chat".to_string(),
        profile_name: prof.as_ref().map(|p| p.display_name.clone()),
        profile_message: prof.as_ref().map(|p| p.personal_message.clone()),
        profile_status: prof.as_ref().map(|p| p.status.clone()),
        profile_avatar: prof.and_then(|p| p.avatar_data_url),
        ..Default::default()
    };

    let stored = StoredMessage {
        message_id,
        peer_id: target_peer_id,
        direction: "out".to_string(),
        content: trimmed.to_string(),
        timestamp_ms: ts,
        delivered: false,
        read_at_ms: None,
    };
    storage::save_p2p_message(&state.db_path, &stored)?;

    let (reply_tx, reply_rx) = oneshot::channel();
    state
        .cmd_tx
        .send(DiscoveryCommand::SendMessage {
            target_peer_id: peer_id,
            envelope,
            reply_tx,
        })
        .await
        .map_err(|_| "Motor P2P indisponível".to_string())?;

    reply_rx
        .await
        .map_err(|_| "Canal de confirmação encerrado".to_string())?
}

#[tauri::command]
async fn send_p2p_nudge(
    session: State<'_, SessionState>,
    target_peer_id: String,
) -> Result<WireAck, String> {
    let state = active_discovery(&session)?;
    let peer_id: PeerId = target_peer_id
        .trim()
        .parse()
        .map_err(|_| "PeerId de destino inválido.".to_string())?;
    let sender_peer_id = state
        .local_info
        .read()
        .map(|g| g.peer_id.clone())
        .map_err(|_| "Falha ao ler PeerId local".to_string())?;
    let envelope = WireEnvelope {
        message_id: Uuid::new_v4().to_string(),
        sender_peer_id,
        recipient_peer_id: target_peer_id,
        timestamp_ms: now_ms(),
        payload: "⚡ Chamou sua atenção!".to_string(),
        kind: "nudge".to_string(),
        profile_name: None,
        profile_message: None,
        profile_status: None,
        profile_avatar: None,
        ..Default::default()
    };
    let (reply_tx, reply_rx) = oneshot::channel();
    state
        .cmd_tx
        .send(DiscoveryCommand::SendMessage {
            target_peer_id: peer_id,
            envelope,
            reply_tx,
        })
        .await
        .map_err(|_| "Motor P2P indisponível".to_string())?;
    reply_rx
        .await
        .map_err(|_| "Canal de confirmação encerrado".to_string())?
}

#[tauri::command]
fn get_p2p_messages(
    session: State<'_, SessionState>,
    peer_id: String,
) -> Result<Vec<StoredMessage>, String> {
    let state = active_discovery(&session)?;
    storage::list_p2p_messages(&state.db_path, peer_id.trim())
}

#[tauri::command]
fn mark_messages_read(
    app: AppHandle,
    session: State<'_, SessionState>,
    peer_id: String,
) -> Result<(), String> {
    let state = active_discovery(&session)?;
    let ts = now_ms();
    storage::mark_p2p_messages_read(&state.db_path, peer_id.trim(), ts)?;
    let _ = tauri::Emitter::emit(&app, "p2p://messages-read", peer_id.trim());
    Ok(())
}

#[tauri::command]
fn get_local_profile(session: State<'_, SessionState>) -> Result<LocalProfile, String> {
    let state = active_discovery(&session)?;
    storage::get_local_profile(&state.db_path)
}

#[tauri::command]
fn update_local_profile(
    session: State<'_, SessionState>,
    display_name: String,
    personal_message: String,
    status: String,
    avatar_data_url: Option<String>,
    email: Option<String>,
) -> Result<LocalProfile, String> {
    let state = active_discovery(&session)?;
    identity::validate_avatar_data_url(&avatar_data_url)?;
    let profile = LocalProfile {
        display_name: if display_name.trim().is_empty() {
            "Usuário LiAura".to_string()
        } else {
            display_name.trim().to_string()
        },
        personal_message: personal_message.trim().to_string(),
        status: status.trim().to_string(),
        avatar_data_url,
        email: email
            .map(|e| e.trim().to_string())
            .filter(|e| !e.is_empty()),
        email_verified: false,
        updated_at_ms: now_ms(),
    };
    storage::update_local_profile(&state.db_path, &profile)?;
    let _ = state
        .cmd_tx
        .try_send(DiscoveryCommand::BroadcastProfile(profile.clone()));
    Ok(profile)
}

#[tauri::command]
fn get_invite_code(session: State<'_, SessionState>) -> Result<String, String> {
    let state = active_discovery(&session)?;
    let guard = state
        .local_info
        .read()
        .map_err(|_| "Falha ao ler nó local".to_string())?;
    let peer_id: PeerId = guard
        .peer_id
        .parse()
        .map_err(|_| "PeerId inválido".to_string())?;
    let hint = guard.listening_port.map(|p| format!("127.0.0.1:{p}"));
    Ok(identity::build_invite_code(&peer_id, hint.as_deref()))
}

#[tauri::command]
fn get_ui_preferences(session: State<'_, SessionState>) -> Result<UiPreferences, String> {
    let state = active_discovery(&session)?;
    storage::get_ui_preferences(&state.db_path)
}

#[tauri::command]
fn update_ui_preferences(
    app: AppHandle,
    session: State<'_, SessionState>,
    preferences: UiPreferences,
) -> Result<UiPreferences, String> {
    let state = active_discovery(&session)?;
    storage::update_ui_preferences(&state.db_path, &preferences)?;
    let _ = tauri::Emitter::emit(&app, "ui://preferences-updated", &preferences);
    Ok(preferences)
}

#[tauri::command]
fn list_contacts(session: State<'_, SessionState>) -> Result<Vec<ContactRecord>, String> {
    let state = active_discovery(&session)?;
    storage::list_contacts(&state.db_path)
}

#[tauri::command]
async fn send_friend_request(
    session: State<'_, SessionState>,
    peer_id: String,
    display_name: String,
) -> Result<(), String> {
    let state = active_discovery(&session)?;
    let target_pid: PeerId = peer_id
        .trim()
        .parse()
        .map_err(|_| "PeerId inválido.".to_string())?;
    let contact = ContactRecord {
        peer_id: peer_id.trim().to_string(),
        display_name: if display_name.trim().is_empty() {
            discovery::format_short_peer_id(peer_id.trim())
        } else {
            display_name.trim().to_string()
        },
        personal_message: String::new(),
        avatar_data_url: None,
        group_name: "Geral".to_string(),
        relationship_status: "pending_outgoing".to_string(),
        fingerprint_verified: false,
        last_seen_ms: now_ms(),
    };
    storage::upsert_contact(&state.db_path, &contact)?;

    let local_pid = state
        .local_info
        .read()
        .map(|g| g.peer_id.clone())
        .unwrap_or_default();
    let prof = storage::get_local_profile(&state.db_path).ok();
    let env = WireEnvelope {
        message_id: Uuid::new_v4().to_string(),
        sender_peer_id: local_pid,
        recipient_peer_id: peer_id.trim().to_string(),
        timestamp_ms: now_ms(),
        payload: "friend_request".to_string(),
        kind: "friend_request".to_string(),
        profile_name: prof.as_ref().map(|p| p.display_name.clone()),
        profile_message: prof.as_ref().map(|p| p.personal_message.clone()),
        profile_status: prof.as_ref().map(|p| p.status.clone()),
        profile_avatar: prof.and_then(|p| p.avatar_data_url),
        ..Default::default()
    };
    let (tx, _rx) = oneshot::channel();
    let _ = state
        .cmd_tx
        .send(DiscoveryCommand::SendMessage {
            target_peer_id: target_pid,
            envelope: env,
            reply_tx: tx,
        })
        .await;
    Ok(())
}

#[tauri::command]
async fn respond_friend_request(
    app: AppHandle,
    session: State<'_, SessionState>,
    peer_id: String,
    accept: bool,
) -> Result<(), String> {
    let state = active_discovery(&session)?;
    let status = if accept { "accepted" } else { "rejected" };
    storage::update_relationship_status(&state.db_path, peer_id.trim(), status)?;
    let _ = tauri::Emitter::emit(&app, "contacts://updated", peer_id.trim());
    if accept {
        if let Ok(target_pid) = peer_id.trim().parse::<PeerId>() {
            let local_pid = state
                .local_info
                .read()
                .map(|g| g.peer_id.clone())
                .unwrap_or_default();
            let env = WireEnvelope {
                message_id: Uuid::new_v4().to_string(),
                sender_peer_id: local_pid,
                recipient_peer_id: peer_id.trim().to_string(),
                timestamp_ms: now_ms(),
                payload: "friend_accept".to_string(),
                kind: "friend_accept".to_string(),
                profile_name: None,
                profile_message: None,
                profile_status: None,
                profile_avatar: None,
                ..Default::default()
            };
            let (tx, _rx) = oneshot::channel();
            let _ = state
                .cmd_tx
                .send(DiscoveryCommand::SendMessage {
                    target_peer_id: target_pid,
                    envelope: env,
                    reply_tx: tx,
                })
                .await;
        }
    }
    Ok(())
}

#[tauri::command]
fn block_contact(session: State<'_, SessionState>, peer_id: String) -> Result<(), String> {
    let state = active_discovery(&session)?;
    storage::update_relationship_status(&state.db_path, peer_id.trim(), "blocked")
}

#[tauri::command]
fn unblock_contact(session: State<'_, SessionState>, peer_id: String) -> Result<(), String> {
    let state = active_discovery(&session)?;
    storage::update_relationship_status(&state.db_path, peer_id.trim(), "accepted")
}

#[tauri::command]
fn update_contact_group(
    session: State<'_, SessionState>,
    peer_id: String,
    group_name: String,
) -> Result<(), String> {
    let state = active_discovery(&session)?;
    storage::update_contact_group(&state.db_path, peer_id.trim(), &group_name)
}

#[tauri::command]
fn create_chat_group(
    session: State<'_, SessionState>,
    title: String,
    member_peer_ids: Vec<String>,
) -> Result<ChatGroup, String> {
    let state = active_discovery(&session)?;
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err("Título do grupo não pode ser vazio.".to_string());
    }
    let local_peer_id = state
        .local_info
        .read()
        .map(|g| g.peer_id.clone())
        .map_err(|_| "Falha ao ler PeerId local".to_string())?;
    let now = now_ms();
    let group = ChatGroup {
        group_id: Uuid::new_v4().to_string(),
        title: trimmed.to_string(),
        created_by_peer_id: local_peer_id.clone(),
        created_at_ms: now,
    };
    storage::create_chat_group(&state.db_path, &group)?;
    storage::add_group_member(
        &state.db_path,
        &group.group_id,
        &local_peer_id,
        "admin",
        now,
    )?;
    for pid in member_peer_ids {
        let _ =
            storage::add_group_member(&state.db_path, &group.group_id, pid.trim(), "member", now);
    }
    Ok(group)
}

#[tauri::command]
fn list_chat_groups(session: State<'_, SessionState>) -> Result<Vec<ChatGroup>, String> {
    let state = active_discovery(&session)?;
    storage::list_chat_groups(&state.db_path)
}

#[tauri::command]
fn add_group_member(
    session: State<'_, SessionState>,
    group_id: String,
    peer_id: String,
) -> Result<(), String> {
    let state = active_discovery(&session)?;
    storage::add_group_member(
        &state.db_path,
        group_id.trim(),
        peer_id.trim(),
        "member",
        now_ms(),
    )
}

#[tauri::command]
fn send_group_message(
    session: State<'_, SessionState>,
    group_id: String,
    content: String,
) -> Result<GroupMessage, String> {
    let state = active_discovery(&session)?;
    let trimmed = content.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_PAYLOAD_BYTES {
        return Err("Mensagem de grupo vazia ou acima do limite.".to_string());
    }
    let local_peer_id = state
        .local_info
        .read()
        .map(|g| g.peer_id.clone())
        .map_err(|_| "Falha ao ler PeerId local".to_string())?;
    let profile = storage::get_local_profile(&state.db_path)?;
    let msg = GroupMessage {
        message_id: Uuid::new_v4().to_string(),
        group_id: group_id.trim().to_string(),
        sender_peer_id: local_peer_id,
        sender_name: profile.display_name,
        content: trimmed.to_string(),
        timestamp_ms: now_ms(),
        delivery_status: "sent".to_string(),
    };
    storage::save_group_message(&state.db_path, &msg)?;
    Ok(msg)
}

#[tauri::command]
fn get_group_messages(
    session: State<'_, SessionState>,
    group_id: String,
) -> Result<Vec<GroupMessage>, String> {
    let state = active_discovery(&session)?;
    storage::list_group_messages(&state.db_path, group_id.trim())
}

#[tauri::command]
fn search_messages(
    session: State<'_, SessionState>,
    query: String,
    peer_id: Option<String>,
) -> Result<Vec<StoredMessage>, String> {
    let state = active_discovery(&session)?;
    storage::search_p2p_messages(&state.db_path, &query, peer_id.as_deref())
}

#[tauri::command]
fn upsert_organization(
    session: State<'_, SessionState>,
    name: String,
    tax_id: Option<String>,
    mode: String,
) -> Result<Organization, String> {
    let state = active_discovery(&session)?;
    let org = Organization {
        org_id: Uuid::new_v4().to_string(),
        name,
        tax_id,
        mode,
        created_at_ms: now_ms(),
    };
    enterprise::upsert_organization(&state.db_path, &org)?;
    Ok(org)
}

#[tauri::command]
fn get_organization(session: State<'_, SessionState>) -> Result<Option<Organization>, String> {
    let state = active_discovery(&session)?;
    enterprise::get_organization(&state.db_path)
}

#[tauri::command]
fn create_department(
    session: State<'_, SessionState>,
    org_id: String,
    name: String,
    description: String,
    sort_order: i32,
) -> Result<Department, String> {
    let state = active_discovery(&session)?;
    let dept = Department {
        dept_id: Uuid::new_v4().to_string(),
        org_id,
        name,
        description,
        sort_order,
    };
    enterprise::create_department(&state.db_path, &dept)?;
    Ok(dept)
}

#[tauri::command]
fn list_departments(
    session: State<'_, SessionState>,
    org_id: String,
) -> Result<Vec<Department>, String> {
    let state = active_discovery(&session)?;
    enterprise::list_departments(&state.db_path, &org_id)
}

#[tauri::command]
fn assign_contact_department(
    session: State<'_, SessionState>,
    assignment: ContactOrgAssignment,
) -> Result<(), String> {
    let state = active_discovery(&session)?;
    enterprise::assign_contact_department(&state.db_path, &assignment)
}

#[tauri::command]
fn get_license_status() -> licensing::LicenseStatus {
    licensing::LicenseStatus::default()
}

#[tauri::command]
fn activate_business_license(
    certificate: licensing::LiAuraLicenseCertificate,
) -> Result<licensing::LicenseStatus, String> {
    licensing::verify_license_certificate(&certificate, now_ms())
}

#[tauri::command]
fn start_business_trial() -> licensing::LicenseStatus {
    licensing::start_trial_status(now_ms())
}

#[tauri::command]
fn list_local_accounts(app: AppHandle) -> Result<Vec<accounts::LocalAccountSummary>, String> {
    let base_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Falha ao resolver app_data_dir: {e}"))?;
    accounts::list_local_accounts(&base_dir)
}

#[tauri::command]
fn register_local_account(
    app: AppHandle,
    session: State<'_, SessionState>,
    username: String,
    display_name: String,
    password: String,
) -> Result<accounts::LocalAccountSummary, String> {
    let base_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Falha ao resolver app_data_dir: {e}"))?;
    let summary =
        accounts::register_local_account(&base_dir, &username, &display_name, &password, now_ms())?;
    let acc_dir = accounts::account_data_dir(&base_dir, &summary.account_id);
    let acc_db = acc_dir.join("liaura.db");
    let _ = storage::init_database(&acc_db)?;
    let _ = storage::update_local_profile(
        &acc_db,
        &LocalProfile {
            display_name: summary.display_name.clone(),
            personal_message: String::new(),
            status: "online".to_string(),
            avatar_data_url: None,
            email: None,
            email_verified: false,
            updated_at_ms: now_ms(),
        },
    );
    start_account_session(&app, &session, &acc_dir)?;
    Ok(summary)
}

#[tauri::command]
fn clear_conversation_history(
    session: State<'_, SessionState>,
    peer_id: String,
) -> Result<usize, String> {
    let db_path = {
        let disc = session
            .discovery
            .lock()
            .map_err(|_| "Falha ao acessar sessão.".to_string())?;
        disc.as_ref()
            .ok_or_else(|| "Nenhuma conta logada.".to_string())?
            .db_path
            .clone()
    };
    storage::clear_conversation_history(&db_path, &peer_id)
}

#[tauri::command]
fn clear_all_history(session: State<'_, SessionState>) -> Result<usize, String> {
    let db_path = {
        let disc = session
            .discovery
            .lock()
            .map_err(|_| "Falha ao acessar sessão.".to_string())?;
        disc.as_ref()
            .ok_or_else(|| "Nenhuma conta logada.".to_string())?
            .db_path
            .clone()
    };
    storage::clear_all_history(&db_path)
}

#[tauri::command]
async fn pick_file_dialog() -> Result<Option<String>, String> {
    let file = rfd::AsyncFileDialog::new()
        .set_title("Selecionar arquivo para enviar (até 100 MB)")
        .pick_file()
        .await;
    Ok(file.map(|f| f.path().to_string_lossy().to_string()))
}

#[tauri::command]
fn open_downloaded_file(file_path: String) -> Result<(), String> {
    let path = std::path::PathBuf::from(&file_path);
    if !path.exists() {
        return Err("Arquivo não encontrado no disco.".to_string());
    }
    #[cfg(target_os = "linux")]
    let status = std::process::Command::new("xdg-open").arg(&path).spawn();
    #[cfg(target_os = "macos")]
    let status = std::process::Command::new("open").arg(&path).spawn();
    #[cfg(target_os = "windows")]
    let status = std::process::Command::new("cmd")
        .args(["/C", "start", "", &file_path])
        .spawn();
    status
        .map(|_| ())
        .map_err(|e| format!("Falha ao abrir arquivo: {e}"))
}

#[tauri::command]
async fn send_p2p_file_path(
    app: AppHandle,
    session: State<'_, SessionState>,
    peer_id: String,
    file_path: String,
) -> Result<String, String> {
    use base64::Engine;
    use sha2::Digest;
    use tokio::io::AsyncReadExt;

    const MAX_FILE_BYTES: u64 = 100 * 1024 * 1024;
    const CHUNK_BYTES: usize = 128 * 1024;

    let path = std::path::PathBuf::from(&file_path);
    let meta = tokio::fs::metadata(&path)
        .await
        .map_err(|e| format!("Arquivo inacessível: {e}"))?;
    if !meta.is_file() {
        return Err("O caminho selecionado não é um arquivo.".to_string());
    }
    let file_size = meta.len();
    if file_size == 0 {
        return Err("Arquivo vazio não pode ser enviado.".to_string());
    }
    if file_size > MAX_FILE_BYTES {
        return Err("Arquivo excede o limite máximo de 100 MB.".to_string());
    }

    let raw_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Nome de arquivo inválido.".to_string())?;
    let file_name = file_transfer::sanitize_filename(raw_name)?;

    let (cmd_tx, sender_peer_id, db_path) = {
        let disc = session
            .discovery
            .lock()
            .map_err(|_| "Falha ao acessar estado da sessão.".to_string())?;
        let d = disc
            .as_ref()
            .ok_or_else(|| "Nenhuma conta logada.".to_string())?;
        let local_pid = d
            .local_info
            .read()
            .map_err(|_| "Falha ao ler peer_id local.".to_string())?
            .peer_id
            .clone();
        (d.cmd_tx.clone(), local_pid, d.db_path.clone())
    };
    let target_peer: libp2p::PeerId = peer_id
        .parse()
        .map_err(|e| format!("PeerId de destino inválido: {e}"))?;

    // Calcula SHA-256 em streaming
    let mut hash_file = tokio::fs::File::open(&path)
        .await
        .map_err(|e| format!("Falha ao abrir arquivo: {e}"))?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = vec![0u8; CHUNK_BYTES];
    loop {
        let n = hash_file
            .read(&mut buf)
            .await
            .map_err(|e| format!("Falha ao ler arquivo: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let file_sha256 = format!("{:x}", hasher.finalize());
    let total_chunks = ((file_size as usize).div_ceil(CHUNK_BYTES)) as u32;
    let transfer_id = uuid::Uuid::new_v4().to_string();

    let send_env = move |env: WireEnvelope| {
        let tx = cmd_tx.clone();
        async move {
            let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();
            tx.send(discovery::DiscoveryCommand::SendMessage {
                target_peer_id: target_peer,
                envelope: env,
                reply_tx,
            })
            .await
            .map_err(|_| "Canal P2P encerrado.".to_string())?;
            let ack = reply_rx
                .await
                .map_err(|_| "Sem resposta do nó P2P.".to_string())??;
            if !ack.accepted {
                return Err(ack
                    .reason
                    .unwrap_or_else(|| "Rejeitado pelo par.".to_string()));
            }
            Ok::<(), String>(())
        }
    };

    let offer = WireEnvelope {
        message_id: uuid::Uuid::new_v4().to_string(),
        sender_peer_id: sender_peer_id.clone(),
        recipient_peer_id: peer_id.clone(),
        timestamp_ms: p2p::now_ms(),
        payload: format!("[Enviando arquivo: {file_name}]"),
        kind: "file_offer".to_string(),
        transfer_id: Some(transfer_id.clone()),
        file_name: Some(file_name.clone()),
        file_mime: Some("application/octet-stream".to_string()),
        file_size: Some(file_size),
        total_chunks: Some(total_chunks),
        file_sha256: Some(file_sha256.clone()),
        ..Default::default()
    };
    send_env(offer).await?;

    let tid_ret = transfer_id.clone();
    tokio::spawn(async move {
        let emit_progress = |pct: u32, status: &str, fpath: Option<String>| {
            let _ = tauri::Emitter::emit(
                &app,
                "file-transfer-progress",
                serde_json::json!({
                    "transfer_id": transfer_id,
                    "peer_id": peer_id,
                    "file_name": file_name,
                    "file_size": file_size,
                    "progress_percent": pct,
                    "status": status,
                    "file_path": fpath,
                }),
            );
        };
        emit_progress(0, "sending", None);

        let Ok(mut f) = tokio::fs::File::open(&path).await else {
            emit_progress(0, "error", None);
            return;
        };
        let mut chunk_buf = vec![0u8; CHUNK_BYTES];
        let mut idx: u32 = 0;
        loop {
            let Ok(n) = f.read(&mut chunk_buf).await else {
                emit_progress(0, "error", None);
                return;
            };
            if n == 0 {
                break;
            }
            let b64 = base64::engine::general_purpose::STANDARD.encode(&chunk_buf[..n]);
            let chunk_env = WireEnvelope {
                message_id: uuid::Uuid::new_v4().to_string(),
                sender_peer_id: sender_peer_id.clone(),
                recipient_peer_id: peer_id.clone(),
                timestamp_ms: p2p::now_ms(),
                payload: format!("chunk:{idx}"),
                kind: "file_chunk".to_string(),
                transfer_id: Some(transfer_id.clone()),
                total_chunks: Some(total_chunks),
                chunk_index: Some(idx),
                chunk_data_base64: Some(b64),
                ..Default::default()
            };
            if send_env(chunk_env).await.is_err() {
                emit_progress(0, "error", None);
                return;
            }
            idx += 1;
            let pct = ((idx * 100) / total_chunks.max(1)).min(99);
            emit_progress(pct, "sending", None);
        }

        let complete_env = WireEnvelope {
            message_id: uuid::Uuid::new_v4().to_string(),
            sender_peer_id,
            recipient_peer_id: peer_id.clone(),
            timestamp_ms: p2p::now_ms(),
            payload: format!("[Arquivo enviado: {file_name}]"),
            kind: "file_complete".to_string(),
            transfer_id: Some(transfer_id.clone()),
            file_sha256: Some(file_sha256),
            ..Default::default()
        };
        if send_env(complete_env).await.is_ok() {
            let stored = storage::StoredMessage {
                message_id: uuid::Uuid::new_v4().to_string(),
                peer_id: peer_id.clone(),
                direction: "out".to_string(),
                content: format!("[Arquivo enviado: {file_name}] {file_path}"),
                timestamp_ms: p2p::now_ms(),
                delivered: true,
                read_at_ms: None,
            };
            let _ = storage::save_p2p_message(&db_path, &stored);
            emit_progress(100, "completed", Some(file_path));
        } else {
            emit_progress(0, "error", None);
        }
    });

    Ok(tid_ret)
}

#[tauri::command]
fn login_local_account(
    app: AppHandle,
    session: State<'_, SessionState>,
    username: String,
    password: String,
) -> Result<accounts::LocalAccountSummary, String> {
    let base_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Falha ao resolver app_data_dir: {e}"))?;
    let summary = accounts::verify_local_login(&base_dir, &username, &password)?;
    let acc_dir = accounts::account_data_dir(&base_dir, &summary.account_id);
    start_account_session(&app, &session, &acc_dir)?;
    Ok(summary)
}

fn stop_account_session(session: &SessionState) {
    if let Ok(mut guard) = session.discovery.lock() {
        if let Some(old) = guard.take() {
            if let Some(acc_dir) = old.db_path.parent() {
                storage::release_session_lock(&acc_dir.join("active_session.lock"));
            }
            let _ = old.cmd_tx.try_send(DiscoveryCommand::Shutdown);
        }
    }
}

#[tauri::command]
fn logout_local_account(app: AppHandle, session: State<'_, SessionState>) -> Result<(), String> {
    stop_account_session(&session);
    for (label, win) in app.webview_windows() {
        if label != "main" {
            let _ = win.close();
        }
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[tauri::command]
fn verify_offline_license_receipt(
    key: String,
    plan: String,
    expires_at: u64,
    signature: String,
    last_checked_at: u64,
) -> bool {
    use sha2::{Digest, Sha256};
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    if now_ms > expires_at {
        return false;
    }
    let seven_days_ms: u64 = 7 * 24 * 60 * 60 * 1000;
    if now_ms.saturating_sub(last_checked_at) > seven_days_ms {
        return false;
    }
    let secret = b"liaura_hmac_secret_2026_v1";
    let mut k_pad = [0u8; 64];
    k_pad[..secret.len()].copy_from_slice(secret);
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k_pad[i];
        opad[i] ^= k_pad[i];
    }
    let msg = format!("{}|{}|{}", key.trim(), plan.trim(), expires_at);
    let mut inner = Sha256::new();
    inner.update(&ipad);
    inner.update(msg.as_bytes());
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(&opad);
    outer.update(&inner_hash);
    let expected = outer.finalize();
    let expected_hex: String = expected.iter().map(|b| format!("{:02x}", b)).collect();
    expected_hex == signature.trim().to_lowercase()
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("URL inválida".to_string());
    }
    #[cfg(target_os = "windows")]
    let status = std::process::Command::new("cmd")
        .args(["/C", "start", "", &url])
        .status();
    #[cfg(target_os = "linux")]
    let status = std::process::Command::new("xdg-open")
        .arg(&url)
        .status();
    #[cfg(target_os = "macos")]
    let status = std::process::Command::new("open")
        .arg(&url)
        .status();
    status.map(|_| ()).map_err(|e| e.to_string())
}


#[tauri::command]
fn quit_app(window: tauri::WebviewWindow) -> Result<(), String> {
    let label = window.label();
    if label != "main" && !label.starts_with("chat-") {
        return Err("Esta janela não pode encerrar o aplicativo.".into());
    }
    window.app_handle().exit(0);
    Ok(())
}

pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "windows")]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
        tray::restore_main_window(app);
    }));

    builder
        .setup(|app| {
            app.manage(SessionState {
                discovery: Mutex::new(None),
            });
            tray::setup_tray(app.handle())
                .map_err(|e| std::io::Error::other(format!("Erro ao iniciar bandeja: {e}")))?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    let _ = window.hide();
                    api.prevent_close();
                }
            }
            if let tauri::WindowEvent::Destroyed = event {
                let app = window.app_handle();
                let _ = tauri::Emitter::emit(
                    app,
                    "window-registry-changed",
                    window_manager::list_open_windows(app),
                );
            }
        })
        

        .invoke_handler(tauri::generate_handler![
            verify_offline_license_receipt,
            open_external_url,
            get_app_status,
            open_secondary_window,
            get_open_windows,
            get_local_node_info,
            get_discovered_peers,
            add_manual_peer,
            send_p2p_message,
            send_p2p_nudge,
            get_p2p_messages,
            mark_messages_read,
            get_local_profile,
            update_local_profile,
            get_invite_code,
            get_ui_preferences,
            update_ui_preferences,
            list_contacts,
            send_friend_request,
            respond_friend_request,
            block_contact,
            unblock_contact,
            update_contact_group,
            create_chat_group,
            list_chat_groups,
            add_group_member,
            send_group_message,
            get_group_messages,
            search_messages,
            upsert_organization,
            get_organization,
            create_department,
            list_departments,
            assign_contact_department,
            get_license_status,
            activate_business_license,
            start_business_trial,
            list_local_accounts,
            register_local_account,
            login_local_account,
            logout_local_account,
            quit_app,
            clear_conversation_history,
            clear_all_history,
            send_p2p_file_path,
            open_downloaded_file,
            pick_file_dialog
        ])
        .build(tauri::generate_context!())
        .expect("Erro ao iniciar LiAura Messenger")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(session) = app.try_state::<SessionState>() {
                    stop_account_session(&session);
                }
            }
        });
}
