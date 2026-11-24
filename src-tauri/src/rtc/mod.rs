use serde::{Deserialize, Serialize};

pub const LIAURA_RTC_SIGNAL_PROTOCOL: &str = "/liaura/rtc-signal/1.0.0";
pub const MAX_VOICE_CLIP_BYTES: usize = 512 * 1024; // 512 KB (~60s opus/webm)

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallState {
    Idle,
    Ringing,
    Connected,
    Ended,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum RtcSignal {
    CallOffer {
        call_id: String,
        sdp: String,
        with_video: bool,
    },
    CallAnswer {
        call_id: String,
        sdp: String,
        accepted: bool,
    },
    IceCandidate {
        call_id: String,
        candidate: String,
    },
    CallHangup {
        call_id: String,
        reason: String,
    },
}

pub fn should_accept_call_offer(local_status: &str, is_blocked: bool) -> Result<(), String> {
    if is_blocked {
        return Err("blocked".to_string());
    }
    if local_status.trim().eq_ignore_ascii_case("busy") {
        return Err("busy".to_string());
    }
    Ok(())
}

/// Restringe candidatos ICE à rede local (`typ host`), sem depender de STUN/TURN externos.
pub fn is_lan_ice_candidate(candidate_sdp: &str) -> bool {
    candidate_sdp.contains("typ host")
}

pub fn transition_call_state(current: CallState, next: CallState) -> Result<CallState, String> {
    match (current, next) {
        (CallState::Idle, CallState::Ringing)
        | (CallState::Ringing, CallState::Connected)
        | (CallState::Ringing, CallState::Ended)
        | (CallState::Connected, CallState::Ended)
        | (CallState::Ended, CallState::Idle) => Ok(next),
        _ => Err(format!("Transição inválida de {current:?} para {next:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_call_state_machine() {
        let s1 = transition_call_state(CallState::Idle, CallState::Ringing).unwrap();
        let s2 = transition_call_state(s1, CallState::Connected).unwrap();
        let s3 = transition_call_state(s2, CallState::Ended).unwrap();
        assert_eq!(s3, CallState::Ended);
        assert!(transition_call_state(CallState::Idle, CallState::Connected).is_err());
    }

    #[test]
    fn blocks_or_rejects_busy_call_offers() {
        assert_eq!(
            should_accept_call_offer("online", true).unwrap_err(),
            "blocked"
        );
        assert_eq!(should_accept_call_offer("busy", false).unwrap_err(), "busy");
        assert!(should_accept_call_offer("online", false).is_ok());
    }

    #[test]
    fn filters_ice_candidates_to_lan_host() {
        assert!(is_lan_ice_candidate(
            "candidate:1 1 udp 2122260223 192.168.1.10 50000 typ host"
        ));
        assert!(!is_lan_ice_candidate(
            "candidate:2 1 udp 1686052607 203.0.113.1 50001 typ srflx"
        ));
    }
}
