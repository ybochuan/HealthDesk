#!/usr/bin/env node
// HealthDesk 错误码注册表校验与同步工具（Node 24 原生 ESM，零依赖）。
// 用法：
//   node p1/web/scripts/error-codes.mjs --check   校验注册表、文案键、文档表格、Rust 常量、前端目录与 p1/core 生产错误字面量
//   node p1/web/scripts/error-codes.mjs --sync    重扫 p1/core 更新盘点与迁移进度，并重写 docs/14 表格、error_codes.rs、error-catalog.ts
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

export const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..')
export const REGISTRY_PATH = 'docs/error-codes.json'
export const SPEC_PATH = 'docs/14-错误码与错误处理方案.md'
export const MESSAGES_PATH = 'p1/web/src/messages.ts'
export const CORE_SRC = 'p1/core/src'
export const CATALOG_PATH = 'p1/web/src/error-catalog.ts'
export const RUST_CODES_PATH = 'p1/core/src/error_codes.rs'
export const PUBLIC_PATH = 'docs/15-错误码公开清单.md'

export const UI_ACTIONS = ['lock', 'form', 'inline', 'toast', 'dialog', 'reload', 'clear', 'none']
export const DISPOSITIONS = ['renamed', 'merged', 'split']

const CODE_RE = /^[a-z][a-zA-Z]*\.[a-z][a-zA-Z]*$/
const MESSAGE_KEY_RE = /^err[A-Z][A-Za-z]*$/
const LITERAL_RE = /^[A-Za-z]+$/
const SPACED_LITERAL_RE = /^[A-Za-z]+ [A-Za-z ]*$/
const PLACEHOLDER_RE = /\{[A-Za-z0-9_]+\}/g

export const CODE_START = '<!-- error-codes:codes:start -->'
export const CODE_END = '<!-- error-codes:codes:end -->'
export const LEGACY_START = '<!-- error-codes:legacy:start -->'
export const LEGACY_END = '<!-- error-codes:legacy:end -->'

// Windows checkout may use CRLF; generated content remains exact modulo EOL.
const readText = (rel, root = REPO_ROOT) => fs.readFileSync(path.join(root, rel), 'utf8').replace(/\r\n/g, '\n')

export function loadInputs(root = REPO_ROOT) {
  const registry = JSON.parse(readText(REGISTRY_PATH, root))
  const spec = readText(SPEC_PATH, root)
  const messagesText = readText(MESSAGES_PATH, root)
  const readMaybe = (rel) => {
    const p = path.join(root, rel)
    return fs.existsSync(p) ? readText(rel, root) : null
  }
  const catalogText = readMaybe(CATALOG_PATH)
  const rustCodesText = readMaybe(RUST_CODES_PATH)
  const publicText = readMaybe(PUBLIC_PATH)
  return { registry, spec, messages: parseMessages(messagesText), scan: scanCore(root), catalogText, rustCodesText, publicText }
}

// ---------- p1/core 生产代码字面量扫描 ----------

// 遮蔽注释、字符串内容与字符字面量，保留换行与列位置；返回 code（仅注释/字符被遮蔽）与 skel（字符串内容也被遮蔽）。
function mask(src) {
  const n = src.length
  const code = src.split('')
  const skel = src.split('')
  const blank = (arr, a, b) => { for (let k = a; k < b; k++) if (arr[k] !== '\n') arr[k] = ' ' }
  const isIdent = (c) => /[A-Za-z0-9_]/.test(c)
  let i = 0
  while (i < n) {
    const c = src[i]
    if (c === '/' && src[i + 1] === '/') {
      let j = src.indexOf('\n', i)
      if (j < 0) j = n
      blank(code, i, j); blank(skel, i, j); i = j; continue
    }
    if (c === '/' && src[i + 1] === '*') {
      let depth = 1
      let j = i + 2
      while (j < n && depth > 0) {
        if (src[j] === '/' && src[j + 1] === '*') { depth++; j += 2 }
        else if (src[j] === '*' && src[j + 1] === '/') { depth--; j += 2 }
        else j++
      }
      blank(code, i, j); blank(skel, i, j); i = j; continue
    }
    if ((c === 'r' || (c === 'b' && src[i + 1] === 'r')) && !(i > 0 && isIdent(src[i - 1]))) {
      let j = i + (c === 'b' ? 2 : 1)
      let hashes = 0
      while (src[j] === '#') { hashes++; j++ }
      if (src[j] === '"') {
        const start = i
        j++
        let end = -1
        for (; j < n; j++) {
          if (src[j] === '"' && (hashes === 0 || src.slice(j + 1, j + 1 + hashes) === '#'.repeat(hashes))) {
            end = j + 1 + hashes
            break
          }
        }
        if (end < 0) end = n
        // 原始字符串整段遮蔽（生产代码当前不使用原始字符串承载错误码）
        blank(code, start, end)
        blank(skel, start, end)
        i = end
        continue
      }
    }
    if (c === '"' || (c === 'b' && src[i + 1] === '"')) {
      const start = c === 'b' ? i + 1 : i
      let j = start + 1
      while (j < n) {
        if (src[j] === '\\') { j += 2; continue }
        if (src[j] === '"') { j++; break }
        j++
      }
      blank(skel, start + 1, j - 1)
      i = j
      continue
    }
    if (c === "'") {
      if (src[i + 1] === '\\') {
        let j = i + 2
        while (j < n && src[j] !== "'") j++
        blank(skel, i + 1, j)
        i = j + 1
        continue
      }
      if (i + 2 < n && src[i + 2] === "'") {
        blank(skel, i + 1, i + 2)
        i += 3
        continue
      }
      i++
      continue
    }
    i++
  }
  return { code: code.join(''), skel: skel.join('') }
}

