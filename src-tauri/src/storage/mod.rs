use rusqlite::{params, Connection};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct StoredMessage {
    pub message_id: String,
    pub peer_id: String,
    pub direction: String,
    pub content: String,
    pub timestamp_ms: u64,
    pub delivered: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalProfile {
    pub display_name: String,
    pub personal_message: String,
    pub status: String,
    pub avatar_data_url: Option<String>,
    pub email: Option<String>,
    pub email_verified: bool,
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct UiPreferences {
    pub theme_mode: String,
    pub accent_variant: String,
    pub glass_intensity: String,
    pub compact_mode: bool,
    pub animations_enabled: bool,
}

impl Default for UiPreferences {
    fn default() -> Self {
        Self {
            theme_mode: "dark".to_string(),
            accent_variant: "royal_purple".to_string(),
            glass_intensity: "medium".to_string(),
            compact_mode: false,
            animations_enabled: true,
        }
    }
}

/// Inicializa o banco SQLite local e garante o schema básico de metadados e mensagens P2P.
pub fn init_database(db_path: &Path) -> Result<String, String> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Falha ao criar diretório de dados: {e}"))?;
    }

    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS app_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS p2p_messages (
            message_id TEXT PRIMARY KEY,
            peer_id TEXT NOT NULL,
            direction TEXT NOT NULL,
            content TEXT NOT NULL,
            timestamp_ms INTEGER NOT NULL,
            delivered INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS local_profile (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            display_name TEXT NOT NULL,
            personal_message TEXT NOT NULL,
            status TEXT NOT NULL,
            updated_at_ms INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS ui_preferences (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            theme_mode TEXT NOT NULL,
            accent_variant TEXT NOT NULL,
            glass_intensity TEXT NOT NULL,
            compact_mode INTEGER NOT NULL,
            animations_enabled INTEGER NOT NULL
        );",
    )
    .map_err(|e| format!("Falha ao criar tabelas SQLite: {e}"))?;

    conn.execute(
        "INSERT INTO app_meta (key, value) VALUES ('schema_version', '2')
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [],
    )
    .map_err(|e| format!("Falha ao atualizar schema_version: {e}"))?;

    let version: String = conn
        .query_row(
            "SELECT value FROM app_meta WHERE key = 'schema_version'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| format!("Falha ao consultar schema_version: {e}"))?;

    Ok(version)
}

pub fn save_p2p_message(db_path: &Path, msg: &StoredMessage) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "INSERT OR REPLACE INTO p2p_messages (message_id, peer_id, direction, content, timestamp_ms, delivered)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            msg.message_id,
            msg.peer_id,
            msg.direction,
            msg.content,
            msg.timestamp_ms as i64,
            if msg.delivered { 1 } else { 0 }
        ],
    )
    .map_err(|e| format!("Falha ao salvar mensagem P2P: {e}"))?;
    Ok(())
}

pub fn mark_p2p_message_delivered(db_path: &Path, message_id: &str) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "UPDATE p2p_messages SET delivered = 1 WHERE message_id = ?1",
        params![message_id],
    )
    .map_err(|e| format!("Falha ao atualizar entrega da mensagem: {e}"))?;
    Ok(())
}

pub fn list_p2p_messages(db_path: &Path, peer_id: &str) -> Result<Vec<StoredMessage>, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT message_id, peer_id, direction, content, timestamp_ms, delivered
             FROM p2p_messages
             WHERE peer_id = ?1
             ORDER BY timestamp_ms ASC",
        )
        .map_err(|e| format!("Falha ao preparar consulta: {e}"))?;

    let rows = stmt
        .query_map(params![peer_id], |row| {
            let ts: i64 = row.get(4)?;
            let deliv: i64 = row.get(5)?;
            Ok(StoredMessage {
                message_id: row.get(0)?,
                peer_id: row.get(1)?,
                direction: row.get(2)?,
                content: row.get(3)?,
                timestamp_ms: ts.max(0) as u64,
                delivered: deliv != 0,
            })
        })
        .map_err(|e| format!("Falha ao consultar mensagens: {e}"))?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row.map_err(|e| format!("Erro ao ler linha: {e}"))?);
    }
    Ok(result)
}

pub fn get_local_profile(db_path: &Path) -> Result<LocalProfile, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT display_name, personal_message, status, updated_at_ms
             FROM local_profile WHERE id = 1",
        )
        .map_err(|e| format!("Falha ao preparar consulta de perfil: {e}"))?;

    let mut rows = stmt
        .query([])
        .map_err(|e| format!("Falha ao consultar perfil: {e}"))?;

    if let Some(row) = rows
        .next()
        .map_err(|e| format!("Erro ao ler perfil: {e}"))?
    {
        let ts: i64 = row.get(3).map_err(|e| format!("Erro timestamp: {e}"))?;
        Ok(LocalProfile {
            display_name: row.get(0).map_err(|e| format!("Erro nome: {e}"))?,
            personal_message: row.get(1).map_err(|e| format!("Erro frase: {e}"))?,
            status: row.get(2).map_err(|e| format!("Erro status: {e}"))?,
            avatar_data_url: None,
            email: None,
            email_verified: false,
            updated_at_ms: ts.max(0) as u64,
        })
    } else {
        Ok(LocalProfile {
            display_name: "Usuário LiAura".to_string(),
            personal_message: String::new(),
            status: "online".to_string(),
            avatar_data_url: None,
            email: None,
            email_verified: false,
            updated_at_ms: 0,
        })
    }
}

