use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalAccountSummary {
    pub account_id: String,
    pub username: String,
    pub display_name: String,
    pub avatar_data_url: Option<String>,
    pub created_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LocalAccountRecord {
    pub account_id: String,
    pub username: String,
    pub display_name: String,
    pub password_hash: String,
    pub avatar_data_url: Option<String>,
    pub created_at_ms: u64,
}

fn registry_path(base_dir: &Path) -> PathBuf {
    base_dir.join("accounts_registry.json")
}

pub fn account_data_dir(base_dir: &Path, account_id: &str) -> PathBuf {
    base_dir.join("accounts").join(account_id)
}

fn load_records(base_dir: &Path) -> Result<Vec<LocalAccountRecord>, String> {
    let path = registry_path(base_dir);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| format!("Falha ao ler accounts_registry.json: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("Registry de contas corrompido: {e}"))
}

fn save_records(base_dir: &Path, records: &[LocalAccountRecord]) -> Result<(), String> {
    std::fs::create_dir_all(base_dir)
        .map_err(|e| format!("Falha ao criar diretório base de contas: {e}"))?;
    let json = serde_json::to_string_pretty(records)
        .map_err(|e| format!("Falha ao serializar contas: {e}"))?;
    std::fs::write(registry_path(base_dir), json)
        .map_err(|e| format!("Falha ao gravar accounts_registry.json: {e}"))?;
    Ok(())
}

pub fn list_local_accounts(base_dir: &Path) -> Result<Vec<LocalAccountSummary>, String> {
    let records = load_records(base_dir)?;
    Ok(records
        .into_iter()
        .map(|r| LocalAccountSummary {
            account_id: r.account_id,
            username: r.username,
            display_name: r.display_name,
            avatar_data_url: r.avatar_data_url,
            created_at_ms: r.created_at_ms,
        })
        .collect())
}

pub fn register_local_account(
    base_dir: &Path,
    username: &str,
    display_name: &str,
    password: &str,
    now_ms: u64,
) -> Result<LocalAccountSummary, String> {
    let uname = username.trim();
    if uname.len() < 3 || uname.len() > 32 {
        return Err("Usuário deve ter entre 3 e 32 caracteres.".to_string());
    }
    if password.len() < 4 {
        return Err("Senha deve ter pelo menos 4 caracteres.".to_string());
    }

    let mut records = load_records(base_dir)?;
    if records
        .iter()
        .any(|r| r.username.eq_ignore_ascii_case(uname))
    {
        return Err("Já existe uma conta com este nome de usuário.".to_string());
    }

    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| format!("Falha ao gerar hash Argon2id: {e}"))?
        .to_string();

    let account_id = Uuid::new_v4().to_string();
    let dname = if display_name.trim().is_empty() {
        uname.to_string()
    } else {
        display_name.trim().to_string()
    };

    let acc_dir = account_data_dir(base_dir, &account_id);
    std::fs::create_dir_all(&acc_dir)
        .map_err(|e| format!("Falha ao criar diretório da conta: {e}"))?;

    let rec = LocalAccountRecord {
        account_id: account_id.clone(),
        username: uname.to_string(),
        display_name: dname.clone(),
        password_hash,
        avatar_data_url: None,
        created_at_ms: now_ms,
    };
    records.push(rec);
    save_records(base_dir, &records)?;

    Ok(LocalAccountSummary {
        account_id,
        username: uname.to_string(),
        display_name: dname,
        avatar_data_url: None,
        created_at_ms: now_ms,
    })
}

pub fn verify_local_login(
    base_dir: &Path,
    username: &str,
    password: &str,
) -> Result<LocalAccountSummary, String> {
    let uname = username.trim();
    let records = load_records(base_dir)?;
    let rec = records
        .into_iter()
        .find(|r| r.username.eq_ignore_ascii_case(uname))
        .ok_or_else(|| "Usuário ou senha inválidos.".to_string())?;

    let parsed =
        PasswordHash::new(&rec.password_hash).map_err(|_| "Hash de senha inválido.".to_string())?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| "Usuário ou senha inválidos.".to_string())?;

    Ok(LocalAccountSummary {
        account_id: rec.account_id,
        username: rec.username,
        display_name: rec.display_name,
        avatar_data_url: rec.avatar_data_url,
        created_at_ms: rec.created_at_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_multiple_isolated_accounts_and_verifies_argon2() {
        let dir = std::env::temp_dir().join(format!("liaura_acc_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);

        let a1 = register_local_account(&dir, "turno_manha", "Ana Manhã", "segredo1", 1000)
            .expect("Conta 1 deve ser criada");
        let a2 = register_local_account(&dir, "turno_tarde", "Bruno Tarde", "segredo2", 2000)
            .expect("Conta 2 deve ser criada");

        assert_ne!(a1.account_id, a2.account_id);
        assert_ne!(
            account_data_dir(&dir, &a1.account_id),
            account_data_dir(&dir, &a2.account_id)
        );
        assert_eq!(list_local_accounts(&dir).unwrap().len(), 2);

        assert!(verify_local_login(&dir, "turno_manha", "segredo1").is_ok());
        assert!(verify_local_login(&dir, "turno_manha", "errada").is_err());

        let kp1 = crate::identity::load_or_create_keypair(&account_data_dir(&dir, &a1.account_id))
            .expect("Keypair conta 1");
        let kp2 = crate::identity::load_or_create_keypair(&account_data_dir(&dir, &a2.account_id))
            .expect("Keypair conta 2");
        assert_ne!(
            libp2p::PeerId::from(kp1.public()),
            libp2p::PeerId::from(kp2.public())
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
