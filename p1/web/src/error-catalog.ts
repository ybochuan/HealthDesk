// 本文件由 `node p1/web/scripts/error-codes.mjs --sync` 从 docs/error-codes.json 生成，请勿手改。
// 校验：`node p1/web/scripts/error-codes.mjs --check`（npm test 自动执行同一校验）。

export type ErrorUi = 'lock' | 'form' | 'inline' | 'toast' | 'dialog' | 'reload' | 'clear' | 'none'

export interface ErrorEntry {
  code: string
  domain: string
  ui: ErrorUi
  retryable: boolean
  messageKey: string
}

export const fallbackErrorCode = 'app.unexpected'

export const errorCatalog: Record<string, ErrorEntry> = {
  'session.locked': { code: 'session.locked', domain: 'session', ui: 'lock', retryable: true, messageKey: 'errSessionLocked' },
  'input.invalid': { code: 'input.invalid', domain: 'input', ui: 'form', retryable: false, messageKey: 'errInputInvalid' },
  'record.revisionConflict': { code: 'record.revisionConflict', domain: 'record', ui: 'reload', retryable: true, messageKey: 'errRecordRevisionConflict' },
  'record.stateConflict': { code: 'record.stateConflict', domain: 'record', ui: 'reload', retryable: true, messageKey: 'errRecordStateConflict' },
  'operation.conflict': { code: 'operation.conflict', domain: 'operation', ui: 'reload', retryable: false, messageKey: 'errOperationConflict' },
  'storage.failed': { code: 'storage.failed', domain: 'storage', ui: 'toast', retryable: true, messageKey: 'errStorageFailed' },
  'internal.unavailable': { code: 'internal.unavailable', domain: 'internal', ui: 'dialog', retryable: false, messageKey: 'errInternalUnavailable' },
  'auth.invalidCredentials': { code: 'auth.invalidCredentials', domain: 'auth', ui: 'form', retryable: true, messageKey: 'errAuthInvalidCredentials' },
  'auth.passwordInvalid': { code: 'auth.passwordInvalid', domain: 'auth', ui: 'form', retryable: false, messageKey: 'errAuthPasswordInvalid' },
  'auth.usernameTaken': { code: 'auth.usernameTaken', domain: 'auth', ui: 'form', retryable: false, messageKey: 'errAuthUsernameTaken' },
  'member.nameInvalid': { code: 'member.nameInvalid', domain: 'member', ui: 'form', retryable: false, messageKey: 'errMemberNameInvalid' },
  'member.roleInvalid': { code: 'member.roleInvalid', domain: 'member', ui: 'form', retryable: false, messageKey: 'errMemberRoleInvalid' },
  'member.exists': { code: 'member.exists', domain: 'member', ui: 'form', retryable: true, messageKey: 'errMemberExists' },
  'profile.exists': { code: 'profile.exists', domain: 'profile', ui: 'form', retryable: false, messageKey: 'errProfileExists' },
  'file.alreadyExists': { code: 'file.alreadyExists', domain: 'file', ui: 'toast', retryable: true, messageKey: 'errFileAlreadyExists' },
  'restore.conflict': { code: 'restore.conflict', domain: 'restore', ui: 'dialog', retryable: false, messageKey: 'errRestoreConflict' },
  'app.windowUnavailable': { code: 'app.windowUnavailable', domain: 'app', ui: 'none', retryable: false, messageKey: 'errAppWindowUnavailable' },
  'app.iconMissing': { code: 'app.iconMissing', domain: 'app', ui: 'none', retryable: false, messageKey: 'errAppIconMissing' },
  'alert.sessionListenerFailed': { code: 'alert.sessionListenerFailed', domain: 'alert', ui: 'none', retryable: true, messageKey: 'errAlertSessionListenerFailed' },
  'alert.showFailed': { code: 'alert.showFailed', domain: 'alert', ui: 'toast', retryable: true, messageKey: 'errAlertShowFailed' },
  'alert.paused': { code: 'alert.paused', domain: 'alert', ui: 'inline', retryable: true, messageKey: 'errAlertPaused' },
  'alert.snoozeOutsideWindow': { code: 'alert.snoozeOutsideWindow', domain: 'alert', ui: 'inline', retryable: false, messageKey: 'errAlertSnoozeOutsideWindow' },
  'activity.overlap': { code: 'activity.overlap', domain: 'activity', ui: 'inline', retryable: false, messageKey: 'errActivityOverlap' },
  'sleep.overlap': { code: 'sleep.overlap', domain: 'sleep', ui: 'inline', retryable: false, messageKey: 'errSleepOverlap' },
  'record.linkLost': { code: 'record.linkLost', domain: 'record', ui: 'inline', retryable: false, messageKey: 'errRecordLinkLost' },
  'medication.rangeInvalid': { code: 'medication.rangeInvalid', domain: 'medication', ui: 'inline', retryable: false, messageKey: 'errMedicationRangeInvalid' },
  'episode.rangeInvalid': { code: 'episode.rangeInvalid', domain: 'episode', ui: 'inline', retryable: false, messageKey: 'errEpisodeRangeInvalid' },
  'import.tcxInvalid': { code: 'import.tcxInvalid', domain: 'import', ui: 'inline', retryable: false, messageKey: 'errImportTcxInvalid' },
  'import.tcxTimeInvalid': { code: 'import.tcxTimeInvalid', domain: 'import', ui: 'inline', retryable: false, messageKey: 'errImportTcxTimeInvalid' },
  'import.tcxUndoConflict': { code: 'import.tcxUndoConflict', domain: 'import', ui: 'dialog', retryable: false, messageKey: 'errImportTcxUndoConflict' },
  'import.tcxRangeMismatch': { code: 'import.tcxRangeMismatch', domain: 'import', ui: 'inline', retryable: false, messageKey: 'errImportTcxRangeMismatch' },
  'import.tcxDuplicate': { code: 'import.tcxDuplicate', domain: 'import', ui: 'inline', retryable: false, messageKey: 'errImportTcxDuplicate' },
  'import.sleepCsvInvalid': { code: 'import.sleepCsvInvalid', domain: 'import', ui: 'inline', retryable: false, messageKey: 'errImportSleepCsvInvalid' },
  'import.sleepCsvTimeInvalid': { code: 'import.sleepCsvTimeInvalid', domain: 'import', ui: 'inline', retryable: false, messageKey: 'errImportSleepCsvTimeInvalid' },
  'import.sleepCsvUndoConflict': { code: 'import.sleepCsvUndoConflict', domain: 'import', ui: 'dialog', retryable: false, messageKey: 'errImportSleepCsvUndoConflict' },
  'import.sleepCsvRangeMismatch': { code: 'import.sleepCsvRangeMismatch', domain: 'import', ui: 'inline', retryable: false, messageKey: 'errImportSleepCsvRangeMismatch' },
  'import.sleepCsvDuplicate': { code: 'import.sleepCsvDuplicate', domain: 'import', ui: 'inline', retryable: false, messageKey: 'errImportSleepCsvDuplicate' },
  'report.pdfInvalid': { code: 'report.pdfInvalid', domain: 'report', ui: 'inline', retryable: false, messageKey: 'errReportPdfInvalid' },
  'report.pdfInputInvalid': { code: 'report.pdfInputInvalid', domain: 'report', ui: 'inline', retryable: false, messageKey: 'errReportPdfInputInvalid' },
  'report.pdfDuplicate': { code: 'report.pdfDuplicate', domain: 'report', ui: 'inline', retryable: false, messageKey: 'errReportPdfDuplicate' },
  'report.ocrInputInvalid': { code: 'report.ocrInputInvalid', domain: 'report', ui: 'inline', retryable: false, messageKey: 'errReportOcrInputInvalid' },
  'report.ocrFailed': { code: 'report.ocrFailed', domain: 'report', ui: 'toast', retryable: true, messageKey: 'errReportOcrFailed' },
  'export.tooLarge': { code: 'export.tooLarge', domain: 'export', ui: 'inline', retryable: false, messageKey: 'errExportTooLarge' },
  'export.confirmationExpired': { code: 'export.confirmationExpired', domain: 'export', ui: 'dialog', retryable: true, messageKey: 'errExportConfirmationExpired' },
  'export.busy': { code: 'export.busy', domain: 'export', ui: 'toast', retryable: true, messageKey: 'errExportBusy' },
  'export.alreadyUsed': { code: 'export.alreadyUsed', domain: 'export', ui: 'toast', retryable: false, messageKey: 'errExportAlreadyUsed' },
  'private.credentialInvalid': { code: 'private.credentialInvalid', domain: 'private', ui: 'form', retryable: true, messageKey: 'errPrivateCredentialInvalid' },
  'private.grantExpired': { code: 'private.grantExpired', domain: 'private', ui: 'clear', retryable: true, messageKey: 'errPrivateGrantExpired' },
  'private.revoked': { code: 'private.revoked', domain: 'private', ui: 'clear', retryable: true, messageKey: 'errPrivateRevoked' },
  'private.disabled': { code: 'private.disabled', domain: 'private', ui: 'clear', retryable: false, messageKey: 'errPrivateDisabled' },
  'private.exists': { code: 'private.exists', domain: 'private', ui: 'inline', retryable: false, messageKey: 'errPrivateExists' },
  'private.legacyUnsupported': { code: 'private.legacyUnsupported', domain: 'private', ui: 'dialog', retryable: false, messageKey: 'errPrivateLegacyUnsupported' },
  'private.missing': { code: 'private.missing', domain: 'private', ui: 'inline', retryable: false, messageKey: 'errPrivateMissing' },
  'private.operationInvalid': { code: 'private.operationInvalid', domain: 'private', ui: 'reload', retryable: true, messageKey: 'errPrivateOperationInvalid' },
  'private.previewUnavailable': { code: 'private.previewUnavailable', domain: 'private', ui: 'inline', retryable: false, messageKey: 'errPrivatePreviewUnavailable' },
  'private.duplicate': { code: 'private.duplicate', domain: 'private', ui: 'inline', retryable: false, messageKey: 'errPrivateDuplicate' },
  'private.fileInvalid': { code: 'private.fileInvalid', domain: 'private', ui: 'inline', retryable: false, messageKey: 'errPrivateFileInvalid' },
  'private.full': { code: 'private.full', domain: 'private', ui: 'inline', retryable: false, messageKey: 'errPrivateFull' },
  'reference.invalidPack': { code: 'reference.invalidPack', domain: 'reference', ui: 'dialog', retryable: false, messageKey: 'errReferenceInvalidPack' },
  'reference.notFound': { code: 'reference.notFound', domain: 'reference', ui: 'inline', retryable: false, messageKey: 'errReferenceNotFound' },
  'reference.updateRevoked': { code: 'reference.updateRevoked', domain: 'reference', ui: 'dialog', retryable: true, messageKey: 'errReferenceUpdateRevoked' },
  'reference.updateStale': { code: 'reference.updateStale', domain: 'reference', ui: 'reload', retryable: true, messageKey: 'errReferenceUpdateStale' },
  'reference.updateInvalidPackage': { code: 'reference.updateInvalidPackage', domain: 'reference', ui: 'dialog', retryable: true, messageKey: 'errReferenceUpdateInvalidPackage' },
  'reference.updateInvalidManifest': { code: 'reference.updateInvalidManifest', domain: 'reference', ui: 'dialog', retryable: true, messageKey: 'errReferenceUpdateInvalidManifest' },
  'reference.updateNetwork': { code: 'reference.updateNetwork', domain: 'reference', ui: 'toast', retryable: true, messageKey: 'errReferenceUpdateNetwork' },
  'reference.updateNotConfigured': { code: 'reference.updateNotConfigured', domain: 'reference', ui: 'inline', retryable: false, messageKey: 'errReferenceUpdateNotConfigured' },
  'reference.updateConsent': { code: 'reference.updateConsent', domain: 'reference', ui: 'inline', retryable: false, messageKey: 'errReferenceUpdateConsent' },
  'app.unexpected': { code: 'app.unexpected', domain: 'app', ui: 'dialog', retryable: true, messageKey: 'errAppUnexpected' },
  'account.schemaUnsupported': { code: 'account.schemaUnsupported', domain: 'account', ui: 'form', retryable: false, messageKey: 'errAccountSchemaUnsupported' },
  'member.alertsEnabled': { code: 'member.alertsEnabled', domain: 'member', ui: 'form', retryable: true, messageKey: 'errMemberAlertsEnabled' },
  'member.inUse': { code: 'member.inUse', domain: 'member', ui: 'form', retryable: true, messageKey: 'errMemberInUse' },
}
