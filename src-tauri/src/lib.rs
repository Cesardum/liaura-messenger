pub mod contacts;
pub mod discovery;
pub mod events;
pub mod file_transfer;
pub mod identity;
pub mod messaging;
pub mod p2p;
pub mod presence;
pub mod storage;
pub mod window_manager;

use discovery::{DiscoveredPeer, DiscoveryCommand, DiscoveryState, LocalNodeInfo};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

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

#[tauri::command]
fn open_secondary_window(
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
fn get_local_node_info(state: State<'_, DiscoveryState>) -> Result<LocalNodeInfo, String> {
    state
        .local_info
        .read()
        .map(|g| g.clone())
        .map_err(|_| "Falha ao ler estado do nó local".to_string())
}

#[tauri::command]
fn get_discovered_peers(state: State<'_, DiscoveryState>) -> Result<Vec<DiscoveredPeer>, String> {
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
    state: State<'_, DiscoveryState>,
    address: String,
) -> Result<String, String> {
    let multiaddr = discovery::parse_manual_address(&address)?;
    let addr_str = multiaddr.to_string();
    state
        .cmd_tx
        .send(DiscoveryCommand::Dial(multiaddr))
        .await
        .map_err(|_| "Motor de descoberta indisponível".to_string())?;
    Ok(addr_str)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            let discovery_state = tauri::async_runtime::block_on(async {
                discovery::start_discovery_engine(Some(handle))
            })
            .map_err(|e| std::io::Error::other(format!("Erro ao iniciar motor LAN: {e}")))?;
            app.manage(discovery_state);
            Ok(())
        })
        .on_window_event(|window, event| {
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
            get_app_status,
            open_secondary_window,
            get_open_windows,
            get_local_node_info,
            get_discovered_peers,
            add_manual_peer
        ])
        .run(tauri::generate_context!())
        .expect("Erro ao executar LiAura Messenger");
}
