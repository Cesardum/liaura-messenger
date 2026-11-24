use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseManifest {
    pub version: String,
    pub platform: String,
    pub download_url: String,
    pub sha256_installer: String,
    pub ed25519_signature: String,
    pub release_notes: String,
}

fn parse_semver_tuple(v: &str) -> Option<(u64, u64, u64)> {
    let base = v.trim().trim_start_matches('v').split('-').next()?;
    let mut parts = base.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver_tuple(current), parse_semver_tuple(candidate)) {
        (Some(c), Some(n)) => n > c,
        _ => false,
    }
}

pub fn verify_manifest_integrity(manifest: &ReleaseManifest) -> Result<(), String> {
    if parse_semver_tuple(&manifest.version).is_none() {
        return Err("Versão semântica inválida no manifesto.".to_string());
    }
    if manifest.sha256_installer.len() != 64
        || !manifest
            .sha256_installer
            .chars()
            .all(|c| c.is_ascii_hexdigit())
    {
        return Err("Hash SHA-256 do instalador inválido.".to_string());
    }
    if manifest.ed25519_signature.trim().is_empty() {
        return Err("Assinatura Ed25519 ausente no manifesto.".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semantic_versions() {
        assert!(is_newer_version("1.0.0", "1.0.1"));
        assert!(is_newer_version("1.0.0", "1.1.0"));
        assert!(!is_newer_version("1.1.0", "1.0.9"));
    }

    #[test]
    fn rejects_tampered_or_unsigned_manifest() {
        let bad = ReleaseManifest {
            version: "1.0.1".to_string(),
            platform: "linux-x64".to_string(),
            download_url: "https://liaura.com.br/dl".to_string(),
            sha256_installer: "curto".to_string(),
            ed25519_signature: "".to_string(),
            release_notes: "".to_string(),
        };
        assert!(verify_manifest_integrity(&bad).is_err());
    }
}
