use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Organization {
    pub org_id: String,
    pub name: String,
    pub tax_id: Option<String>,
    pub mode: String,
    pub created_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Department {
    pub dept_id: String,
    pub org_id: String,
    pub name: String,
    pub description: String,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactOrgAssignment {
    pub peer_id: String,
    pub dept_id: String,
    pub job_title: String,
    pub extension_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnterprisePolicies {
    pub allow_file_transfer: bool,
    pub max_file_size_mb: u64,
    pub blocked_file_extensions: Vec<String>,
    pub allow_voice_and_video: bool,
    pub allow_external_lan_peers: bool,
    pub retention_days: u32,
}

impl Default for EnterprisePolicies {
    fn default() -> Self {
        Self {
            allow_file_transfer: true,
            max_file_size_mb: 100,
            blocked_file_extensions: vec![
                ".exe".to_string(),
                ".bat".to_string(),
                ".cmd".to_string(),
                ".ps1".to_string(),
                ".vbs".to_string(),
            ],
            allow_voice_and_video: true,
            allow_external_lan_peers: true,
            retention_days: 90,
        }
    }
}

pub fn can_update_policies(role: &str) -> bool {
    role.trim().eq_ignore_ascii_case("admin")
}

pub fn enforce_file_policy(
    policies: &EnterprisePolicies,
    file_name: &str,
    file_size_bytes: u64,
) -> Result<(), String> {
    if !policies.allow_file_transfer {
        return Err(
            "Transferência de arquivos desabilitada pela política empresarial.".to_string(),
        );
    }
    let max_bytes = policies.max_file_size_mb * 1024 * 1024;
    if file_size_bytes > max_bytes {
        return Err(
            "Arquivo excede o tamanho máximo permitido pela política empresarial.".to_string(),
        );
    }
    let lower = file_name.trim().to_lowercase();
    for ext in &policies.blocked_file_extensions {
        if lower.ends_with(&ext.to_lowercase()) {
            return Err(format!(
                "Extensão bloqueada pela política empresarial: {ext}"
            ));
        }
    }
    Ok(())
}

pub fn init_enterprise_tables(db_path: &Path) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS organizations (
            org_id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            tax_id TEXT,
            mode TEXT NOT NULL,
            created_at_ms INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS departments (
            dept_id TEXT PRIMARY KEY,
            org_id TEXT NOT NULL,
            name TEXT NOT NULL,
            description TEXT NOT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS contact_org_assignments (
            peer_id TEXT PRIMARY KEY,
            dept_id TEXT NOT NULL,
            job_title TEXT NOT NULL,
            extension_code TEXT
        );",
    )
    .map_err(|e| format!("Falha ao criar tabelas empresariais: {e}"))?;
    Ok(())
}

pub fn upsert_organization(db_path: &Path, org: &Organization) -> Result<(), String> {
    init_enterprise_tables(db_path)?;
    if org.mode != "lan_peer" && org.mode != "managed_server" {
        return Err("Modo organizacional inválido (use lan_peer ou managed_server).".to_string());
    }
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "INSERT INTO organizations (org_id, name, tax_id, mode, created_at_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(org_id) DO UPDATE SET
            name = excluded.name,
            tax_id = excluded.tax_id,
            mode = excluded.mode",
        params![
            org.org_id,
            org.name.trim(),
            org.tax_id,
            org.mode,
            org.created_at_ms as i64
        ],
    )
    .map_err(|e| format!("Falha ao salvar organização: {e}"))?;
    Ok(())
}

pub fn get_organization(db_path: &Path) -> Result<Option<Organization>, String> {
    init_enterprise_tables(db_path)?;
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare("SELECT org_id, name, tax_id, mode, created_at_ms FROM organizations LIMIT 1")
        .map_err(|e| format!("Falha ao preparar consulta organização: {e}"))?;
    let mut rows = stmt
        .query([])
        .map_err(|e| format!("Falha ao consultar organização: {e}"))?;
    if let Some(row) = rows
        .next()
        .map_err(|e| format!("Erro ao ler organização: {e}"))?
    {
        let ts: i64 = row.get(4).map_err(|e| format!("Erro ts: {e}"))?;
        Ok(Some(Organization {
            org_id: row.get(0).map_err(|e| format!("Erro org_id: {e}"))?,
            name: row.get(1).map_err(|e| format!("Erro name: {e}"))?,
            tax_id: row.get(2).map_err(|e| format!("Erro tax_id: {e}"))?,
            mode: row.get(3).map_err(|e| format!("Erro mode: {e}"))?,
            created_at_ms: ts.max(0) as u64,
        }))
    } else {
        Ok(None)
    }
}

pub fn create_department(db_path: &Path, dept: &Department) -> Result<(), String> {
    init_enterprise_tables(db_path)?;
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "INSERT OR REPLACE INTO departments (dept_id, org_id, name, description, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            dept.dept_id,
            dept.org_id,
            dept.name.trim(),
            dept.description.trim(),
            dept.sort_order
        ],
    )
    .map_err(|e| format!("Falha ao criar departamento: {e}"))?;
    Ok(())
}

