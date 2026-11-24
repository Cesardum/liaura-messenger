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
    pub read_at_ms: Option<u64>,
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

#[derive(Debug, Clone, Serialize)]
pub struct ContactRecord {
    pub peer_id: String,
    pub display_name: String,
    pub personal_message: String,
    pub avatar_data_url: Option<String>,
    pub group_name: String,
    pub relationship_status: String,
    pub fingerprint_verified: bool,
    pub last_seen_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChatGroup {
    pub group_id: String,
    pub title: String,
    pub created_by_peer_id: String,
    pub created_at_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GroupMessage {
    pub message_id: String,
    pub group_id: String,
    pub sender_peer_id: String,
    pub sender_name: String,
    pub content: String,
    pub timestamp_ms: u64,
    pub delivery_status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileTransferRecord {
    pub transfer_id: String,
    pub peer_id: String,
    pub direction: String,
    pub file_name: String,
    pub local_path: String,
    pub file_size_bytes: u64,
    pub bytes_transferred: u64,
    pub sha256_hex: String,
    pub status: String,
    pub updated_at_ms: u64,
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
        "PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS app_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS p2p_messages (
            message_id TEXT PRIMARY KEY,
            peer_id TEXT NOT NULL,
            direction TEXT NOT NULL,
            content TEXT NOT NULL,
            timestamp_ms INTEGER NOT NULL,
            delivered INTEGER NOT NULL DEFAULT 0,
            read_at_ms INTEGER
        );
        CREATE TABLE IF NOT EXISTS local_profile (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            display_name TEXT NOT NULL,
            personal_message TEXT NOT NULL,
            status TEXT NOT NULL,
            avatar_data_url TEXT,
            updated_at_ms INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS ui_preferences (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            theme_mode TEXT NOT NULL,
            accent_variant TEXT NOT NULL,
            glass_intensity TEXT NOT NULL,
            compact_mode INTEGER NOT NULL,
            animations_enabled INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS contacts (
            peer_id TEXT PRIMARY KEY,
            display_name TEXT NOT NULL,
            personal_message TEXT NOT NULL,
            avatar_data_url TEXT,
            group_name TEXT NOT NULL,
            relationship_status TEXT NOT NULL,
            fingerprint_verified INTEGER NOT NULL DEFAULT 0,
            last_seen_ms INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS chat_groups (
            group_id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            created_by_peer_id TEXT NOT NULL,
            created_at_ms INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS chat_group_members (
            group_id TEXT NOT NULL,
            peer_id TEXT NOT NULL,
            role TEXT NOT NULL,
            joined_at_ms INTEGER NOT NULL,
            PRIMARY KEY (group_id, peer_id)
        );
        CREATE TABLE IF NOT EXISTS group_messages (
            message_id TEXT PRIMARY KEY,
            group_id TEXT NOT NULL,
            sender_peer_id TEXT NOT NULL,
            sender_name TEXT NOT NULL,
            content TEXT NOT NULL,
            timestamp_ms INTEGER NOT NULL,
            delivery_status TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS file_transfers (
            transfer_id TEXT PRIMARY KEY,
            peer_id TEXT NOT NULL,
            direction TEXT NOT NULL,
            file_name TEXT NOT NULL,
            local_path TEXT NOT NULL,
            file_size_bytes INTEGER NOT NULL,
            bytes_transferred INTEGER NOT NULL,
            sha256_hex TEXT NOT NULL,
            status TEXT NOT NULL,
            updated_at_ms INTEGER NOT NULL
        );",
    )
    .map_err(|e| format!("Falha ao criar tabelas SQLite: {e}"))?;

    conn.execute(
        "INSERT INTO app_meta (key, value) VALUES ('schema_version', '2')
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [],
    )
    .map_err(|e| format!("Falha ao atualizar schema_version: {e}"))?;

    let _ = conn.execute(
        "ALTER TABLE local_profile ADD COLUMN avatar_data_url TEXT",
        [],
    );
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

pub fn mark_p2p_messages_read(
    db_path: &Path,
    peer_id: &str,
    read_at_ms: u64,
) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "UPDATE p2p_messages SET delivered = 1, read_at_ms = COALESCE(read_at_ms, ?1) WHERE peer_id = ?2",
        params![read_at_ms as i64, peer_id],
    )
    .map_err(|e| format!("Falha ao marcar mensagens como lidas: {e}"))?;
    Ok(())
}

pub fn list_p2p_messages(db_path: &Path, peer_id: &str) -> Result<Vec<StoredMessage>, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT message_id, peer_id, direction, content, timestamp_ms, delivered, read_at_ms
             FROM p2p_messages
             WHERE peer_id = ?1
             ORDER BY timestamp_ms ASC",
        )
        .map_err(|e| format!("Falha ao preparar consulta: {e}"))?;

    let rows = stmt
        .query_map(params![peer_id], |row| {
            let ts: i64 = row.get(4)?;
            let deliv: i64 = row.get(5)?;
            let read_ts: Option<i64> = row.get(6)?;
            Ok(StoredMessage {
                message_id: row.get(0)?,
                peer_id: row.get(1)?,
                direction: row.get(2)?,
                content: row.get(3)?,
                timestamp_ms: ts.max(0) as u64,
                delivered: deliv != 0,
                read_at_ms: read_ts.map(|v| v.max(0) as u64),
            })
        })
        .map_err(|e| format!("Falha ao consultar mensagens: {e}"))?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row.map_err(|e| format!("Erro ao ler linha: {e}"))?);
    }
    Ok(result)
}

pub fn list_queued_p2p_messages(
    db_path: &Path,
    peer_id: &str,
) -> Result<Vec<StoredMessage>, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT message_id, peer_id, direction, content, timestamp_ms, delivered, read_at_ms
             FROM p2p_messages
             WHERE peer_id = ?1 AND direction = 'out' AND delivered = 0
             ORDER BY timestamp_ms ASC",
        )
        .map_err(|e| format!("Falha ao preparar consulta fila: {e}"))?;
    let rows = stmt
        .query_map(params![peer_id], |row| {
            let ts: i64 = row.get(4)?;
            let deliv: i64 = row.get(5)?;
            let read_ts: Option<i64> = row.get(6)?;
            Ok(StoredMessage {
                message_id: row.get(0)?,
                peer_id: row.get(1)?,
                direction: row.get(2)?,
                content: row.get(3)?,
                timestamp_ms: ts.max(0) as u64,
                delivered: deliv != 0,
                read_at_ms: read_ts.map(|v| v.max(0) as u64),
            })
        })
        .map_err(|e| format!("Falha ao consultar fila: {e}"))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| format!("Erro ao ler fila: {e}"))?);
    }
    Ok(out)
}

