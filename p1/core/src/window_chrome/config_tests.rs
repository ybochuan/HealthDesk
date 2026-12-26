use serde_json::{json, Value};

#[test]
fn main_is_a_single_opaque_hidden_auth_window_with_existing_security() {
    let config: Value = serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
    let windows = config["app"]["windows"].as_array().unwrap();
    assert_eq!(windows.len(), 1);
    let main = &windows[0];
    assert_eq!(main["label"], "main");
    for key in [
        "decorations",
        "transparent",
        "visible",
        "resizable",
        "maximizable",
        "devtools",
        "dragDropEnabled",
    ] {
        assert_eq!(main[key], false, "{key}");
    }
    assert_eq!(main["minimizable"], true);
    assert_eq!(
        (main["width"].as_u64(), main["height"].as_u64()),
        (Some(890), Some(482))
    );
    assert_eq!(config["identifier"], "dev.healthdesk.desktop");
    assert!(config["app"]["security"]["csp"]
        .as_str()
        .unwrap()
        .contains("script-src 'self';"));
}

#[test]
fn capability_is_local_main_only_with_an_explicit_allow_list() {
    let cap: Value =
        serde_json::from_str(include_str!("../../capabilities/main-chrome.json")).unwrap();
    assert_eq!(cap["windows"], json!(["main"]));
    assert!(cap.get("remote").is_none());
    assert!(cap.get("webviews").is_none());
    let values = cap["permissions"].as_array().unwrap();
    let mut expected = vec![
        String::from("core:event:allow-listen"),
        String::from("core:event:allow-unlisten"),
    ];
    for slug in [
        "current-monitor",
        "primary-monitor",
        "is-maximized",
        "is-minimized",
        "is-visible",
        "outer-position",
        "outer-size",
        "inner-size",
        "scale-factor",
        "set-size",
        "set-min-size",
        "set-position",
        "set-resizable",
        "set-maximizable",
        "unmaximize",
        "minimize",
        "toggle-maximize",
        "start-dragging",
        "start-resize-dragging",
        "close",
    ] {
        expected.push(format!("core:window:allow-{slug}"));
    }
    let mut actual: Vec<_> = values.iter().map(|v| v.as_str().unwrap()).collect();
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}
