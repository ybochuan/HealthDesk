export const CARD_MIN = 4
export const CARD_MAX = 6

// 首页自选卡只接受 4–6 张互不重复、且属于已知指标的类型；其余缓存值回退到默认卡。
export function parseCardCache(value: unknown, allowed: readonly string[]): string[] | null {
  if (!Array.isArray(value) || value.length < CARD_MIN || value.length > CARD_MAX) return null
  if (new Set(value).size !== value.length) return null
  if (!value.every((item) => typeof item === 'string' && allowed.includes(item))) return null
  return value as string[]
}

export function validCardSelection(value: readonly string[]): boolean {
  return value.length >= CARD_MIN && value.length <= CARD_MAX && new Set(value).size === value.length
}