pub fn search_p2p_messages(
    db_path: &Path,
    query: &str,
    peer_id: Option<&str>,
) -> Result<Vec<StoredMessage>, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let escaped = trimmed
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    let pattern = format!("%{escaped}%");

    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut out = Vec::new();
    if let Some(pid) = peer_id.filter(|s| !s.trim().is_empty()) {
        let mut stmt = conn
            .prepare(
                "SELECT message_id, peer_id, direction, content, timestamp_ms, delivered, read_at_ms
                 FROM p2p_messages
                 WHERE peer_id = ?1 AND content LIKE ?2 ESCAPE '\\'
                 ORDER BY timestamp_ms DESC LIMIT 50",
            )
            .map_err(|e| format!("Falha ao preparar busca: {e}"))?;
        let rows = stmt
            .query_map(params![pid.trim(), pattern], |row| {
                let ts: i64 = row.get(4)?;
                let deliv: i64 = row.get(5)?;
                let read_ts: Option<i64> = row.get(6)?;
                Ok(StoredMessage {
                    message_id: row.get(0)?,
                    peer_id: row.get(1)?,
                    direction: row.get(2)?,
                    content: row.get(3)?,
                    timestamp_ms: ts.max(0) as u64,
                    delivered: deliv != 0,
                    read_at_ms: read_ts.map(|v| v.max(0) as u64),
                })
            })
            .map_err(|e| format!("Falha ao buscar mensagens: {e}"))?;
        for r in rows {
            out.push(r.map_err(|e| format!("Erro ao ler busca: {e}"))?);
        }
    } else {
        let mut stmt = conn
            .prepare(
                "SELECT message_id, peer_id, direction, content, timestamp_ms, delivered, read_at_ms
                 FROM p2p_messages
                 WHERE content LIKE ?1 ESCAPE '\\'
                 ORDER BY timestamp_ms DESC LIMIT 50",
            )
            .map_err(|e| format!("Falha ao preparar busca global: {e}"))?;
        let rows = stmt
            .query_map(params![pattern], |row| {
                let ts: i64 = row.get(4)?;
                let deliv: i64 = row.get(5)?;
                let read_ts: Option<i64> = row.get(6)?;
                Ok(StoredMessage {
                    message_id: row.get(0)?,
                    peer_id: row.get(1)?,
                    direction: row.get(2)?,
                    content: row.get(3)?,
                    timestamp_ms: ts.max(0) as u64,
                    delivered: deliv != 0,
                    read_at_ms: read_ts.map(|v| v.max(0) as u64),
                })
            })
            .map_err(|e| format!("Falha ao buscar mensagens globais: {e}"))?;
        for r in rows {
            out.push(r.map_err(|e| format!("Erro ao ler busca global: {e}"))?);
        }
    }
    Ok(out)
}

