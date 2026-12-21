//! 命令层错误载荷与结构化失败日志（错误码体系 v1.1 C 阶段）。
use serde::Serialize;

/// 命令拒绝值：稳定的规范码加仅用于关联同一次失败日志的随机追踪号。
/// 序列化形状为 `{ "code": "<规范码>", "traceId": "<32 位小写十六进制>" }`。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: &'static str,
    pub trace_id: String,
    #[serde(skip)]
    pub command: Option<&'static str>,
}

pub type CommandResult<T> = std::result::Result<T, AppError>;

impl AppError {
    pub fn new(code: &'static str) -> Self {
        Self { code, trace_id: new_trace_id(), command: None }
    }
}

impl From<&'static str> for AppError {
    fn from(code: &'static str) -> Self {
        Self::new(code)
    }
}

fn new_trace_id() -> String {
    let mut bytes = [0u8; 16];
    if getrandom::fill(&mut bytes).is_err() {
        // getrandom 在支持的平台不应失败；退化路径仍给出不含内容的随机性。
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        bytes.copy_from_slice(&nanos.to_le_bytes());
    }
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(32);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 15) as usize] as char);
    }
    out
}

/// 结构化失败日志：只含时间、级别、规范码、追踪号和命令名，绝不带请求内容。
pub fn log_error(error: &AppError) {
    let line = serde_json::json!({
        "time": chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        "level": "error",
        "code": error.code,
        "traceId": error.trace_id,
        "command": error.command.unwrap_or(""),
    });
    use std::io::Write;
    let mut stderr = std::io::stderr().lock();
    let _ = writeln!(stderr, "{line}");
}

/// 把内部 `&'static str` 拒绝值包成命令层 `AppError`，并在失败时写一条结构化日志。
pub fn command_result<T>(command: &'static str, result: crate::Result<T>) -> CommandResult<T> {
    result.map_err(|code| {
        let error = AppError { code, trace_id: new_trace_id(), command: Some(command) };
        log_error(&error);
        error
    })
}

pub async fn command_result_async<T>(
    command: &'static str,
    future: impl std::future::Future<Output = crate::Result<T>>,
) -> CommandResult<T> {
    command_result(command, future.await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_error_serializes_only_code_and_trace_id() {
        let value = serde_json::to_value(AppError::new(crate::error_codes::INPUT_INVALID)).unwrap();
        assert_eq!(value["code"], "input.invalid");
        let trace = value["traceId"].as_str().unwrap();
        assert_eq!(trace.len(), 32);
        assert!(trace.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        assert!(value.get("command").is_none());
        assert_eq!(value.as_object().unwrap().len(), 2);
    }

    #[test]
    fn trace_ids_are_distinct() {
        let ids: std::collections::HashSet<_> =
            (0..100).map(|_| AppError::new(crate::error_codes::INPUT_INVALID).trace_id).collect();
        assert_eq!(ids.len(), 100);
    }

    #[test]
    fn command_result_attaches_code_and_trace_id() {
        let error = command_result::<()>("probe", Err(crate::error_codes::INPUT_INVALID)).unwrap_err();
        assert_eq!(error.code, "input.invalid");
        assert_eq!(error.command, Some("probe"));
        assert_eq!(error.trace_id.len(), 32);
        assert_eq!(command_result("probe", Ok(7)).unwrap(), 7);
    }
}
