use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

#[derive(Debug, Clone, Serialize)]
pub struct WindowOpenResult {
    pub label: String,
    pub created: bool,
}

/// Valida o identificador da janela secundária para evitar caracteres inválidos ou path traversal.
pub fn sanitize_window_id(raw_id: &str) -> Result<String, String> {
    let trimmed = raw_id.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return Err("Identificador de janela inválido.".to_string());
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("Identificador de janela contém caracteres não permitidos.".to_string());
    }
    Ok(format!("chat-{trimmed}"))
}

/// Abre uma janela secundária independente ou foca a existente, evitando duplicação.
pub fn open_or_focus_secondary_window(
    app: &AppHandle,
    window_id: &str,
    title: &str,
) -> Result<WindowOpenResult, String> {
    let label = sanitize_window_id(window_id)?;

    if let Some(existing) = app.get_webview_window(&label) {
        existing
            .set_focus()
            .map_err(|e| format!("Falha ao focar janela existente: {e}"))?;
        let _ = app.emit("window-registry-changed", list_open_windows(app));
        return Ok(WindowOpenResult {
            label,
            created: false,
        });
    }

    let safe_title = if title.trim().is_empty() {
        "LiAura Messenger — Janela Secundária"
    } else {
        title.trim()
    };

    let url = WebviewUrl::App(format!("index.html?window={label}").into());
    WebviewWindowBuilder::new(app, &label, url)
        .title(safe_title)
        .inner_size(460.0, 560.0)
        .min_inner_size(380.0, 440.0)
        .resizable(true)
        .center()
        .build()
        .map_err(|e| format!("Falha ao criar janela secundária: {e}"))?;

    let _ = app.emit("window-registry-changed", list_open_windows(app));

    Ok(WindowOpenResult {
        label,
        created: true,
    })
}

pub fn list_open_windows(app: &AppHandle) -> Vec<String> {
    let mut labels: Vec<String> = app.webview_windows().keys().cloned().collect();
    labels.sort();
    labels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_window_ids() {
        assert!(sanitize_window_id("").is_err());
        assert!(sanitize_window_id("../etc").is_err());
        assert!(sanitize_window_id("janela valida").is_err());
        assert_eq!(
            sanitize_window_id("prova_01").unwrap(),
            "chat-prova_01".to_string()
        );
    }
}