pub fn get_local_profile(db_path: &Path) -> Result<LocalProfile, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT display_name, personal_message, status, avatar_data_url, updated_at_ms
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
        let ts: i64 = row.get(4).map_err(|e| format!("Erro timestamp: {e}"))?;
        Ok(LocalProfile {
            display_name: row.get(0).map_err(|e| format!("Erro nome: {e}"))?,
            personal_message: row.get(1).map_err(|e| format!("Erro frase: {e}"))?,
            status: row.get(2).map_err(|e| format!("Erro status: {e}"))?,
            avatar_data_url: row.get(3).unwrap_or(None),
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
        "INSERT INTO local_profile (id, display_name, personal_message, status, avatar_data_url, updated_at_ms)
         VALUES (1, ?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
            display_name = excluded.display_name,
            personal_message = excluded.personal_message,
            status = excluded.status,
            avatar_data_url = COALESCE(excluded.avatar_data_url, local_profile.avatar_data_url),
            updated_at_ms = excluded.updated_at_ms",
        params![
            profile.display_name.trim(),
            profile.personal_message.trim(),
            profile.status.trim(),
            profile.avatar_data_url,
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

pub fn list_contacts(db_path: &Path) -> Result<Vec<ContactRecord>, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT peer_id, display_name, personal_message, avatar_data_url, group_name, relationship_status, fingerprint_verified, last_seen_ms
             FROM contacts ORDER BY display_name ASC",
        )
        .map_err(|e| format!("Falha ao preparar consulta contacts: {e}"))?;

    let rows = stmt
        .query_map([], |row| {
            let fv: i64 = row.get(6)?;
            let ts: i64 = row.get(7)?;
            Ok(ContactRecord {
                peer_id: row.get(0)?,
                display_name: row.get(1)?,
                personal_message: row.get(2)?,
                avatar_data_url: row.get(3)?,
                group_name: row.get(4)?,
                relationship_status: row.get(5)?,
                fingerprint_verified: fv != 0,
                last_seen_ms: ts.max(0) as u64,
            })
        })
        .map_err(|e| format!("Falha ao consultar contacts: {e}"))?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| format!("Erro ao ler contato: {e}"))?);
    }
    Ok(out)
}

pub fn upsert_contact(db_path: &Path, c: &ContactRecord) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "INSERT INTO contacts (peer_id, display_name, personal_message, avatar_data_url, group_name, relationship_status, fingerprint_verified, last_seen_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(peer_id) DO UPDATE SET
            display_name = excluded.display_name,
            personal_message = excluded.personal_message,
            avatar_data_url = COALESCE(excluded.avatar_data_url, contacts.avatar_data_url),
            group_name = excluded.group_name,
            relationship_status = excluded.relationship_status,
            fingerprint_verified = excluded.fingerprint_verified,
            last_seen_ms = excluded.last_seen_ms",
        params![
            c.peer_id,
            c.display_name,
            c.personal_message,
            c.avatar_data_url,
            c.group_name,
            c.relationship_status,
            if c.fingerprint_verified { 1 } else { 0 },
            c.last_seen_ms as i64
        ],
    )
    .map_err(|e| format!("Falha ao salvar contato: {e}"))?;
    Ok(())
}

pub fn update_relationship_status(
    db_path: &Path,
    peer_id: &str,
    status: &str,
) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "UPDATE contacts SET relationship_status = ?1 WHERE peer_id = ?2",
        params![status, peer_id],
    )
    .map_err(|e| format!("Falha ao atualizar status do contato: {e}"))?;
    Ok(())
}

pub fn update_contact_group(db_path: &Path, peer_id: &str, group_name: &str) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "UPDATE contacts SET group_name = ?1 WHERE peer_id = ?2",
        params![group_name.trim(), peer_id],
    )
    .map_err(|e| format!("Falha ao atualizar grupo do contato: {e}"))?;
    Ok(())
}

