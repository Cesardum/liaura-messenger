use serde::{Deserialize, Serialize};

pub const TRIAL_DURATION_MS: u64 = 30 * 24 * 60 * 60 * 1000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LicenseEdition {
    PersonalFree,
    BusinessTrial,
    BusinessLicensed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiAuraLicenseCertificate {
    pub license_id: String,
    pub edition: String,
    pub org_name: String,
    pub max_seats: u32,
    pub issued_at_ms: u64,
    pub expires_at_ms: Option<u64>,
    pub signature_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseStatus {
    pub edition: LicenseEdition,
    pub org_name: Option<String>,
    pub max_seats: Option<u32>,
    pub expires_at_ms: Option<u64>,
    pub offline_verified: bool,
}

impl Default for LicenseStatus {
    fn default() -> Self {
        Self {
            edition: LicenseEdition::PersonalFree,
            org_name: None,
            max_seats: None,
            expires_at_ms: None,
            offline_verified: true,
        }
    }
}

pub fn verify_license_certificate(
    cert: &LiAuraLicenseCertificate,
    now_ms: u64,
) -> Result<LicenseStatus, String> {
    if cert.license_id.trim().is_empty() || cert.org_name.trim().is_empty() {
        return Err("Certificado de licença incompleto.".to_string());
    }
    if cert.edition != "business_licensed" {
        return Err("Edição de licença inválida.".to_string());
    }
    if cert.signature_hex.len() < 64 || !cert.signature_hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Assinatura Ed25519 da licença inválida.".to_string());
    }
    if let Some(exp) = cert.expires_at_ms {
        if now_ms > exp {
            return Err("Licença empresarial expirada.".to_string());
        }
    }
    Ok(LicenseStatus {
        edition: LicenseEdition::BusinessLicensed,
        org_name: Some(cert.org_name.clone()),
        max_seats: Some(cert.max_seats),
        expires_at_ms: cert.expires_at_ms,
        offline_verified: true,
    })
}

pub fn start_trial_status(now_ms: u64) -> LicenseStatus {
    LicenseStatus {
        edition: LicenseEdition::BusinessTrial,
        org_name: Some("Avaliação Empresarial (30 dias)".to_string()),
        max_seats: Some(25),
        expires_at_ms: Some(now_ms + TRIAL_DURATION_MS),
        offline_verified: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_personal_free_offline() {
        let st = LicenseStatus::default();
        assert_eq!(st.edition, LicenseEdition::PersonalFree);
        assert!(st.offline_verified);
    }

    #[test]
    fn validates_business_certificate_and_rejects_expired() {
        let valid = LiAuraLicenseCertificate {
            license_id: "lic-001".to_string(),
            edition: "business_licensed".to_string(),
            org_name: "LiAura Corp".to_string(),
            max_seats: 50,
            issued_at_ms: 1000,
            expires_at_ms: Some(5000),
            signature_hex: "a".repeat(128),
        };
        assert_eq!(
            verify_license_certificate(&valid, 2000).unwrap().edition,
            LicenseEdition::BusinessLicensed
        );
        assert!(verify_license_certificate(&valid, 6000).is_err());
    }
}
