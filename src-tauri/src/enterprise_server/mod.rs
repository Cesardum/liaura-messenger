use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryEntry {
    pub peer_id: String,
    pub display_name: String,
    pub dept_id: String,
    pub job_title: String,
    pub extension_code: Option<String>,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterNodeRequest {
    pub enrollment_token: String,
    pub entry: DirectoryEntry,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEvent {
    pub actor_peer_id: String,
    pub action: String,
    pub timestamp_ms: u64,
}

#[derive(Clone)]
pub struct EnterpriseServerState {
    pub enrollment_token: String,
    pub directory: Arc<RwLock<Vec<DirectoryEntry>>>,
    pub audit_logs: Arc<RwLock<Vec<AuditLogEvent>>>,
}

pub fn validate_enterprise_server_url(raw_url: &str) -> Result<String, String> {
    let trimmed = raw_url.trim();
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err("URL do servidor empresarial deve iniciar com http:// ou https://".to_string());
    }
    if trimmed.contains('@') || trimmed.contains(' ') {
        return Err("URL do servidor empresarial contém caracteres não permitidos.".to_string());
    }
    Ok(trimmed.trim_end_matches('/').to_string())
}

pub async fn start_optional_enterprise_server(
    bind_addr: &str,
    enrollment_token: String,
) -> Result<(String, EnterpriseServerState), String> {
    let listener = TcpListener::bind(bind_addr)
        .await
        .map_err(|e| format!("Falha ao iniciar servidor empresarial: {e}"))?;
    let local_addr = listener
        .local_addr()
        .map_err(|e| format!("Falha ao obter endereço local: {e}"))?
        .to_string();

    let state = EnterpriseServerState {
        enrollment_token,
        directory: Arc::new(RwLock::new(Vec::new())),
        audit_logs: Arc::new(RwLock::new(Vec::new())),
    };
    let state_loop = state.clone();

    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let st = state_loop.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 16384];
                let Ok(n) = socket.read(&mut buf).await else {
                    return;
                };
                let req_str = String::from_utf8_lossy(&buf[..n]);
                let mut lines = req_str.lines();
                let first_line = lines.next().unwrap_or("");
                let body = req_str.split("\r\n\r\n").nth(1).unwrap_or("");

                let (status_line, resp_body) = if first_line
                    .starts_with("POST /api/v1/org/register-node")
                {
                    match serde_json::from_str::<RegisterNodeRequest>(body) {
                        Ok(req) if req.enrollment_token == st.enrollment_token => {
                            if let Ok(mut dir) = st.directory.write() {
                                dir.retain(|e| e.peer_id != req.entry.peer_id);
                                dir.push(req.entry);
                            }
                            ("200 OK", "{\"ok\":true}".to_string())
                        }
                        Ok(_) => (
                            "401 Unauthorized",
                            "{\"error\":\"Token inválido\"}".to_string(),
                        ),
                        Err(_) => (
                            "400 Bad Request",
                            "{\"error\":\"JSON inválido\"}".to_string(),
                        ),
                    }
                } else if first_line.starts_with("GET /api/v1/org/directory") {
                    let list = st.directory.read().map(|g| g.clone()).unwrap_or_default();
                    let json = serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string());
                    ("200 OK", json)
                } else if first_line.starts_with("POST /api/v1/org/audit-log") {
                    if let Ok(evt) = serde_json::from_str::<AuditLogEvent>(body) {
                        if let Ok(mut logs) = st.audit_logs.write() {
                            logs.push(evt);
                        }
                        ("200 OK", "{\"ok\":true}".to_string())
                    } else {
                        (
                            "400 Bad Request",
                            "{\"error\":\"JSON inválido\"}".to_string(),
                        )
                    }
                } else {
                    (
                        "404 Not Found",
                        "{\"error\":\"Rota não encontrada\"}".to_string(),
                    )
                };

                let response = format!(
                    "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp_body}",
                    resp_body.len()
                );
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });

    Ok((local_addr, state))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpStream;

    async fn send_raw_http(addr: &str, raw: &str) -> String {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream.write_all(raw.as_bytes()).await.unwrap();
        let mut resp = Vec::new();
        stream.read_to_end(&mut resp).await.unwrap();
        String::from_utf8_lossy(&resp).to_string()
    }

    #[tokio::test]
    async fn registers_node_with_valid_token_and_rejects_invalid() {
        let (addr, _st) =
            start_optional_enterprise_server("127.0.0.1:0", "CORP-SECRET".to_string())
                .await
                .unwrap();

        let bad_body = r#"{"enrollment_token":"WRONG","entry":{"peer_id":"p1","display_name":"A","dept_id":"d1","job_title":"Dev","extension_code":null,"role":"member"}}"#;
        let bad_req = format!(
            "POST /api/v1/org/register-node HTTP/1.1\r\nHost: {addr}\r\nContent-Length: {}\r\n\r\n{bad_body}",
            bad_body.len()
        );
        let bad_resp = send_raw_http(&addr, &bad_req).await;
        assert!(bad_resp.starts_with("HTTP/1.1 401 Unauthorized"));

        let ok_body = r#"{"enrollment_token":"CORP-SECRET","entry":{"peer_id":"p1","display_name":"Ana","dept_id":"d1","job_title":"Dev","extension_code":"101","role":"member"}}"#;
        let ok_req = format!(
            "POST /api/v1/org/register-node HTTP/1.1\r\nHost: {addr}\r\nContent-Length: {}\r\n\r\n{ok_body}",
            ok_body.len()
        );
        let ok_resp = send_raw_http(&addr, &ok_req).await;
        assert!(ok_resp.starts_with("HTTP/1.1 200 OK"));

        let dir_req = format!("GET /api/v1/org/directory HTTP/1.1\r\nHost: {addr}\r\n\r\n");
        let dir_resp = send_raw_http(&addr, &dir_req).await;
        assert!(dir_resp.contains("Ana"));
    }

    #[test]
    fn validates_enterprise_urls() {
        assert!(validate_enterprise_server_url("http://192.168.1.50:8080/").is_ok());
        assert!(validate_enterprise_server_url("ftp://evil.local").is_err());
    }
}