pub fn is_peer_blocked(db_path: &Path, peer_id: &str) -> bool {
    let Ok(conn) = Connection::open(db_path) else {
        return false;
    };
    let res: Result<String, _> = conn.query_row(
        "SELECT relationship_status FROM contacts WHERE peer_id = ?1",
        params![peer_id],
        |row| row.get(0),
    );
    matches!(res, Ok(s) if s == "blocked")
}

pub fn update_contact_presence(
    db_path: &Path,
    peer_id: &str,
    display_name: &str,
    personal_message: &str,
    last_seen_ms: u64,
) -> Result<(), String> {
    if is_peer_blocked(db_path, peer_id) {
        return Ok(());
    }
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "UPDATE contacts
         SET display_name = ?1, personal_message = ?2, last_seen_ms = ?3
         WHERE peer_id = ?4 AND relationship_status != 'blocked'",
        params![display_name, personal_message, last_seen_ms as i64, peer_id],
    )
    .map_err(|e| format!("Falha ao atualizar presença do contato: {e}"))?;
    Ok(())
}

pub fn update_contact_avatar(
    db_path: &Path,
    peer_id: &str,
    avatar_data_url: &str,
) -> Result<(), String> {
    if is_peer_blocked(db_path, peer_id) {
        return Ok(());
    }
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "UPDATE contacts SET avatar_data_url = ?1 WHERE peer_id = ?2 AND relationship_status != 'blocked'",
        params![avatar_data_url, peer_id],
    )
    .map_err(|e| format!("Falha ao atualizar avatar do contato: {e}"))?;
    Ok(())
}

pub fn create_chat_group(db_path: &Path, group: &ChatGroup) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "INSERT INTO chat_groups (group_id, title, created_by_peer_id, created_at_ms)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            group.group_id,
            group.title.trim(),
            group.created_by_peer_id,
            group.created_at_ms as i64
        ],
    )
    .map_err(|e| format!("Falha ao criar grupo: {e}"))?;
    Ok(())
}

pub fn list_chat_groups(db_path: &Path) -> Result<Vec<ChatGroup>, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare("SELECT group_id, title, created_by_peer_id, created_at_ms FROM chat_groups ORDER BY created_at_ms DESC")
        .map_err(|e| format!("Falha ao preparar consulta grupos: {e}"))?;
    let rows = stmt
        .query_map([], |row| {
            let ts: i64 = row.get(3)?;
            Ok(ChatGroup {
                group_id: row.get(0)?,
                title: row.get(1)?,
                created_by_peer_id: row.get(2)?,
                created_at_ms: ts.max(0) as u64,
            })
        })
        .map_err(|e| format!("Falha ao listar grupos: {e}"))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| format!("Erro ao ler grupo: {e}"))?);
    }
    Ok(out)
}

pub fn add_group_member(
    db_path: &Path,
    group_id: &str,
    peer_id: &str,
    role: &str,
    joined_at_ms: u64,
) -> Result<(), String> {
    if is_peer_blocked(db_path, peer_id) {
        return Err("Não é possível adicionar um contato bloqueado ao grupo.".to_string());
    }
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "INSERT OR IGNORE INTO chat_group_members (group_id, peer_id, role, joined_at_ms)
         VALUES (?1, ?2, ?3, ?4)",
        params![group_id, peer_id, role, joined_at_ms as i64],
    )
    .map_err(|e| format!("Falha ao adicionar membro ao grupo: {e}"))?;
    Ok(())
}

pub fn save_group_message(db_path: &Path, msg: &GroupMessage) -> Result<bool, String> {
    if is_peer_blocked(db_path, &msg.sender_peer_id) {
        return Ok(false);
    }
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let changed = conn
        .execute(
            "INSERT OR IGNORE INTO group_messages (message_id, group_id, sender_peer_id, sender_name, content, timestamp_ms, delivery_status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                msg.message_id,
                msg.group_id,
                msg.sender_peer_id,
                msg.sender_name,
                msg.content,
                msg.timestamp_ms as i64,
                msg.delivery_status
            ],
        )
        .map_err(|e| format!("Falha ao salvar mensagem de grupo: {e}"))?;
    Ok(changed > 0)
}

