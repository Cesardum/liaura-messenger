use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    AppHandle, Manager,
};

pub fn should_suppress_notification(local_status: &str, is_blocked: bool) -> bool {
    is_blocked || local_status.trim().eq_ignore_ascii_case("busy")
}

pub(crate) fn restore_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

pub fn setup_tray(app: &AppHandle) -> Result<(), String> {
    let open_item = MenuItemBuilder::with_id("tray_open", "Abrir LiAura Messenger")
        .build(app)
        .map_err(|e| format!("Falha ao criar item Abrir: {e}"))?;
    let quit_item = MenuItemBuilder::with_id("tray_quit", "Sair completamente")
        .build(app)
        .map_err(|e| format!("Falha ao criar item Sair: {e}"))?;

    let menu = MenuBuilder::new(app)
        .items(&[&open_item, &quit_item])
        .build()
        .map_err(|e| format!("Falha ao construir menu da bandeja: {e}"))?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("LiAura Messenger")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "tray_open" => restore_main_window(app),
            "tray_quit" => {
                app.exit(0);
            }
            _ => {}
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder
        .build(app)
        .map_err(|e| format!("Falha ao registrar bandeja do sistema: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suppresses_notifications_for_busy_or_blocked() {
        assert!(should_suppress_notification("busy", false));
        assert!(should_suppress_notification("online", true));
        assert!(!should_suppress_notification("online", false));
    }
}
