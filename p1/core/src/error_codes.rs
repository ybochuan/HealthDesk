//! 桌面端规范错误码常量（docs/error-codes.json 的唯一 Rust 镜像）。
//!
//! 规则见 docs/14-错误码与错误处理方案.md：一个码一个含义；命令以 `AppError { code, traceId }` 载荷拒绝，
//! 前端经 normalizeError/presentError 决定行为与文案。
//! 新增或修改错误码：先登记 docs/error-codes.json，再运行 `node p1/web/scripts/error-codes.mjs --sync`，
//! 由校验器核对本文件常量与注册表逐项一致，不要手改码值。

// session
pub const SESSION_LOCKED: &str = "session.locked";

// input
pub const INPUT_INVALID: &str = "input.invalid";

// record
pub const RECORD_REVISION_CONFLICT: &str = "record.revisionConflict";
pub const RECORD_STATE_CONFLICT: &str = "record.stateConflict";

// operation
pub const OPERATION_CONFLICT: &str = "operation.conflict";

// storage
pub const STORAGE_FAILED: &str = "storage.failed";

// internal
pub const INTERNAL_UNAVAILABLE: &str = "internal.unavailable";

// auth
pub const AUTH_INVALID_CREDENTIALS: &str = "auth.invalidCredentials";
pub const AUTH_PASSWORD_INVALID: &str = "auth.passwordInvalid";
pub const AUTH_USERNAME_TAKEN: &str = "auth.usernameTaken";

// member
pub const MEMBER_NAME_INVALID: &str = "member.nameInvalid";
pub const MEMBER_ROLE_INVALID: &str = "member.roleInvalid";
pub const MEMBER_EXISTS: &str = "member.exists";

// profile
pub const PROFILE_EXISTS: &str = "profile.exists";

// file
pub const FILE_ALREADY_EXISTS: &str = "file.alreadyExists";

// restore
pub const RESTORE_CONFLICT: &str = "restore.conflict";
pub const RESTORE_SCHEMA_UNSUPPORTED: &str = "restore.schemaUnsupported";

// app
pub const APP_WINDOW_UNAVAILABLE: &str = "app.windowUnavailable";
pub const APP_ICON_MISSING: &str = "app.iconMissing";

// alert
pub const ALERT_SESSION_LISTENER_FAILED: &str = "alert.sessionListenerFailed";
pub const ALERT_SHOW_FAILED: &str = "alert.showFailed";
pub const ALERT_PAUSED: &str = "alert.paused";
pub const ALERT_SNOOZE_OUTSIDE_WINDOW: &str = "alert.snoozeOutsideWindow";

// activity
pub const ACTIVITY_OVERLAP: &str = "activity.overlap";

// sleep
pub const SLEEP_OVERLAP: &str = "sleep.overlap";

// record
pub const RECORD_LINK_LOST: &str = "record.linkLost";

// medication
pub const MEDICATION_RANGE_INVALID: &str = "medication.rangeInvalid";

// episode
pub const EPISODE_RANGE_INVALID: &str = "episode.rangeInvalid";

// import
pub const IMPORT_TCX_INVALID: &str = "import.tcxInvalid";
pub const IMPORT_TCX_TIME_INVALID: &str = "import.tcxTimeInvalid";
pub const IMPORT_TCX_UNDO_CONFLICT: &str = "import.tcxUndoConflict";
pub const IMPORT_TCX_RANGE_MISMATCH: &str = "import.tcxRangeMismatch";
pub const IMPORT_TCX_DUPLICATE: &str = "import.tcxDuplicate";
pub const IMPORT_SLEEP_CSV_INVALID: &str = "import.sleepCsvInvalid";
pub const IMPORT_SLEEP_CSV_TIME_INVALID: &str = "import.sleepCsvTimeInvalid";
pub const IMPORT_SLEEP_CSV_UNDO_CONFLICT: &str = "import.sleepCsvUndoConflict";
pub const IMPORT_SLEEP_CSV_RANGE_MISMATCH: &str = "import.sleepCsvRangeMismatch";
pub const IMPORT_SLEEP_CSV_DUPLICATE: &str = "import.sleepCsvDuplicate";

// report
pub const REPORT_PDF_INVALID: &str = "report.pdfInvalid";
pub const REPORT_PDF_INPUT_INVALID: &str = "report.pdfInputInvalid";
pub const REPORT_PDF_DUPLICATE: &str = "report.pdfDuplicate";
pub const REPORT_OCR_INPUT_INVALID: &str = "report.ocrInputInvalid";
pub const REPORT_OCR_FAILED: &str = "report.ocrFailed";

// export
pub const EXPORT_TOO_LARGE: &str = "export.tooLarge";
pub const EXPORT_CONFIRMATION_EXPIRED: &str = "export.confirmationExpired";
pub const EXPORT_BUSY: &str = "export.busy";
pub const EXPORT_ALREADY_USED: &str = "export.alreadyUsed";

