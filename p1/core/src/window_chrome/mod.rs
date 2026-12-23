//! Appearance only. No session, member, archive, tray or close authority.
mod policy;

use healthdesk::{error_codes as ec, CommandResult};
use serde::{Deserialize, Serialize};
use tauri::WebviewWindow;

#[derive(Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Surface {
    Auth,
    Workspace,
}

/// DWM success means the preference was accepted, not a measured corner radius.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Appearance {
    #[cfg(windows)]
    SystemRounded,
    #[cfg(all(windows, feature = "auth-region-candidate"))]
    CustomRounded,
    #[cfg(windows)]
    Rectangular,
    SystemDefault,
}

pub(crate) fn prepare_hidden_auth(window: &WebviewWindow) {
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());
    if let Some(monitor) = monitor {
        let area = monitor.work_area();
        if let Some((x, y, w, h)) = policy::auth_frame(
            (area.position.x, area.position.y),
            (area.size.width, area.size.height),
            monitor.scale_factor(),
        ) {
            let _ = window.set_size(tauri::PhysicalSize::new(w, h));
            let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
        }
    }
    // No region exists on first launch. A compositor/monitor failure must not
    // prevent login: fall back to the opaque, centered window in tauri.conf.
    let _ = healthdesk::command_result("prepare_hidden_auth", apply(window, Surface::Auth));
}

// Dispatch explicitly to the HWND owner thread. Only the invoking main
// webview's own handle is used; no target label, HWND, radius or bounds in IPC.
#[tauri::command]
pub(crate) async fn set_window_surface(
    window: WebviewWindow,
    surface: Surface,
) -> CommandResult<Appearance> {
    let (tx, mut rx) = tauri::async_runtime::channel(1);
    let owner = window.clone();
    let dispatched = window.run_on_main_thread(move || {
        let _ = tx.try_send(apply(&owner, surface));
    });
    let result = if dispatched.is_err() {
        Err(ec::APP_WINDOW_UNAVAILABLE)
    } else {
        rx.recv().await.unwrap_or(Err(ec::APP_WINDOW_UNAVAILABLE))
    };
    healthdesk::command_result("set_window_surface", result)
}

fn apply(window: &WebviewWindow, surface: Surface) -> healthdesk::Result<Appearance> {
    if window.label() != super::MAIN_WINDOW {
        return Err(ec::APP_WINDOW_UNAVAILABLE);
    }
    #[cfg(windows)]
    {
        let hwnd = window.hwnd().map_err(|_| ec::APP_WINDOW_UNAVAILABLE)?.0;
        win::apply(hwnd, surface, |enabled| window.set_shadow(enabled).is_ok())
            .map_err(|_| ec::APP_WINDOW_UNAVAILABLE)
    }
    #[cfg(not(windows))]
    {
        let _ = surface;
        Ok(Appearance::SystemDefault)
    }
}

#[cfg(windows)]
mod win;

#[cfg(test)]
#[path = "config_tests.rs"]
mod config_tests;
