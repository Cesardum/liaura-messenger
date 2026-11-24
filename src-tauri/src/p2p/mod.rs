use libp2p::PeerId;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_PAYLOAD_BYTES: usize = 512 * 1024;
pub const LIAURA_MSG_PROTOCOL: &str = "/liaura/msg/1.0.0";
pub const NUDGE_COOLDOWN_MS: u64 = 15_000;

#[derive(Debug, Default)]
pub struct NudgeRateLimiter {
    last_sent_ms: HashMap<String, u64>,
}

impl NudgeRateLimiter {
    pub fn check_and_record(&mut self, peer_id: &str, now: u64) -> Result<(), String> {
        if let Some(&prev) = self.last_sent_ms.get(peer_id) {
            if now.saturating_sub(prev) < NUDGE_COOLDOWN_MS {
                return Err("Aguarde 15 segundos antes de chamar a atenção novamente.".to_string());
            }
        }
        self.last_sent_ms.insert(peer_id.to_string(), now);
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WireEnvelope {
    pub message_id: String,
    pub sender_peer_id: String,
    pub recipient_peer_id: String,
    pub timestamp_ms: u64,
    pub payload: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default)]
    pub profile_name: Option<String>,
    #[serde(default)]
    pub profile_message: Option<String>,
    #[serde(default)]
    pub profile_status: Option<String>,
    #[serde(default)]
    pub profile_avatar: Option<String>,
    #[serde(default)]
    pub transfer_id: Option<String>,
    #[serde(default)]
    pub file_name: Option<String>,
    #[serde(default)]
    pub file_mime: Option<String>,
    #[serde(default)]
    pub file_size: Option<u64>,
    #[serde(default)]
    pub total_chunks: Option<u32>,
    #[serde(default)]
    pub chunk_index: Option<u32>,
    #[serde(default)]
    pub chunk_data_base64: Option<String>,
    #[serde(default)]
    pub file_sha256: Option<String>,
}

fn default_kind() -> String {
    "chat".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireAck {
    pub message_id: String,
    pub accepted: bool,
    pub received_at_ms: u64,
    pub reason: Option<String>,
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Valida integridade do envelope e impede falsificação de remetente (anti-spoofing).
pub fn validate_incoming_envelope(
    authenticated_peer: &PeerId,
    envelope: &WireEnvelope,
) -> Result<(), String> {
    let auth_id = authenticated_peer.to_string();
    if envelope.sender_peer_id != auth_id {
        return Err(format!(
            "Spoofing detectado: sender_peer_id ({}) diverge do PeerId Noise ({auth_id})",
            envelope.sender_peer_id
        ));
    }
    if envelope.payload.trim().is_empty() {
        return Err("Payload vazio não permitido.".to_string());
    }
    if envelope.payload.len() > MAX_PAYLOAD_BYTES {
        return Err("Payload excede o limite máximo permitido.".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use libp2p::identity::Keypair;

    #[test]
    fn accepts_valid_envelope_from_authenticated_peer() {
        let key = Keypair::generate_ed25519();
        let peer_id = PeerId::from(key.public());
        let env = WireEnvelope {
            message_id: "msg-1".to_string(),
            sender_peer_id: peer_id.to_string(),
            recipient_peer_id: "12D3KooWDest".to_string(),
            timestamp_ms: now_ms(),
            payload: "Olá via Noise!".to_string(),
            kind: "chat".to_string(),
            profile_name: None,
            profile_message: None,
            profile_status: None,
            profile_avatar: None,
            ..Default::default()
        };
        assert!(validate_incoming_envelope(&peer_id, &env).is_ok());
    }

    #[test]
    fn rejects_spoofed_sender_peer_id() {
        let key = Keypair::generate_ed25519();
        let peer_id = PeerId::from(key.public());
        let env = WireEnvelope {
            message_id: "msg-2".to_string(),
            sender_peer_id: "12D3KooWFalso".to_string(),
            recipient_peer_id: "12D3KooWDest".to_string(),
            timestamp_ms: now_ms(),
            payload: "Tentativa de spoofing".to_string(),
            kind: "chat".to_string(),
            profile_name: None,
            profile_message: None,
            profile_status: None,
            profile_avatar: None,
            ..Default::default()
        };
        let err = validate_incoming_envelope(&peer_id, &env).unwrap_err();
        assert!(err.contains("Spoofing detectado"));
    }

    #[test]
    fn rejects_empty_payload() {
        let key = Keypair::generate_ed25519();
        let peer_id = PeerId::from(key.public());
        let env = WireEnvelope {
            message_id: "msg-3".to_string(),
            sender_peer_id: peer_id.to_string(),
            recipient_peer_id: "12D3KooWDest".to_string(),
            timestamp_ms: now_ms(),
            payload: "   ".to_string(),
            kind: "chat".to_string(),
            profile_name: None,
            profile_message: None,
            profile_status: None,
            profile_avatar: None,
            ..Default::default()
        };
        assert!(validate_incoming_envelope(&peer_id, &env).is_err());
    }

    #[test]
    fn enforces_nudge_15s_cooldown() {
        let mut limiter = NudgeRateLimiter::default();
        assert!(limiter.check_and_record("peer-1", 100_000).is_ok());
        assert!(limiter.check_and_record("peer-1", 105_000).is_err());
        assert!(limiter.check_and_record("peer-1", 116_000).is_ok());
    }
}
