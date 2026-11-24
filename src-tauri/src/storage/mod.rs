use rusqlite::Connection;
use std::path::Path;

/// Inicializa o banco SQLite local e garante o schema básico de metadados.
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
        );",
    )
    .map_err(|e| format!("Falha ao criar tabela app_meta: {e}"))?;

    conn.execute(
        "INSERT INTO app_meta (key, value) VALUES ('schema_version', '1')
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_sqlite_schema_in_temp_dir() {
        let temp_dir =
            std::env::temp_dir().join(format!("liaura_messenger_test_{}", std::process::id()));
        let db_path = temp_dir.join("liaura.db");
        let version = init_database(&db_path).expect("SQLite deve inicializar");
        assert_eq!(version, "1");
        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
