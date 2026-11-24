use crate::enterprise::{Department, EnterprisePolicies, Organization};
use crate::file_transfer::compute_file_sha256;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub schema_version: String,
    pub created_at_ms: u64,
    pub origin_peer_id: String,
    pub db_sha256: String,
    pub includes_identity: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnterpriseProvisioningPackage {
    pub organization: Organization,
    pub departments: Vec<Department>,
    pub policies: EnterprisePolicies,
    pub server_url: Option<String>,
}

/// Cria snapshot consistente do SQLite via `VACUUM INTO` e gera manifesto SHA-256.
/// Nunca exporta a chave privada `identity.key` no backup padrão.
pub fn create_backup_package(
    active_db_path: &Path,
    out_dir: &Path,
    origin_peer_id: &str,
    created_at_ms: u64,
) -> Result<(PathBuf, PathBuf), String> {
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("Falha ao criar diretório de backup: {e}"))?;
    let snap_path = out_dir.join("liaura-backup.db");
    if snap_path.exists() {
        let _ = std::fs::remove_file(&snap_path);
    }

    let conn =
        Connection::open(active_db_path).map_err(|e| format!("Falha ao abrir banco ativo: {e}"))?;
    let snap_str = snap_path
        .to_str()
        .ok_or_else(|| "Caminho de snapshot inválido".to_string())?
        .replace('\'', "''");
    conn.execute(&format!("VACUUM INTO '{snap_str}'"), [])
        .map_err(|e| format!("Falha ao gerar snapshot SQLite: {e}"))?;

    let db_sha256 = compute_file_sha256(&snap_path)?;
    let manifest = BackupManifest {
        schema_version: "2".to_string(),
        created_at_ms,
        origin_peer_id: origin_peer_id.to_string(),
        db_sha256,
        includes_identity: false,
    };

    let manifest_path = out_dir.join("liaura-backup.manifest.json");
    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Falha ao serializar manifesto: {e}"))?;
    std::fs::write(&manifest_path, json).map_err(|e| format!("Falha ao gravar manifesto: {e}"))?;

    Ok((snap_path, manifest_path))
}

/// Valida SHA-256 e `schema_version` antes de tocar no banco ativo; cria `pre-restore.db.bak`.
pub fn restore_backup_package(
    backup_db_path: &Path,
    manifest_path: &Path,
    active_db_path: &Path,
) -> Result<(), String> {
    let manifest_raw = std::fs::read_to_string(manifest_path)
        .map_err(|e| format!("Falha ao ler manifesto: {e}"))?;
    let manifest: BackupManifest =
        serde_json::from_str(&manifest_raw).map_err(|e| format!("Manifesto inválido: {e}"))?;

    if manifest.schema_version != "2" {
        return Err(format!(
            "Versão de schema incompatível: {}",
            manifest.schema_version
        ));
    }

    let actual_sha = compute_file_sha256(backup_db_path)?;
    if !actual_sha.eq_ignore_ascii_case(&manifest.db_sha256) {
        return Err("Integridade SHA-256 do backup falhou: restauração abortada.".to_string());
    }

    let rollback_path = active_db_path.with_extension("db.pre-restore.bak");
    if active_db_path.exists() {
        std::fs::copy(active_db_path, &rollback_path)
            .map_err(|e| format!("Falha ao criar ponto de recuperação: {e}"))?;
    }

    if let Err(e) = std::fs::copy(backup_db_path, active_db_path) {
        if rollback_path.exists() {
            let _ = std::fs::copy(&rollback_path, active_db_path);
        }
        return Err(format!("Falha ao restaurar banco (rollback aplicado): {e}"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage;

    #[test]
    fn creates_and_restores_verified_backup_and_rejects_tampered() {
        let dir = std::env::temp_dir().join(format!("liaura_bak_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let active_db = dir.join("active.db");
        storage::init_database(&active_db).unwrap();

        let out_dir = dir.join("export");
        let (snap, manifest) =
            create_backup_package(&active_db, &out_dir, "12D3KooWOrigin", 1700000000000).unwrap();
        assert!(snap.exists());
        assert!(manifest.exists());

        let restored_db = dir.join("restored.db");
        restore_backup_package(&snap, &manifest, &restored_db)
            .expect("Backup íntegro deve restaurar");
        assert!(restored_db.exists());

        // Adultera o snapshot
        std::fs::write(&snap, b"corrupted").unwrap();
        assert!(restore_backup_package(&snap, &manifest, &restored_db).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
