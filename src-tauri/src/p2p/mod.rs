use libp2p::PeerId;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_PAYLOAD_BYTES: usize = 16 * 1024;
pub const LIAURA_MSG_PROTOCOL: &str = "/liaura/msg/1.0.0";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireEnvelope {
    pub message_id: String,
    pub sender_peer_id: String,
    pub recipient_peer_id: String,
    pub timestamp_ms: u64,
    pub payload: String,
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
        };
        assert!(validate_incoming_envelope(&peer_id, &env).is_err());
    }
}
