// 桌面端错误归一与呈现策略的唯一前端入口。
// 规则见 docs/14-错误码与错误处理方案.md：后端拒绝值只用于查目录，界面行为看 ui，文案看 messageKey。
import {
  errorCatalog,
  fallbackErrorCode,
  type ErrorEntry,
  type ErrorUi,
} from './error-catalog.ts'

export interface NormalizedError {
  code: string
  traceId?: string
}

export interface PresentedError {
  code: string
  ui: ErrorUi
  retryable: boolean
  messageKey: string
  traceId?: string
}

const hasOwn = (record: object, key: string): boolean => Object.prototype.hasOwnProperty.call(record, key)

export function isKnownErrorCode(code: unknown): code is string {
  return typeof code === 'string' && hasOwn(errorCatalog, code)
}

// 把 Rust 命令的拒绝载荷（{ code, traceId } 对象）、本地规范码字符串或未知异常归一为注册表内的规范码。
// 未知码、畸形载荷和空值统一落到 app.unexpected；旧串不再映射，绝不把任意字符串当文案键。
export function normalizeError(error: unknown): NormalizedError {
  if (typeof error === 'string') {
    if (isKnownErrorCode(error)) return { code: error }
    return { code: fallbackErrorCode }
  }
  if (error instanceof Error) return normalizeError(error.message)
  if (error && typeof error === 'object') {
    const payload = error as { code?: unknown; traceId?: unknown }
    const traceId = typeof payload.traceId === 'string' && payload.traceId.trim() !== '' ? payload.traceId : undefined
    if (isKnownErrorCode(payload.code)) return traceId ? { code: payload.code, traceId } : { code: payload.code }
    return traceId ? { code: fallbackErrorCode, traceId } : { code: fallbackErrorCode }
  }
  return { code: fallbackErrorCode }
}

// 返回界面可直接消费的策略：ui 决定交互行为，messageKey 交给 i18n 的 t()，可重试性只作提示。
export function presentError(error: unknown): PresentedError {
  const normalized = normalizeError(error)
  const entry: ErrorEntry = errorCatalog[normalized.code] ?? errorCatalog[fallbackErrorCode]
  return {
    code: entry.code,
    ui: entry.ui,
    retryable: entry.retryable,
    messageKey: entry.messageKey,
    ...(normalized.traceId ? { traceId: normalized.traceId } : {}),
  }
}

export function isErrorCode(error: unknown, code: string): boolean {
  return normalizeError(error).code === code
}

export function isLockedError(error: unknown): boolean {
  return isErrorCode(error, 'session.locked')
}

export function errorMessageKey(error: unknown): string {
  return presentError(error).messageKey
}
