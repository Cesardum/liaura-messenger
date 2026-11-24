use crate::{
    file_transfer::sanitize_filename,
    p2p::{now_ms, validate_incoming_envelope, WireEnvelope, MAX_PAYLOAD_BYTES},
    presence::effective_outbound_status,
    rtc::should_accept_call_offer,
    tray::should_suppress_notification,
};
use libp2p::{identity::Keypair, PeerId};

#[test]
fn adversarial_rejects_peer_id_spoofing() {
    let real_peer = PeerId::from(Keypair::generate_ed25519().public());
    let env = WireEnvelope {
        message_id: "adv-1".to_string(),
        sender_peer_id: "12D3KooWAttacker".to_string(),
        recipient_peer_id: "12D3KooWVictim".to_string(),
        timestamp_ms: now_ms(),
        payload: "spoof".to_string(),
        kind: "chat".to_string(),
        profile_name: None,
        profile_message: None,
        profile_status: None,
        profile_avatar: None,
        ..Default::default()
    };
    assert!(validate_incoming_envelope(&real_peer, &env).is_err());
}

#[test]
fn adversarial_rejects_oversized_payload() {
    let peer = PeerId::from(Keypair::generate_ed25519().public());
    let env = WireEnvelope {
        message_id: "adv-2".to_string(),
        sender_peer_id: peer.to_string(),
        recipient_peer_id: "12D3KooWVictim".to_string(),
        timestamp_ms: now_ms(),
        payload: "X".repeat(MAX_PAYLOAD_BYTES + 1),
        kind: "chat".to_string(),
        profile_name: None,
        profile_message: None,
        profile_status: None,
        profile_avatar: None,
        ..Default::default()
    };
    assert!(validate_incoming_envelope(&peer, &env).is_err());
}

#[test]
fn adversarial_blocks_path_traversal_and_blocked_peers() {
    let sanitized = sanitize_filename("..\\..\\Windows\\System32\\cmd.exe").unwrap();
    assert!(!sanitized.contains(".."));
    assert!(!sanitized.contains('\\'));
    assert!(should_accept_call_offer("online", true).is_err());
    assert!(should_suppress_notification("online", true));
    assert_eq!(effective_outbound_status("invisible"), "offline");
}