pub fn update_local_profile(db_path: &Path, profile: &LocalProfile) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "INSERT INTO local_profile (id, display_name, personal_message, status, updated_at_ms)
         VALUES (1, ?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET
            display_name = excluded.display_name,
            personal_message = excluded.personal_message,
            status = excluded.status,
            updated_at_ms = excluded.updated_at_ms",
        params![
            profile.display_name.trim(),
            profile.personal_message.trim(),
            profile.status.trim(),
            profile.updated_at_ms as i64
        ],
    )
    .map_err(|e| format!("Falha ao salvar perfil local: {e}"))?;
    Ok(())
}

pub fn get_ui_preferences(db_path: &Path) -> Result<UiPreferences, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT theme_mode, accent_variant, glass_intensity, compact_mode, animations_enabled
             FROM ui_preferences WHERE id = 1",
        )
        .map_err(|e| format!("Falha ao preparar consulta ui_preferences: {e}"))?;

    let mut rows = stmt
        .query([])
        .map_err(|e| format!("Falha ao consultar ui_preferences: {e}"))?;

    if let Some(row) = rows
        .next()
        .map_err(|e| format!("Erro ao ler ui_preferences: {e}"))?
    {
        let compact: i64 = row.get(3).map_err(|e| format!("Erro compact_mode: {e}"))?;
        let anim: i64 = row.get(4).map_err(|e| format!("Erro animations: {e}"))?;
        Ok(UiPreferences {
            theme_mode: row.get(0).map_err(|e| format!("Erro theme_mode: {e}"))?,
            accent_variant: row.get(1).map_err(|e| format!("Erro accent: {e}"))?,
            glass_intensity: row.get(2).map_err(|e| format!("Erro glass: {e}"))?,
            compact_mode: compact != 0,
            animations_enabled: anim != 0,
        })
    } else {
        Ok(UiPreferences::default())
    }
}

pub fn update_ui_preferences(db_path: &Path, prefs: &UiPreferences) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "INSERT INTO ui_preferences (id, theme_mode, accent_variant, glass_intensity, compact_mode, animations_enabled)
         VALUES (1, ?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
            theme_mode = excluded.theme_mode,
            accent_variant = excluded.accent_variant,
            glass_intensity = excluded.glass_intensity,
            compact_mode = excluded.compact_mode,
            animations_enabled = excluded.animations_enabled",
        params![
            prefs.theme_mode,
            prefs.accent_variant,
            prefs.glass_intensity,
            if prefs.compact_mode { 1 } else { 0 },
            if prefs.animations_enabled { 1 } else { 0 }
        ],
    )
    .map_err(|e| format!("Falha ao salvar ui_preferences: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_sqlite_schema_and_persists_p2p_messages() {
        let temp_dir =
            std::env::temp_dir().join(format!("liaura_messenger_test_{}", std::process::id()));
        let db_path = temp_dir.join("liaura.db");
        let version = init_database(&db_path).expect("SQLite deve inicializar");
        assert_eq!(version, "2");

        let msg = StoredMessage {
            message_id: "uuid-1".to_string(),
            peer_id: "12D3KooWPeer".to_string(),
            direction: "out".to_string(),
            content: "Teste P2P".to_string(),
            timestamp_ms: 1700000000000,
            delivered: false,
        };
        save_p2p_message(&db_path, &msg).expect("Deve salvar mensagem");
        mark_p2p_message_delivered(&db_path, "uuid-1").expect("Deve marcar entregue");

        let list = list_p2p_messages(&db_path, "12D3KooWPeer").expect("Deve listar");
        assert_eq!(list.len(), 1);
        assert!(list[0].delivered);
        assert_eq!(list[0].content, "Teste P2P");

        let default_prof = get_local_profile(&db_path).expect("Deve retornar perfil padrão");
        assert_eq!(default_prof.display_name, "Usuário LiAura");

        let updated = LocalProfile {
            display_name: "Cesar".to_string(),
            personal_message: "Online na LAN".to_string(),
            status: "busy".to_string(),
            avatar_data_url: None,
            email: None,
            email_verified: false,
            updated_at_ms: 1700000001000,
        };
        update_local_profile(&db_path, &updated).expect("Deve salvar perfil");
        let loaded = get_local_profile(&db_path).expect("Deve ler perfil salvo");
        assert_eq!(loaded.display_name, "Cesar");
        assert_eq!(loaded.personal_message, "Online na LAN");
        assert_eq!(loaded.status, "busy");

        let prefs = UiPreferences {
            theme_mode: "light".to_string(),
            accent_variant: "imperial_gold".to_string(),
            glass_intensity: "solid".to_string(),
            compact_mode: true,
            animations_enabled: false,
        };
        update_ui_preferences(&db_path, &prefs).expect("Deve salvar ui_preferences");
        let loaded_prefs = get_ui_preferences(&db_path).expect("Deve ler ui_preferences");
        assert_eq!(loaded_prefs.theme_mode, "light");
        assert_eq!(loaded_prefs.accent_variant, "imperial_gold");
        assert!(loaded_prefs.compact_mode);
        assert!(!loaded_prefs.animations_enabled);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
