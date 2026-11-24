use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresenceUpdate {
    pub peer_id: String,
    pub status: String,
    pub display_name: String,
    pub personal_message: String,
    pub timestamp_ms: u64,
}

/// Regra estrita de invisibilidade: quando o usuário local está `invisible`,
/// anuncia `offline` para pares remotos sem vazar presença ativa.
pub fn effective_outbound_status(local_status: &str) -> String {
    if local_status.trim().eq_ignore_ascii_case("invisible") {
        "offline".to_string()
    } else {
        local_status.trim().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_presence_when_invisible() {
        assert_eq!(effective_outbound_status("invisible"), "offline");
        assert_eq!(effective_outbound_status("online"), "online");
        assert_eq!(effective_outbound_status("busy"), "busy");
        assert_eq!(effective_outbound_status("away"), "away");
    }
}