// 跳过 #[cfg(test)] 标注的整个项或语句（含内联 if/语句与测试模块）。
function skipRanges(skel) {
  const skip = new Array(skel.length).fill(false)
  const re = /#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]/g
  let m
  while ((m = re.exec(skel))) {
    let j = m.index + m[0].length
    while (j < skel.length && /\s/.test(skel[j])) j++
    let depth = 0
    let k = j
    let end = -1
    while (k < skel.length) {
      const ch = skel[k]
      if (ch === '(' || ch === '[') depth++
      else if (ch === ')' || ch === ']') depth--
      else if (depth === 0 && ch === ';') { end = k + 1; break }
      else if (depth === 0 && ch === '{') {
        let d = 0
        let q = k
        for (; q < skel.length; q++) {
          if (skel[q] === '{') d++
          else if (skel[q] === '}') { d--; if (d === 0) break }
        }
        end = q + 1
        break
      }
      k++
    }
    if (end < 0) end = skel.length
    for (let t = m.index; t < end; t++) skip[t] = true
    re.lastIndex = end
  }
  return skip
}

export function scanCore(root = REPO_ROOT) {
  const base = path.join(root, CORE_SRC)
  const files = []
  ;(function walk(dir) {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, entry.name)
      if (entry.isDirectory()) walk(p)
      else if (entry.name.endsWith('.rs') && !entry.name.endsWith('tests.rs')) files.push(p)
    }
  })(base)
  files.sort()
  const literals = []
  const byValue = new Map()
  const spaced = new Map()
  const nativeCodeRefs = new Set()
  const bump = (map, value, rel) => {
    if (!map.has(value)) map.set(value, { count: 0, files: new Map() })
    const rec = map.get(value)
    rec.count++
    rec.files.set(rel, (rec.files.get(rel) ?? 0) + 1)
  }
  for (const abs of files) {
    const src = fs.readFileSync(abs, 'utf8')
    const { code, skel } = mask(src)
    const skip = skipRanges(skel)
    const clean = code.split('')
    for (let t = 0; t < skip.length; t++) if (skip[t] && clean[t] !== '\n') clean[t] = ' '
    const cleanStr = clean.join('')
    const re = /"([^"\\]*(?:\\.[^"\\]*)*)"/g
    let m
    const rel = abs.slice(base.length + 1).replace(/\\/g, '/')
    // A new canonical code need not invent a retired legacy spelling.
    // Require actual qualified use in production, excluding generated constants,
    // comments, strings, test-only items, and import declarations.
    if (rel !== 'error_codes.rs') {
      const native = skel.split('').map((c, i) => skip[i] ? ' ' : c).join('')
        .replace(/\buse\b[^;]*;/g, '')
      for (const match of native.matchAll(/\b(?:ec|error_codes)::([A-Z][A-Z0-9_]*)\b/g)) {
        nativeCodeRefs.add(match[1])
      }
    }
    while ((m = re.exec(cleanStr))) {
      const value = m[1]
      const line = cleanStr.slice(0, m.index).split('\n').length
      if (LITERAL_RE.test(value)) {
        literals.push({ file: rel, line, value })
        bump(byValue, value, rel)
      } else if (SPACED_LITERAL_RE.test(value)) {
        bump(spaced, value, rel)
      }
    }
  }
  const toStats = (map) => {
    const stats = new Map()
    for (const [value, rec] of map) {
      stats.set(value, {
        count: rec.count,
        files: [...rec.files.entries()]
          .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
          .map(([file, count]) => ({ path: file, count })),
      })
    }
    return stats
  }
  return { filesScanned: files.length, literals, byValue: toStats(byValue), spaced: toStats(spaced), nativeCodeRefs }
}

