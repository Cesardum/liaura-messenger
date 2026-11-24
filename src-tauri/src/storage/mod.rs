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

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