pub fn list_departments(db_path: &Path, org_id: &str) -> Result<Vec<Department>, String> {
    init_enterprise_tables(db_path)?;
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT dept_id, org_id, name, description, sort_order
             FROM departments WHERE org_id = ?1 ORDER BY sort_order ASC, name ASC",
        )
        .map_err(|e| format!("Falha ao preparar consulta departamentos: {e}"))?;
    let rows = stmt
        .query_map(params![org_id], |row| {
            Ok(Department {
                dept_id: row.get(0)?,
                org_id: row.get(1)?,
                name: row.get(2)?,
                description: row.get(3)?,
                sort_order: row.get(4)?,
            })
        })
        .map_err(|e| format!("Falha ao listar departamentos: {e}"))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| format!("Erro ao ler departamento: {e}"))?);
    }
    Ok(out)
}

pub fn assign_contact_department(
    db_path: &Path,
    assignment: &ContactOrgAssignment,
) -> Result<(), String> {
    init_enterprise_tables(db_path)?;
    let conn = Connection::open(db_path).map_err(|e| format!("Falha ao abrir SQLite: {e}"))?;
    conn.execute(
        "INSERT OR REPLACE INTO contact_org_assignments (peer_id, dept_id, job_title, extension_code)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            assignment.peer_id,
            assignment.dept_id,
            assignment.job_title.trim(),
            assignment.extension_code
        ],
    )
    .map_err(|e| format!("Falha ao associar contato ao departamento: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_org_departments_and_assigns_contact() {
        let dir = std::env::temp_dir().join(format!("liaura_ent_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("ent.db");

        let org = Organization {
            org_id: "org-1".to_string(),
            name: "LiAura Corp".to_string(),
            tax_id: Some("00.000.000/0001-00".to_string()),
            mode: "lan_peer".to_string(),
            created_at_ms: 1700000000000,
        };
        upsert_organization(&db, &org).unwrap();
        assert_eq!(get_organization(&db).unwrap().unwrap().name, "LiAura Corp");

        let dept = Department {
            dept_id: "dept-ti".to_string(),
            org_id: "org-1".to_string(),
            name: "TI".to_string(),
            description: "Tecnologia".to_string(),
            sort_order: 1,
        };
        create_department(&db, &dept).unwrap();
        assert_eq!(list_departments(&db, "org-1").unwrap().len(), 1);

        assign_contact_department(
            &db,
            &ContactOrgAssignment {
                peer_id: "12D3KooWColab".to_string(),
                dept_id: "dept-ti".to_string(),
                job_title: "Engenheiro".to_string(),
                extension_code: Some("101".to_string()),
            },
        )
        .unwrap();

        let policies = EnterprisePolicies::default();
        assert!(enforce_file_policy(&policies, "malware.exe", 1024).is_err());
        assert!(enforce_file_policy(&policies, "script.bat", 1024).is_err());
        assert!(enforce_file_policy(&policies, "relatorio.pdf", 1024).is_ok());
        assert!(can_update_policies("admin"));
        assert!(!can_update_policies("member"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
