use libp2p::{identity::Keypair, PeerId};
use sha2::{Digest, Sha256};
use std::path::Path;

pub const MAX_AVATAR_BYTES: usize = 128 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedInvite {
    pub peer_id: String,
    pub fingerprint: String,
    pub hint_addr: Option<String>,
}

/// Carrega o Keypair Ed25519 persistido ou gera e salva um novo fora do repositório.
pub fn load_or_create_keypair(data_dir: &Path) -> Result<Keypair, String> {
    if let Ok(seed) = std::env::var("LIAURA_IDENTITY_SEED") {
        let mut hasher = Sha256::new();
        hasher.update(seed.as_bytes());
        let mut bytes: [u8; 32] = hasher.finalize().into();
        return Keypair::ed25519_from_bytes(&mut bytes)
            .map_err(|e| format!("Falha ao derivar Keypair de seed: {e}"));
    }

    std::fs::create_dir_all(data_dir)
        .map_err(|e| format!("Falha ao criar diretório de identidade: {e}"))?;
    let key_path = data_dir.join("identity.key");

    if key_path.exists() {
        let bytes =
            std::fs::read(&key_path).map_err(|e| format!("Falha ao ler identity.key: {e}"))?;
        return Keypair::from_protobuf_encoding(&bytes)
            .map_err(|e| format!("identity.key corrompida: {e}"));
    }

    let keypair = Keypair::generate_ed25519();
    let encoded = keypair
        .to_protobuf_encoding()
        .map_err(|e| format!("Falha ao codificar Keypair: {e}"))?;
    std::fs::write(&key_path, encoded).map_err(|e| format!("Falha ao gravar identity.key: {e}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600));
    }

    Ok(keypair)
}

pub fn compute_fingerprint(peer_id: &PeerId) -> String {
    let mut hasher = Sha256::new();
    hasher.update(peer_id.to_bytes());
    let digest = hasher.finalize();
    digest[..8].iter().map(|b| format!("{b:02x}")).collect()
}

pub fn build_invite_code(peer_id: &PeerId, hint_addr: Option<&str>) -> String {
    let fp = compute_fingerprint(peer_id);
    match hint_addr {
        Some(addr) if !addr.trim().is_empty() => {
            format!("liaura://invite/{peer_id}?fp={fp}&addr={}", addr.trim())
        }
        _ => format!("liaura://invite/{peer_id}?fp={fp}"),
    }
}

pub fn parse_invite_code(raw: &str) -> Result<ParsedInvite, String> {
    let trimmed = raw.trim();
    let rest = trimmed.strip_prefix("liaura://invite/").ok_or_else(|| {
        "Código de convite inválido (prefixo esperado: liaura://invite/).".to_string()
    })?;
    let (peer_part, query) = rest
        .split_once('?')
        .ok_or_else(|| "Código de convite sem fingerprint.".to_string())?;
    let _: PeerId = peer_part
        .parse()
        .map_err(|_| "PeerId inválido no código de convite.".to_string())?;

    let mut fp = None;
    let mut addr = None;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            match k {
                "fp" => fp = Some(v.to_string()),
                "addr" => addr = Some(v.to_string()),
                _ => {}
            }
        }
    }

    let fingerprint = fp
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Fingerprint ausente.".to_string())?;
    Ok(ParsedInvite {
        peer_id: peer_part.to_string(),
        fingerprint,
        hint_addr: addr,
    })
}

pub fn validate_avatar_data_url(avatar: &Option<String>) -> Result<(), String> {
    if let Some(data) = avatar {
        if data.len() > MAX_AVATAR_BYTES {
            return Err("Avatar excede o limite máximo de 128 KB.".to_string());
        }
        if !data.starts_with("data:image/") {
            return Err("Avatar deve ser uma data URL de imagem válida.".to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_peer_id_across_reloads() {
        let dir = std::env::temp_dir().join(format!("liaura_id_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);

        let kp1 = load_or_create_keypair(&dir).expect("Deve criar identidade");
        let pid1 = PeerId::from(kp1.public());

        let kp2 = load_or_create_keypair(&dir).expect("Deve recarregar identidade");
        let pid2 = PeerId::from(kp2.public());

        assert_eq!(pid1, pid2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn builds_and_parses_invite_code() {
        let kp = Keypair::generate_ed25519();
        let pid = PeerId::from(kp.public());
        let code = build_invite_code(&pid, Some("192.168.1.10:4001"));
        let parsed = parse_invite_code(&code).expect("Deve parsear convite");
        assert_eq!(parsed.peer_id, pid.to_string());
        assert_eq!(parsed.hint_addr.as_deref(), Some("192.168.1.10:4001"));
    }

    #[test]
    fn rejects_oversized_avatar() {
        let big = Some(format!(
            "data:image/png;base64,{}",
            "A".repeat(MAX_AVATAR_BYTES + 1)
        ));
        assert!(validate_avatar_data_url(&big).is_err());
    }
}