// 旧串统计：纯字母串取自主扫描；含空格的旧串（如 "session notifications"）按精确文本在 spaced 中查找，不参与批量白名单。
export function legacyStat(scan, key) {
  return LITERAL_RE.test(key) ? scan.byValue.get(key) : scan.spaced?.get(key)
}

// ---------- 文案键解析 ----------

export function parseMessages(text) {
  const pairs = new Map()
  const re = /([A-Za-z][A-Za-z0-9]*)\s*:\s*\[\s*'((?:[^'\\]|\\.)*)'\s*,\s*'((?:[^'\\]|\\.)*)'\s*\]/g
  let m
  while ((m = re.exec(text))) {
    const prev = pairs.get(m[1])
    pairs.set(m[1], { zh: m[2], en: m[3], occurrences: (prev?.occurrences ?? 0) + 1 })
  }
  return pairs
}

function placeholders(s) {
  return [...s.matchAll(PLACEHOLDER_RE)].map((m) => m[0]).sort()
}

// ---------- 表格生成 ----------

const esc = (s) => String(s).replace(/\|/g, '\\|').replace(/\n/g, ' ')
const codeCell = (c) => '`' + c + '`'

export function renderCodeTable(registry) {
  const lines = []
  lines.push(`> 共 **${registry.codes.length}** 个规范码，覆盖 **${registry.domains.length}** 个域（${registry.domains.map((d) => '`' + d + '`').join('、')}）。`)
  lines.push('')
  lines.push('| 码 | 域 | 含义 | 用户下一步 | 前端呈现 | 可重试 | 文案键 |')
  lines.push('|---|---|---|---|---|---|---|')
  for (const c of registry.codes) {
    lines.push(`| ${codeCell(c.code)} | ${esc(c.domain)} | ${esc(c.meaning)} | ${esc(c.userAction)} | ${codeCell(c.ui)} | ${c.retryable ? '是' : '否'} | ${codeCell(c.messageKey)} |`)
  }
  return lines.join('\n')
}

export function renderLegacyTable(registry) {
  const legacy = registry.legacy
  const keys = Object.keys(legacy)
  const total = keys.reduce((n, k) => n + legacy[k].count + (legacy[k].migratedCount ?? 0), 0)
  const migrated = keys.reduce((n, k) => n + (legacy[k].migratedCount ?? 0), 0)
  const remaining = total - migrated
  const doneKeys = keys.filter((k) => legacy[k].migrated).length
  const counts = { renamed: 0, merged: 0, split: 0 }
  for (const k of keys) counts[legacy[k].disposition]++
  const lines = []
  lines.push(`> 共 **${keys.length}** 个旧串、基线 **${total}** 处生产字面量：改名 \`renamed\` ${counts.renamed} 个、合并 \`merged\` ${counts.merged} 个、拆分 \`split\` ${counts.split} 个。已迁移 **${doneKeys}** 个旧串、**${migrated}** 处；生产代码仍余 **${remaining}** 处。另有 **${registry.inventory.nonErrorLiterals.length}** 个非错误标识字面量列入白名单（动作名、角色、模块码、状态值、属性名等），不计入错误码。`)
  lines.push('')
  lines.push('| 旧串 | 处置 | 映射到 | 已迁移/基线 | 仍余 | 文件分布（p1/core/src） | 说明 |')
  lines.push('|---|---|---|---|---|---|---|')
  for (const k of keys) {
    const e = legacy[k]
    const migratedCount = e.migratedCount ?? 0
    const dist = e.migrated ? '—' : e.files.map((f) => `${f.path}×${f.count}`).join('、')
    lines.push(`| ${codeCell(k)} | ${codeCell(e.disposition)} | ${e.codes.map(codeCell).join('、')} | ${migratedCount}/${migratedCount + e.count} | ${e.count} | ${esc(dist)} | ${esc(e.meaning)} |`)
  }
  return lines.join('\n')
}

// ---------- 生成物：Rust 常量镜像与前端错误目录 ----------

export const rustConstName = (code) =>
  code
    .split('.')
    .map((p) => p.replace(/([a-z0-9])([A-Z])/g, '$1_$2').toUpperCase())
    .join('_')

export function renderRustCodes(registry) {
  const lines = []
  lines.push('//! 桌面端规范错误码常量（docs/error-codes.json 的唯一 Rust 镜像）。')
  lines.push('//!')
  lines.push('//! 规则见 docs/14-错误码与错误处理方案.md：一个码一个含义；命令以 `AppError { code, traceId }` 载荷拒绝，')
  lines.push('//! 前端经 normalizeError/presentError 决定行为与文案。')
  lines.push('//! 新增或修改错误码：先登记 docs/error-codes.json，再运行 `node p1/web/scripts/error-codes.mjs --sync`，')
  lines.push('//! 由校验器核对本文件常量与注册表逐项一致，不要手改码值。')
  lines.push('')
  let lastDomain = ''
  for (const c of registry.codes) {
    if (c.domain !== lastDomain) {
      if (lastDomain) lines.push('')
      lines.push(`// ${c.domain}`)
      lastDomain = c.domain
    }
    lines.push(`pub const ${rustConstName(c.code)}: &str = "${c.code}";`)
  }
  lines.push('')
  lines.push('/// 注册表登记的全部规范码（顺序与 docs/error-codes.json 的 `codes` 一致）。')
  lines.push('pub const ALL: &[&str] = &[')
  for (const c of registry.codes) lines.push(`    ${rustConstName(c.code)},`)
  lines.push('];')
  lines.push('')
  return lines.join('\n')
}

export function renderCatalog(registry) {
  const fallback = registry.fallbackCodes[0]
  const lines = []
  lines.push('// 本文件由 `node p1/web/scripts/error-codes.mjs --sync` 从 docs/error-codes.json 生成，请勿手改。')
  lines.push('// 校验：`node p1/web/scripts/error-codes.mjs --check`（npm test 自动执行同一校验）。')
  lines.push('')
  lines.push(`export type ErrorUi = ${UI_ACTIONS.map((u) => `'${u}'`).join(' | ')}`)
  lines.push('')
  lines.push('export interface ErrorEntry {')
  lines.push('  code: string')
  lines.push('  domain: string')
  lines.push('  ui: ErrorUi')
  lines.push('  retryable: boolean')
  lines.push('  messageKey: string')
  lines.push('}')
  lines.push('')
  lines.push(`export const fallbackErrorCode = '${fallback}'`)
  lines.push('')
  lines.push('export const errorCatalog: Record<string, ErrorEntry> = {')
  for (const c of registry.codes) {
    lines.push(`  '${c.code}': { code: '${c.code}', domain: '${c.domain}', ui: '${c.ui}', retryable: ${c.retryable}, messageKey: '${c.messageKey}' },`)
  }
  lines.push('}')
  lines.push('')
  return lines.join('\n')
}

export function renderPublicList(registry) {
  const esc = (s) => String(s).replaceAll('|', '\\|').replaceAll('\n', ' ')
  const lines = []
  lines.push('# 15 · 错误码公开清单')
  lines.push('')
  lines.push(`更新于 ${registry.updated} · [错误码与错误处理方案](14-错误码与错误处理方案.md) v${registry.version} 的公开版本。机器可读源：[error-codes.json](error-codes.json)。`)
  lines.push('')
  lines.push(`本清单列出 HealthDesk 桌面端可能显示的 ${registry.codes.length} 个错误码。错误码说明失败类别；处理时以界面提示为准，按“建议操作”操作即可。若界面显示追踪号，可在反馈时一并提供；请勿附健康记录原文、口令或恢复码。`)
  lines.push('')
  lines.push('| 错误码 | 含义 | 建议操作 | 可重试 |')
  lines.push('|---|---|---|---|')
  for (const c of registry.codes) lines.push(`| \`${esc(c.code)}\` | ${esc(c.title)} | ${esc(c.userAction)} | ${c.retryable ? '是' : '否'} |`)
  lines.push('')
  return lines.join('\n')
}

function replaceBlock(text, start, end, body) {
  const a = text.indexOf(start)
  const b = text.indexOf(end)
  if (a < 0 || b < 0 || b < a) return null
  return text.slice(0, a + start.length) + '\n' + body + '\n' + text.slice(b)
}

export function syncSpec(spec, registry) {
  let out = replaceBlock(spec, CODE_START, CODE_END, renderCodeTable(registry))
  if (out === null) throw new Error('docs/14 缺少规范码表格标记')
  const next = replaceBlock(out, LEGACY_START, LEGACY_END, renderLegacyTable(registry))
  if (next === null) throw new Error('docs/14 缺少旧串映射表格标记')
  return next
}

export function specBlocks(spec) {
  const grab = (start, end) => {
    const a = spec.indexOf(start)
    const b = spec.indexOf(end)
    if (a < 0 || b < 0 || b < a) return null
    return spec.slice(a + start.length, b).replace(/^\n/, '').replace(/\n$/, '')
  }
  return { codes: grab(CODE_START, CODE_END), legacy: grab(LEGACY_START, LEGACY_END) }
}

// ---------- 校验 ----------

export function validate({ registry, spec, messages, scan, catalogText, rustCodesText, publicText }) {
  const errors = []
  const err = (msg) => errors.push(msg)

  if (!registry || typeof registry !== 'object') return ['注册表不是对象']
  if (typeof registry.version !== 'string' || !registry.version) err('registry.version 缺失')
  if (!Array.isArray(registry.domains) || registry.domains.length === 0) err('registry.domains 必须是非空数组')
  if (!Array.isArray(registry.codes) || registry.codes.length === 0) err('registry.codes 必须是非空数组')
  if (!registry.legacy || typeof registry.legacy !== 'object') err('registry.legacy 必须是对象')
  if (!registry.inventory || typeof registry.inventory !== 'object') err('registry.inventory 必须是对象')
  if (errors.length) return errors

  const domains = new Set(registry.domains)
  if (domains.size !== registry.domains.length) err('registry.domains 存在重复域')
  const codes = new Set()
  const messageKeys = new Set()
  for (const [i, c] of registry.codes.entries()) {
    const at = `codes[${i}](${c?.code ?? '?'})`
    if (!c || typeof c !== 'object') { err(`${at}: 不是对象`); continue }
    if (typeof c.code !== 'string' || !CODE_RE.test(c.code)) err(`${at}: code 必须匹配 ${CODE_RE}`)
    else {
      if (codes.has(c.code)) err(`${at}: code 重复`)
      codes.add(c.code)
      const domain = c.code.split('.')[0]
      if (c.domain !== domain) err(`${at}: domain 字段与码前缀不一致`)
      if (!domains.has(domain)) err(`${at}: 域 ${domain} 未在 registry.domains 登记`)
    }
    if (typeof c.messageKey !== 'string' || !MESSAGE_KEY_RE.test(c.messageKey)) err(`${at}: messageKey 必须匹配 ${MESSAGE_KEY_RE}`)
    else if (messageKeys.has(c.messageKey)) err(`${at}: messageKey ${c.messageKey} 重复`)
    else messageKeys.add(c.messageKey)
    for (const field of ['title', 'meaning', 'userAction']) {
      if (typeof c[field] !== 'string' || !c[field].trim()) err(`${at}: ${field} 必须是非空字符串`)
    }
    if (!UI_ACTIONS.includes(c.ui)) err(`${at}: ui 必须是 ${UI_ACTIONS.join('/')} 之一`)
    if (typeof c.retryable !== 'boolean') err(`${at}: retryable 必须是布尔值`)
    if (c.messageKey && MESSAGE_KEY_RE.test(c.messageKey)) {
      const msg = messages.get(c.messageKey)
      if (!msg) err(`${at}: messages.ts 缺少文案键 ${c.messageKey}`)
      else {
        if (!msg.zh.trim() || !msg.en.trim()) err(`${at}: 文案键 ${c.messageKey} 的中英文案不能为空`)
        const pz = placeholders(msg.zh)
        const pe = placeholders(msg.en)
        if (JSON.stringify(pz) !== JSON.stringify(pe)) err(`${at}: 文案键 ${c.messageKey} 中英文占位符不一致`)
        if (msg.occurrences > 1) err(`${at}: 文案键 ${c.messageKey} 在 messages.ts 中重复定义 ${msg.occurrences} 次`)
      }
    }
  }
  for (const key of messages.keys()) {
    if (key.startsWith('err') && !messageKeys.has(key)) err(`messages.ts 存在未登记的 err* 文案键 ${key}`)
  }
  if (!domains.size) err('registry.domains 为空')
  for (const d of domains) {
    if (!registry.codes.some((c) => c.domain === d)) err(`域 ${d} 没有任何规范码`)
  }

  const legacy = registry.legacy
  const referenced = new Set()
  const legacyKeys = Object.keys(legacy)
  for (const key of legacyKeys) {
    const e = legacy[key]
    const at = `legacy["${key}"]`
    if (!e || typeof e !== 'object') { err(`${at}: 不是对象`); continue }
    if (!DISPOSITIONS.includes(e.disposition)) err(`${at}: disposition 必须是 ${DISPOSITIONS.join('/')} 之一`)
    if (!Array.isArray(e.codes) || e.codes.length === 0) { err(`${at}: codes 必须是非空数组`); continue }
    if (new Set(e.codes).size !== e.codes.length) err(`${at}: codes 存在重复`)
    for (const target of e.codes) {
      if (!codes.has(target)) err(`${at}: 映射目标 ${target} 未在 codes 登记`)
      else referenced.add(target)
    }
    if (e.disposition === 'split' && e.codes.length < 2) err(`${at}: split 至少映射到 2 个规范码`)
    if (e.disposition !== 'split' && e.codes.length !== 1) err(`${at}: ${e.disposition} 必须且只能映射到 1 个规范码`)
    if (typeof e.meaning !== 'string' || !e.meaning.trim()) err(`${at}: meaning 必须是非空字符串`)
    if (typeof e.migrated !== 'boolean') err(`${at}: migrated 必须是布尔值`)
    if (!Number.isInteger(e.migratedCount) || e.migratedCount < 0) err(`${at}: migratedCount 必须是非负整数`)
    if (!Number.isInteger(e.count) || e.count < 0) err(`${at}: count 必须是非负整数`)
    if (e.migrated !== (e.count === 0)) err(`${at}: migrated 与 count 不一致（count 为 0 才表示已迁移）`)
    const stat = legacyStat(scan, key)
    if (e.migrated) {
      if (stat) err(`${at}: 已标记迁移，但 p1/core 生产代码仍出现 ${stat.count} 处`)
      if (!Array.isArray(e.files) || e.files.length !== 0) err(`${at}: 已迁移旧串的 files 应为空数组`)
    } else {
      if (!stat) { err(`${at}: p1/core 生产代码中已找不到该字面量，请运行 --sync 标记迁移`); continue }
      if (e.count !== stat.count) err(`${at}: count=${e.count} 与扫描值 ${stat.count} 不一致，请运行 --sync`)
      if (!Array.isArray(e.files) || e.files.length === 0) { err(`${at}: files 必须是非空数组`); continue }
      if (e.files.reduce((n, f) => n + f.count, 0) !== stat.count) err(`${at}: files 计数之和与扫描值 ${stat.count} 不一致，请运行 --sync`)
      const want = JSON.stringify(stat.files)
      if (JSON.stringify(e.files) !== want) err(`${at}: files 分布与扫描结果不一致，请运行 --sync`)
    }
  }
  const fallbackCodes = Array.isArray(registry.fallbackCodes) ? registry.fallbackCodes : []
  if (!Array.isArray(registry.fallbackCodes)) err('registry.fallbackCodes 必须是数组')
  if (new Set(fallbackCodes).size !== fallbackCodes.length) err('registry.fallbackCodes 存在重复')
  for (const c of fallbackCodes) if (!codes.has(c)) err(`fallbackCodes 中的 ${c} 未在 codes 登记`)
  for (const c of registry.codes) {
    if (!referenced.has(c.code) && !fallbackCodes.includes(c.code) && !scan.nativeCodeRefs?.has(rustConstName(c.code))) err(`规范码 ${c.code} 没有旧串映射、原生生产引用或 fallbackCodes（死码）`)
    if (referenced.has(c.code) && fallbackCodes.includes(c.code)) err(`规范码 ${c.code} 既是旧串映射目标又在 fallbackCodes 中`)
  }

  const inv = registry.inventory
  if (!Array.isArray(inv.nonErrorLiterals) || inv.nonErrorLiterals.length === 0) err('inventory.nonErrorLiterals 必须是非空数组')
  else {
    const nonError = inv.nonErrorLiterals
    if (new Set(nonError).size !== nonError.length) err('inventory.nonErrorLiterals 存在重复')
    if (JSON.stringify(nonError) !== JSON.stringify([...nonError].sort())) err('inventory.nonErrorLiterals 必须按字典序排列')
    const nonErrorSet = new Set(nonError)
    for (const v of nonError) {
      if (legacy[v] !== undefined) err(`inventory.nonErrorLiterals 与 legacy 重叠：${v}`)
      if (!scan.byValue.has(v)) err(`inventory.nonErrorLiterals 中的 ${v} 已不在生产代码中，请 --sync 复核`)
    }
    for (const v of scan.byValue.keys()) {
      if (legacy[v] === undefined && !nonErrorSet.has(v)) err(`p1/core 生产代码出现未登记的字面量 ${JSON.stringify(v)}：请判定为错误码（登记 legacy + 规范码）或非错误标识（加入 nonErrorLiterals）`)
    }
    const legacySet = new Set(legacyKeys)
    for (const key of legacyKeys) if (nonErrorSet.has(key)) err(`legacy 与 nonErrorLiterals 重叠：${key}`)
    const expectedNonError = [...scan.byValue.keys()].filter((v) => !legacySet.has(v)).sort()
    if (JSON.stringify([...nonError].sort()) !== JSON.stringify(expectedNonError)) {
      const missing = expectedNonError.filter((v) => !nonErrorSet.has(v))
      const extra = nonError.filter((v) => !expectedNonError.includes(v))
      if (missing.length) err(`inventory.nonErrorLiterals 缺少扫描到的非错误字面量：${missing.join('、')}`)
      if (extra.length) err(`inventory.nonErrorLiterals 含有多余项：${extra.join('、')}`)
    }
  }
  const scannedLegacy = legacyKeys.filter((k) => legacyStat(scan, k))
  const declaredRemaining = legacyKeys.filter((k) => !legacy[k].migrated)
  if (scannedLegacy.length !== declaredRemaining.length) err(`扫描到 ${scannedLegacy.length} 个未迁移旧串，注册表声明仍余 ${declaredRemaining.length} 个`)
  const totalOccurrences = legacyKeys.reduce((n, k) => n + (legacy[k].count ?? 0), 0)
  const migratedOccurrences = legacyKeys.reduce((n, k) => n + (legacy[k].migratedCount ?? 0), 0)
  if (inv.legacyLiterals !== legacyKeys.length) err(`inventory.legacyLiterals=${inv.legacyLiterals} 应为 ${legacyKeys.length}`)
  if (inv.legacyLiteralOccurrences !== totalOccurrences) err(`inventory.legacyLiteralOccurrences=${inv.legacyLiteralOccurrences} 应为 ${totalOccurrences}`)
  const migratedKeys = legacyKeys.filter((k) => legacy[k].migrated).length
  if (inv.legacyLiteralBaseline !== totalOccurrences + migratedOccurrences) err(`inventory.legacyLiteralBaseline=${inv.legacyLiteralBaseline} 应等于仍余 ${totalOccurrences} + 已迁移 ${migratedOccurrences}`)
  if (inv.migratedLegacyLiterals !== migratedKeys) err(`inventory.migratedLegacyLiterals=${inv.migratedLegacyLiterals} 应为 ${migratedKeys}`)
  if (inv.migratedLegacyLiteralOccurrences !== migratedOccurrences) err(`inventory.migratedLegacyLiteralOccurrences=${inv.migratedLegacyLiteralOccurrences} 应为 ${migratedOccurrences}`)
  if (inv.nonErrorLiteralOccurrences !== undefined) {
    const expected = [...scan.byValue.keys()].filter((v) => legacy[v] === undefined).reduce((n, v) => n + scan.byValue.get(v).count, 0)
    if (inv.nonErrorLiteralOccurrences !== expected) err(`inventory.nonErrorLiteralOccurrences=${inv.nonErrorLiteralOccurrences} 应为 ${expected}，请运行 --sync`)
  }
  if (inv.filesScanned !== undefined && inv.filesScanned !== scan.filesScanned) err(`inventory.filesScanned=${inv.filesScanned} 应为 ${scan.filesScanned}，请运行 --sync`)

  const blocks = specBlocks(spec)
  if (blocks.codes === null) err('docs/14 缺少规范码表格标记')
  else if (blocks.codes !== renderCodeTable(registry)) err('docs/14 规范码表格与注册表不一致，请运行 --sync')
  if (blocks.legacy === null) err('docs/14 缺少旧串映射表格标记')
  else if (blocks.legacy !== renderLegacyTable(registry)) err('docs/14 旧串映射表格与注册表不一致，请运行 --sync')

  if (typeof rustCodesText !== 'string') err('缺少 p1/core/src/error_codes.rs 文本')
  else if (rustCodesText !== renderRustCodes(registry)) err('p1/core/src/error_codes.rs 与注册表不一致，请运行 --sync')
  if (typeof catalogText !== 'string') err('缺少 p1/web/src/error-catalog.ts 文本')
  else if (catalogText !== renderCatalog(registry)) err('p1/web/src/error-catalog.ts 与注册表不一致，请运行 --sync')
  if (publicText !== undefined) {
    if (typeof publicText !== 'string') err('缺少 docs/15-错误码公开清单.md 文本')
    else if (publicText !== renderPublicList(registry)) err('docs/15-错误码公开清单.md 与注册表不一致，请运行 --sync')
  }

  return errors
}

// ---------- 同步 ----------

export function applyScan(registry, scan) {
  const next = structuredClone(registry)
  const legacyKeys = Object.keys(next.legacy)
  for (const key of legacyKeys) {
    const e = next.legacy[key]
    const stat = legacyStat(scan, key)
    const prev = e.count ?? 0
    const migratedCount = e.migratedCount ?? 0
    if (!stat) {
      e.migrated = true
      e.migratedCount = migratedCount + prev
      e.count = 0
      e.files = []
      continue
    }
    if (e.migrated) throw new Error(`旧串 ${JSON.stringify(key)} 已标记迁移却又出现在生产代码中`)
    if (stat.count > prev) throw new Error(`旧串 ${JSON.stringify(key)} 出现次数由 ${prev} 增至 ${stat.count}：旧串只减不增，新增错误请使用规范码`)
    e.migrated = false
    e.migratedCount = migratedCount + (prev - stat.count)
    e.count = stat.count
    e.files = stat.files
  }
  const legacySet = new Set(legacyKeys)
  const nonError = [...scan.byValue.keys()].filter((v) => !legacySet.has(v)).sort()
  next.inventory.nonErrorLiterals = nonError
  next.inventory.legacyLiterals = legacyKeys.length
  next.inventory.legacyLiteralOccurrences = legacyKeys.reduce((n, k) => n + next.legacy[k].count, 0)
  next.inventory.migratedLegacyLiterals = legacyKeys.filter((k) => next.legacy[k].migrated).length
  next.inventory.migratedLegacyLiteralOccurrences = legacyKeys.reduce((n, k) => n + next.legacy[k].migratedCount, 0)
  next.inventory.legacyLiteralBaseline = next.inventory.legacyLiteralOccurrences + next.inventory.migratedLegacyLiteralOccurrences
  next.inventory.nonErrorLiteralOccurrences = nonError.reduce((n, v) => n + scan.byValue.get(v).count, 0)
  next.inventory.filesScanned = scan.filesScanned
  return next
}

export function main(argv = process.argv.slice(2)) {
  const inputs = loadInputs()
  if (argv.includes('--sync')) {
    const next = applyScan(inputs.registry, inputs.scan)
    const spec = syncSpec(inputs.spec, next)
    fs.writeFileSync(path.join(REPO_ROOT, REGISTRY_PATH), JSON.stringify(next, null, 2) + '\n')
    fs.writeFileSync(path.join(REPO_ROOT, SPEC_PATH), spec)
    fs.writeFileSync(path.join(REPO_ROOT, RUST_CODES_PATH), renderRustCodes(next))
    fs.writeFileSync(path.join(REPO_ROOT, CATALOG_PATH), renderCatalog(next))
    fs.writeFileSync(path.join(REPO_ROOT, PUBLIC_PATH), renderPublicList(next))
    const after = loadInputs()
    const errors = validate(after)
    if (errors.length) {
      console.error(errors.map((e) => '  - ' + e).join('\n'))
      return 1
    }
    const inv = after.registry.inventory
    console.log(`error-codes: synced — ${after.registry.codes.length} codes, ${inv.legacyLiterals} legacy literals (${inv.migratedLegacyLiterals} migrated, ${inv.legacyLiteralOccurrences} occurrences remaining, ${inv.migratedLegacyLiteralOccurrences} migrated of ${inv.legacyLiteralBaseline}), ${inv.nonErrorLiterals.length} non-error literals, ${after.scan.filesScanned} files`)
    return 0
  }
  const errors = validate(inputs)
  if (errors.length) {
    console.error(`error-codes: ${errors.length} 个问题`)
    console.error(errors.map((e) => '  - ' + e).join('\n'))
    return 1
  }
  const r = inputs.registry
  const inv = r.inventory
  console.log(`error-codes: OK — ${r.codes.length} codes, ${r.domains.length} domains, ${inv.legacyLiterals} legacy literals (${inv.migratedLegacyLiterals} migrated, ${inv.legacyLiteralOccurrences} occurrences remaining, ${inv.migratedLegacyLiteralOccurrences} migrated of ${inv.legacyLiteralBaseline}), ${inv.nonErrorLiterals.length} non-error literals, ${inputs.scan.filesScanned} files`)
  return 0
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exitCode = main()
}