// private
pub const PRIVATE_CREDENTIAL_INVALID: &str = "private.credentialInvalid";
pub const PRIVATE_GRANT_EXPIRED: &str = "private.grantExpired";
pub const PRIVATE_REVOKED: &str = "private.revoked";
pub const PRIVATE_DISABLED: &str = "private.disabled";
pub const PRIVATE_EXISTS: &str = "private.exists";
pub const PRIVATE_LEGACY_UNSUPPORTED: &str = "private.legacyUnsupported";
pub const PRIVATE_MISSING: &str = "private.missing";
pub const PRIVATE_OPERATION_INVALID: &str = "private.operationInvalid";
pub const PRIVATE_PREVIEW_UNAVAILABLE: &str = "private.previewUnavailable";
pub const PRIVATE_DUPLICATE: &str = "private.duplicate";
pub const PRIVATE_FILE_INVALID: &str = "private.fileInvalid";
pub const PRIVATE_FULL: &str = "private.full";

// reference
pub const REFERENCE_INVALID_PACK: &str = "reference.invalidPack";
pub const REFERENCE_NOT_FOUND: &str = "reference.notFound";
pub const REFERENCE_UPDATE_REVOKED: &str = "reference.updateRevoked";
pub const REFERENCE_UPDATE_STALE: &str = "reference.updateStale";
pub const REFERENCE_UPDATE_INVALID_PACKAGE: &str = "reference.updateInvalidPackage";
pub const REFERENCE_UPDATE_INVALID_MANIFEST: &str = "reference.updateInvalidManifest";
pub const REFERENCE_UPDATE_NETWORK: &str = "reference.updateNetwork";
pub const REFERENCE_UPDATE_NOT_CONFIGURED: &str = "reference.updateNotConfigured";
pub const REFERENCE_UPDATE_CONSENT: &str = "reference.updateConsent";

// app
pub const APP_UNEXPECTED: &str = "app.unexpected";

// account
pub const ACCOUNT_SCHEMA_UNSUPPORTED: &str = "account.schemaUnsupported";

// member
pub const MEMBER_ALERTS_ENABLED: &str = "member.alertsEnabled";
pub const MEMBER_IN_USE: &str = "member.inUse";

// import
pub const IMPORT_REVIEW_EXPIRED: &str = "import.reviewExpired";
pub const IMPORT_TARGET_CONFLICT: &str = "import.targetConflict";

// device
pub const DEVICE_CANDIDATE_DISABLED: &str = "device.candidateDisabled";
pub const DEVICE_BINDING_DENIED: &str = "device.bindingDenied";
pub const DEVICE_PAIR_EXPIRED: &str = "device.pairExpired";
pub const DEVICE_PAIR_RATE_LIMITED: &str = "device.pairRateLimited";
pub const DEVICE_SCOPE_DENIED: &str = "device.scopeDenied";

// appUpdate
pub const APP_UPDATE_DISABLED: &str = "appUpdate.disabled";
pub const APP_UPDATE_SOURCE: &str = "appUpdate.source";
pub const APP_UPDATE_NETWORK: &str = "appUpdate.network";
pub const APP_UPDATE_PACKAGE: &str = "appUpdate.package";
pub const APP_UPDATE_STALE: &str = "appUpdate.stale";
pub const APP_UPDATE_BUSY: &str = "appUpdate.busy";
pub const APP_UPDATE_SIGN_OUT: &str = "appUpdate.signOut";
pub const APP_UPDATE_INSTALL: &str = "appUpdate.install";
pub const APP_UPDATE_CHANGED: &str = "appUpdate.changed";

// ai
pub const AI_PERMISSION_DENIED: &str = "ai.permissionDenied";
pub const AI_AUTHORIZATION_CHANGED: &str = "ai.authorizationChanged";
pub const AI_TIMEOUT: &str = "ai.timeout";
pub const AI_CANCELLED: &str = "ai.cancelled";
pub const AI_NETWORK_UNAVAILABLE: &str = "ai.networkUnavailable";
pub const AI_TLS_INVALID: &str = "ai.tlsInvalid";
pub const AI_INCOMPATIBLE_RESPONSE: &str = "ai.incompatibleResponse";
pub const AI_AUTHENTICATION_FAILED: &str = "ai.authenticationFailed";
pub const AI_ENDPOINT_NOT_FOUND: &str = "ai.endpointNotFound";
pub const AI_MODEL_UNAVAILABLE: &str = "ai.modelUnavailable";
pub const AI_INVALID_PARAMETERS: &str = "ai.invalidParameters";
pub const AI_RATE_LIMITED: &str = "ai.rateLimited";
pub const AI_QUOTA_EXCEEDED: &str = "ai.quotaExceeded";
pub const AI_SERVICE_UNAVAILABLE: &str = "ai.serviceUnavailable";
pub const AI_REQUEST_REJECTED: &str = "ai.requestRejected";
pub const AI_EVIDENCE_REJECTED: &str = "ai.evidenceRejected";