pub fn list_group_messages(db_path: &Path, group_id: &str) -> Result<Vec<GroupMessage>, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT message_id, group_id, sender_peer_id, sender_name, content, timestamp_ms, delivery_status
             FROM group_messages WHERE group_id = ?1 ORDER BY timestamp_ms ASC",
        )
        .map_err(|e| format!("Falha ao preparar consulta mensagens de grupo: {e}"))?;
    let rows = stmt
        .query_map(params![group_id], |row| {
            let ts: i64 = row.get(5)?;
            Ok(GroupMessage {
                message_id: row.get(0)?,
                group_id: row.get(1)?,
                sender_peer_id: row.get(2)?,
                sender_name: row.get(3)?,
                content: row.get(4)?,
                timestamp_ms: ts.max(0) as u64,
                delivery_status: row.get(6)?,
            })
        })
        .map_err(|e| format!("Falha ao listar mensagens de grupo: {e}"))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| format!("Erro ao ler mensagem de grupo: {e}"))?);
    }
    Ok(out)
}

pub fn upsert_file_transfer(db_path: &Path, rec: &FileTransferRecord) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "INSERT INTO file_transfers (transfer_id, peer_id, direction, file_name, local_path, file_size_bytes, bytes_transferred, sha256_hex, status, updated_at_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(transfer_id) DO UPDATE SET
            local_path = excluded.local_path,
            bytes_transferred = excluded.bytes_transferred,
            status = excluded.status,
            updated_at_ms = excluded.updated_at_ms",
        params![
            rec.transfer_id,
            rec.peer_id,
            rec.direction,
            rec.file_name,
            rec.local_path,
            rec.file_size_bytes as i64,
            rec.bytes_transferred as i64,
            rec.sha256_hex,
            rec.status,
            rec.updated_at_ms as i64
        ],
    )
    .map_err(|e| format!("Falha ao salvar file_transfer: {e}"))?;
    Ok(())
}

pub fn list_file_transfers(
    db_path: &Path,
    peer_id: &str,
) -> Result<Vec<FileTransferRecord>, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT transfer_id, peer_id, direction, file_name, local_path, file_size_bytes, bytes_transferred, sha256_hex, status, updated_at_ms
             FROM file_transfers WHERE peer_id = ?1 ORDER BY updated_at_ms DESC",
        )
        .map_err(|e| format!("Falha ao preparar consulta file_transfers: {e}"))?;
    let rows = stmt
        .query_map(params![peer_id], |row| {
            let sz: i64 = row.get(5)?;
            let bt: i64 = row.get(6)?;
            let ts: i64 = row.get(9)?;
            Ok(FileTransferRecord {
                transfer_id: row.get(0)?,
                peer_id: row.get(1)?,
                direction: row.get(2)?,
                file_name: row.get(3)?,
                local_path: row.get(4)?,
                file_size_bytes: sz.max(0) as u64,
                bytes_transferred: bt.max(0) as u64,
                sha256_hex: row.get(7)?,
                status: row.get(8)?,
                updated_at_ms: ts.max(0) as u64,
            })
        })
        .map_err(|e| format!("Falha ao listar file_transfers: {e}"))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| format!("Erro ao ler file_transfer: {e}"))?);
    }
    Ok(out)
}

pub fn clear_conversation_history(db_path: &Path, peer_id: &str) -> Result<usize, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let deleted = conn
        .execute(
            "DELETE FROM p2p_messages WHERE peer_id = ?1",
            params![peer_id],
        )
        .map_err(|e| format!("Falha ao limpar histórico da conversa: {e}"))?;
    Ok(deleted)
}

pub fn clear_all_history(db_path: &Path) -> Result<usize, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let deleted = conn
        .execute("DELETE FROM p2p_messages", [])
        .map_err(|e| format!("Falha ao limpar histórico geral: {e}"))?;
    Ok(deleted)
}

pub fn acquire_session_lock(data_dir: &Path) -> Result<std::path::PathBuf, String> {
    let lock_path = data_dir.join("active_session.lock");
    let current_pid = std::process::id();
    if lock_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&lock_path) {
            if let Ok(existing_pid) = content.trim().parse::<u32>() {
                if existing_pid != current_pid && is_pid_active(existing_pid) {
                    return Err(
                        "Esta conta já está conectada em outra janela ativa. Saia da sessão atual antes de entrar novamente."
                            .to_string(),
                    );
                }
            }
        }
    }
    std::fs::write(&lock_path, current_pid.to_string())
        .map_err(|e| format!("Falha ao gravar lock de sessão: {e}"))?;
    Ok(lock_path)
}

pub fn release_session_lock(lock_path: &Path) {
    let _ = std::fs::remove_file(lock_path);
}