/// 注册表登记的全部规范码（顺序与 docs/error-codes.json 的 `codes` 一致）。
pub const ALL: &[&str] = &[
    SESSION_LOCKED,
    INPUT_INVALID,
    RECORD_REVISION_CONFLICT,
    RECORD_STATE_CONFLICT,
    OPERATION_CONFLICT,
    STORAGE_FAILED,
    INTERNAL_UNAVAILABLE,
    AUTH_INVALID_CREDENTIALS,
    AUTH_PASSWORD_INVALID,
    AUTH_USERNAME_TAKEN,
    MEMBER_NAME_INVALID,
    MEMBER_ROLE_INVALID,
    MEMBER_EXISTS,
    PROFILE_EXISTS,
    FILE_ALREADY_EXISTS,
    RESTORE_CONFLICT,
    RESTORE_SCHEMA_UNSUPPORTED,
    APP_WINDOW_UNAVAILABLE,
    APP_ICON_MISSING,
    ALERT_SESSION_LISTENER_FAILED,
    ALERT_SHOW_FAILED,
    ALERT_PAUSED,
    ALERT_SNOOZE_OUTSIDE_WINDOW,
    ACTIVITY_OVERLAP,
    SLEEP_OVERLAP,
    RECORD_LINK_LOST,
    MEDICATION_RANGE_INVALID,
    EPISODE_RANGE_INVALID,
    IMPORT_TCX_INVALID,
    IMPORT_TCX_TIME_INVALID,
    IMPORT_TCX_UNDO_CONFLICT,
    IMPORT_TCX_RANGE_MISMATCH,
    IMPORT_TCX_DUPLICATE,
    IMPORT_SLEEP_CSV_INVALID,
    IMPORT_SLEEP_CSV_TIME_INVALID,
    IMPORT_SLEEP_CSV_UNDO_CONFLICT,
    IMPORT_SLEEP_CSV_RANGE_MISMATCH,
    IMPORT_SLEEP_CSV_DUPLICATE,
    REPORT_PDF_INVALID,
    REPORT_PDF_INPUT_INVALID,
    REPORT_PDF_DUPLICATE,
    REPORT_OCR_INPUT_INVALID,
    REPORT_OCR_FAILED,
    EXPORT_TOO_LARGE,
    EXPORT_CONFIRMATION_EXPIRED,
    EXPORT_BUSY,
    EXPORT_ALREADY_USED,
    PRIVATE_CREDENTIAL_INVALID,
    PRIVATE_GRANT_EXPIRED,
    PRIVATE_REVOKED,
    PRIVATE_DISABLED,
    PRIVATE_EXISTS,
    PRIVATE_LEGACY_UNSUPPORTED,
    PRIVATE_MISSING,
    PRIVATE_OPERATION_INVALID,
    PRIVATE_PREVIEW_UNAVAILABLE,
    PRIVATE_DUPLICATE,
    PRIVATE_FILE_INVALID,
    PRIVATE_FULL,
    REFERENCE_INVALID_PACK,
    REFERENCE_NOT_FOUND,
    REFERENCE_UPDATE_REVOKED,
    REFERENCE_UPDATE_STALE,
    REFERENCE_UPDATE_INVALID_PACKAGE,
    REFERENCE_UPDATE_INVALID_MANIFEST,
    REFERENCE_UPDATE_NETWORK,
    REFERENCE_UPDATE_NOT_CONFIGURED,
    REFERENCE_UPDATE_CONSENT,
    APP_UNEXPECTED,
    ACCOUNT_SCHEMA_UNSUPPORTED,
    MEMBER_ALERTS_ENABLED,
    MEMBER_IN_USE,
    IMPORT_REVIEW_EXPIRED,
    IMPORT_TARGET_CONFLICT,
    DEVICE_CANDIDATE_DISABLED,
    DEVICE_BINDING_DENIED,
    DEVICE_PAIR_EXPIRED,
    DEVICE_PAIR_RATE_LIMITED,
    DEVICE_SCOPE_DENIED,
    APP_UPDATE_DISABLED,
    APP_UPDATE_SOURCE,
    APP_UPDATE_NETWORK,
    APP_UPDATE_PACKAGE,
    APP_UPDATE_STALE,
    APP_UPDATE_BUSY,
    APP_UPDATE_SIGN_OUT,
    APP_UPDATE_INSTALL,
    APP_UPDATE_CHANGED,
    AI_PERMISSION_DENIED,
    AI_AUTHORIZATION_CHANGED,
    AI_TIMEOUT,
    AI_CANCELLED,
    AI_NETWORK_UNAVAILABLE,
    AI_TLS_INVALID,
    AI_INCOMPATIBLE_RESPONSE,
    AI_AUTHENTICATION_FAILED,
    AI_ENDPOINT_NOT_FOUND,
    AI_MODEL_UNAVAILABLE,
    AI_INVALID_PARAMETERS,
    AI_RATE_LIMITED,
    AI_QUOTA_EXCEEDED,
    AI_SERVICE_UNAVAILABLE,
    AI_REQUEST_REJECTED,
    AI_EVIDENCE_REJECTED,
];