fn is_pid_active(pid: u32) -> bool {
    #[cfg(target_os = "linux")]
    {
        std::path::Path::new(&format!("/proc/{pid}")).exists()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = pid;
        false
    }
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
            read_at_ms: None,
        };
        save_p2p_message(&db_path, &msg).expect("Deve salvar mensagem");
        mark_p2p_message_delivered(&db_path, "uuid-1").expect("Deve marcar entregue");
        mark_p2p_messages_read(&db_path, "12D3KooWPeer", 1700000000500).expect("Deve marcar lida");

        let list = list_p2p_messages(&db_path, "12D3KooWPeer").expect("Deve listar");
        assert_eq!(list.len(), 1);
        assert!(list[0].delivered);
        assert_eq!(list[0].read_at_ms, Some(1700000000500));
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

        let contact = ContactRecord {
            peer_id: "12D3KooWTestContact".to_string(),
            display_name: "Contato Teste".to_string(),
            personal_message: "".to_string(),
            avatar_data_url: None,
            group_name: "Geral".to_string(),
            relationship_status: "pending_incoming".to_string(),
            fingerprint_verified: false,
            last_seen_ms: 1700000002000,
        };
        upsert_contact(&db_path, &contact).expect("Deve inserir contato");
        assert!(!is_peer_blocked(&db_path, "12D3KooWTestContact"));
        update_relationship_status(&db_path, "12D3KooWTestContact", "blocked")
            .expect("Deve bloquear");
        assert!(is_peer_blocked(&db_path, "12D3KooWTestContact"));

        let grp = ChatGroup {
            group_id: "grp-1".to_string(),
            title: "Equipe LAN".to_string(),
            created_by_peer_id: "12D3KooWLocal".to_string(),
            created_at_ms: 1700000003000,
        };
        create_chat_group(&db_path, &grp).expect("Deve criar grupo");
        assert_eq!(list_chat_groups(&db_path).unwrap().len(), 1);

        let gmsg = GroupMessage {
            message_id: "gmsg-1".to_string(),
            group_id: "grp-1".to_string(),
            sender_peer_id: "12D3KooWLocal".to_string(),
            sender_name: "Cesar".to_string(),
            content: "Olá grupo!".to_string(),
            timestamp_ms: 1700000004000,
            delivery_status: "sent".to_string(),
        };
        assert!(save_group_message(&db_path, &gmsg).unwrap());
        assert!(!save_group_message(&db_path, &gmsg).unwrap()); // deduplicação
        assert_eq!(list_group_messages(&db_path, "grp-1").unwrap().len(), 1);

        let found = search_p2p_messages(&db_path, "Teste", None).unwrap();
        assert_eq!(found.len(), 1);
        assert!(
            search_p2p_messages(&db_path, "'; DROP TABLE p2p_messages; --", None)
                .unwrap()
                .is_empty()
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn clears_conversation_and_all_history() {
        let temp_dir =
            std::env::temp_dir().join(format!("liaura-clear-hist-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let db_path = temp_dir.join("liaura.db");
        init_database(&db_path).unwrap();

        for (id, peer) in [("m1", "peerA"), ("m2", "peerA"), ("m3", "peerB")] {
            save_p2p_message(
                &db_path,
                &StoredMessage {
                    message_id: id.to_string(),
                    peer_id: peer.to_string(),
                    direction: "out".to_string(),
                    content: format!("msg {id}"),
                    timestamp_ms: 1700000000000,
                    delivered: true,
                    read_at_ms: None,
                },
            )
            .unwrap();
        }

        let deleted_a = clear_conversation_history(&db_path, "peerA").unwrap();
        assert_eq!(deleted_a, 2);
        assert!(list_p2p_messages(&db_path, "peerA").unwrap().is_empty());
        assert_eq!(list_p2p_messages(&db_path, "peerB").unwrap().len(), 1);

        let deleted_all = clear_all_history(&db_path).unwrap();
        assert_eq!(deleted_all, 1);
        assert!(list_p2p_messages(&db_path, "peerB").unwrap().is_empty());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn prevents_duplicate_session_lock_for_active_pid() {
        let temp_dir = std::env::temp_dir().join(format!("liaura-lock-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let lock_path = temp_dir.join("active_session.lock");
        // Simula outro processo ativo (PID 1 no Linux sempre existe)
        std::fs::write(&lock_path, "1").unwrap();
        let res = acquire_session_lock(&temp_dir);
        assert!(res.is_err());

        release_session_lock(&lock_path);
        let ok_res = acquire_session_lock(&temp_dir);
        assert!(ok_res.is_ok());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
