import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {
  loadInputs,
  validate,
  renderCodeTable,
  renderLegacyTable,
  renderRustCodes,
  renderCatalog,
  renderPublicList,
  specBlocks,
  scanCore,
  parseMessages,
  legacyStat,
  applyScan,
  UI_ACTIONS,
  DISPOSITIONS,
} from '../scripts/error-codes.mjs'

const base = loadInputs()

const clone = (v) => structuredClone(v)
const expectError = (errors, needle) => {
  assert.ok(errors.some((e) => e.includes(needle)), `expected an error containing ${JSON.stringify(needle)}, got:\n${errors.join('\n')}`)
}
const run = (patch) => validate({ ...base, ...patch })

test('registry, copy keys, inventory and docs/14 tables are in sync', () => {
  assert.deepEqual(run({}), [])
  const r = base.registry
  assert.equal(base.publicText, renderPublicList(r))
  expectError(run({ publicText: 'outdated' }), 'docs/15-错误码公开清单.md')
  // C 阶段基线（2026-12-21，旧字符串兼容层已移除）；后续批次变动时同步更新这些断言与 docs/14。
  assert.equal(r.codes.length, 104)
  assert.equal(r.codes.find(c=>c.code==='ai.evidenceRejected')?.retryable,false)
  assert.ok(base.publicText.includes(`更新于 ${r.updated}`))
  assert.ok(base.publicText.includes(`可能显示的 ${r.codes.length} 个错误码`))
  assert.equal(Object.keys(r.legacy).length, 65)
  assert.equal(r.inventory.filesScanned, base.scan.filesScanned)
  assert.equal(r.inventory.legacyLiteralOccurrences, 0)
  assert.equal(r.inventory.migratedLegacyLiterals, 65)
  assert.equal(r.inventory.migratedLegacyLiteralOccurrences, 481)
  assert.equal(r.inventory.legacyLiteralBaseline, 481)
  assert.equal(r.inventory.nonErrorLiterals.length, 537)
  // B2, C1–C4, E2/W12 DTO and W-S1 serde/route/mode literals are not error codes. The legacy migration baseline stays fixed.
  assert.deepEqual(base.scan.byValue.get('disabled'), { count: 1, files: [{ path: 'p4_weather/service_owner.rs', count: 1 }] })
  assert.ok(r.inventory.nonErrorLiterals.includes('disabled'))
  assert.equal(r.inventory.nonErrorLiteralOccurrences, 1604)
  assert.deepEqual([...r.domains].sort(), [...new Set(r.codes.map((c) => c.domain))].sort())
  assert.equal(new Set(r.codes.map((c) => c.code)).size, r.codes.length)
  assert.equal(new Set(r.codes.map((c) => c.messageKey)).size, r.codes.length)
})

test('every code carries bilingual copy and valid policy fields', () => {
  for (const c of base.registry.codes) {
    assert.ok(UI_ACTIONS.includes(c.ui), c.code)
    assert.equal(typeof c.retryable, 'boolean', c.code)
    const msg = base.messages.get(c.messageKey)
    assert.ok(msg, `missing message ${c.messageKey}`)
    assert.ok(msg.zh.trim() && msg.en.trim(), c.messageKey)
    assert.equal(msg.occurrences, 1, c.messageKey)
    assert.notEqual(msg.zh, c.code)
  }
  for (const [key, e] of Object.entries(base.registry.legacy)) {
    assert.ok(DISPOSITIONS.includes(e.disposition), key)
    assert.equal(e.migrated, e.count === 0, key)
    assert.ok(e.count + e.migratedCount > 0, key)
    assert.equal(e.files.reduce((n, f) => n + f.count, 0), e.count, key)
  }
})

test('legacy entries cover every production error literal, including the spaced one', () => {
  const r = base.registry
  for (const key of Object.keys(r.legacy)) {
    const stat = legacyStat(base.scan, key)
    assert.equal(r.legacy[key].migrated, true, key)
    assert.equal(r.legacy[key].count, 0, key)
    assert.deepEqual(r.legacy[key].files, [], key)
    assert.equal(stat, undefined, `migrated legacy literal ${key} still scanned`)
  }
  assert.equal(r.legacy.locked.migratedCount, 44)
  assert.equal(r.legacy.conflict.migrated, true)
  assert.equal(r.legacy.conflict.migratedCount, 6)
  assert.equal(r.legacy.storage.migratedCount, 20)
  assert.equal(r.legacy['session notifications'].migratedCount, 2)
  assert.equal(r.legacy['session notifications'].disposition, 'renamed')
  assert.deepEqual(r.legacy['session notifications'].codes, ['alert.sessionListenerFailed'])
  assert.equal(base.scan.spaced.has('session notifications'), false)
  assert.equal(Object.values(r.legacy).reduce((n, e) => n + e.migratedCount, 0), 481)
  // 多词 SQL 与日志句子不进入错误码盘点
  assert.ok(!base.scan.byValue.has('SELECT'))
  assert.ok(!r.inventory.nonErrorLiterals.includes('SELECT id FROM reports'))
  assert.ok(!r.inventory.nonErrorLiterals.includes('HealthDesk runtime failed'))
  // 兜底码只用于未知码，不映射任何旧串
  assert.deepEqual(r.fallbackCodes, ['app.unexpected'])
  for (const e of Object.values(r.legacy)) assert.ok(!e.codes.includes('app.unexpected'))
})

test('docs/14 generated blocks equal the renderer output', () => {
  const blocks = specBlocks(base.spec)
  assert.equal(blocks.codes, renderCodeTable(base.registry))
  assert.equal(blocks.legacy, renderLegacyTable(base.registry))
  assert.ok(blocks.codes.includes('`session.locked`'))
  assert.ok(blocks.legacy.includes('`session notifications`'))
})

test('negative: duplicate or malformed code is rejected', () => {
  const registry = clone(base.registry)
  registry.codes.push({ ...registry.codes[0], messageKey: 'errDuplicateCopy' })
  expectError(run({ registry }), '重复')

  const bad = clone(base.registry)
  bad.codes[0].code = 'Session_Locked'
  expectError(run({ registry: bad }), '必须匹配')

  const badUi = clone(base.registry)
  badUi.codes[0].ui = 'alert'
  expectError(run({ registry: badUi }), 'ui 必须是')

  const badDomain = clone(base.registry)
  badDomain.codes[0].domain = 'auth'
  expectError(run({ registry: badDomain }), 'domain 字段与码前缀不一致')
})

test('negative: unknown legacy target, dead code and fallback misuse are rejected', () => {
  const unknown = clone(base.registry)
  unknown.legacy.input.codes = ['input.nope']
  expectError(run({ registry: unknown }), '未在 codes 登记')

  const dead = clone(base.registry)
  dead.codes.push({ ...dead.codes[0], code: 'session.unused', messageKey: 'errSessionUnused' })
  const messages = new Map(base.messages)
  messages.set('errSessionUnused', { zh: '未使用', en: 'Unused', occurrences: 1 })
  expectError(run({ registry: dead, messages }), '死码')

  const fallback = clone(base.registry)
  fallback.legacy.input.codes = ['app.unexpected']
  expectError(run({ registry: fallback }), 'app.unexpected')
})

test('negative: disposition arity is enforced', () => {
  const split = clone(base.registry)
  split.legacy.revisionConflict.codes = ['record.revisionConflict']
  expectError(run({ registry: split }), 'split 至少映射到 2 个规范码')

  const renamed = clone(base.registry)
  renamed.legacy.badLogin.codes = ['auth.invalidCredentials', 'input.invalid']
  expectError(run({ registry: renamed }), '必须且只能映射到 1 个规范码')

  const disposition = clone(base.registry)
  disposition.legacy.badLogin.disposition = 'renamedLater'
  expectError(run({ registry: disposition }), 'disposition 必须是')
})

test('negative: missing copy, placeholder mismatch, duplicates and orphan err* keys are rejected', () => {
  const missing = new Map(base.messages)
  missing.delete('errSessionLocked')
  expectError(run({ messages: missing }), '缺少文案键 errSessionLocked')

  const placeholder = new Map(base.messages)
  placeholder.set('errSessionLocked', { zh: '会话 {n} 已锁定', en: 'Session locked.', occurrences: 1 })
  expectError(run({ messages: placeholder }), '占位符不一致')

  const both = new Map(base.messages)
  both.set('errSessionLocked', { zh: '会话 {n} 已锁定', en: 'Session {n} locked.', occurrences: 1 })
  const ok = run({ messages: both })
  assert.ok(!ok.some((e) => e.includes('占位符')), ok.join('\n'))

  const duplicate = new Map(base.messages)
  duplicate.set('errSessionLocked', { ...duplicate.get('errSessionLocked'), occurrences: 2 })
  expectError(run({ messages: duplicate }), '重复定义')

  const orphan = new Map(base.messages)
  orphan.set('errOrphanCopy', { zh: '孤立文案', en: 'Orphan copy', occurrences: 1 })
  expectError(run({ messages: orphan }), '未登记的 err* 文案键 errOrphanCopy')

  const empty = new Map(base.messages)
  empty.set('errSessionLocked', { zh: ' ', en: 'Locked', occurrences: 1 })
  expectError(run({ messages: empty }), '不能为空')
})

test('negative: inventory drift and unregistered literals are rejected', () => {
  // 构造一条尚未迁移的旧串再篡改 count，确认仍会与扫描值比对。
  const drift = clone(base.registry)
  drift.legacy.input.migrated = false
  drift.legacy.input.count = 1
  drift.legacy.input.migratedCount = 82
  drift.legacy.input.files = [{ path: 'input.rs', count: 1 }]
  const driftScan = clone(base.scan)
  driftScan.byValue.set('input', { count: 1, files: [{ path: 'input.rs', count: 1 }] })
  drift.legacy.input.count = 2
  expectError(run({ registry: drift, scan: driftScan }), '与扫描值 1 不一致')

  const missingNonError = clone(base.registry)
  missingNonError.inventory.nonErrorLiterals = missingNonError.inventory.nonErrorLiterals.filter((v) => v !== 'create')
  expectError(run({ registry: missingNonError }), '缺少扫描到的非错误字面量：create')

  const scan = clone(base.scan)
  scan.byValue.set('brandNewFailure', { count: 1, files: [{ path: 'lib.rs', count: 1 }] })
  expectError(run({ scan }), '未登记的字面量 "brandNewFailure"')

  const total = clone(base.registry)
  total.inventory.legacyLiteralOccurrences = 1
  expectError(run({ registry: total }), 'inventory.legacyLiteralOccurrences')

  const extra = clone(base.registry)
  extra.inventory.nonErrorLiterals = [...extra.inventory.nonErrorLiterals, 'zzzNotInCode']
  expectError(run({ registry: extra }), '已不在生产代码中')
})

test('negative: migrated legacy literals cannot reappear and progress fields are checked', () => {
  const scan = clone(base.scan)
  scan.byValue.set('locked', { count: 1, files: [{ path: 'accounts.rs', count: 1 }] })
  expectError(run({ scan }), '已标记迁移，但 p1/core 生产代码仍出现 1 处')

  const badCount = clone(base.registry)
  badCount.legacy.password.migratedCount = 1
  expectError(run({ registry: badCount }), 'inventory.migratedLegacyLiteralOccurrences')

  const badBaseline = clone(base.registry)
  badBaseline.inventory.legacyLiteralBaseline = 464
  expectError(run({ registry: badBaseline }), 'inventory.legacyLiteralBaseline')

  const badFlag = clone(base.registry)
  badFlag.legacy.password.migrated = false
  expectError(run({ registry: badFlag }), 'migrated 与 count 不一致')

  const badFiles = clone(base.registry)
  badFiles.legacy.password.files = [{ path: 'accounts.rs', count: 1 }]
  expectError(run({ registry: badFiles }), '已迁移旧串的 files 应为空数组')

  const vanished = clone(base.registry)
  vanished.legacy.password.migrated = false
  vanished.legacy.password.count = 2
  vanished.legacy.password.files = [{ path: 'accounts.rs', count: 2 }]
  vanished.legacy.password.migratedCount = 0
  expectError(run({ registry: vanished }), '已找不到该字面量')
})

test('negative: generated Rust constants and web catalog drift are rejected', () => {
  expectError(
    run({ rustCodesText: base.rustCodesText.replace('SESSION_LOCKED', 'SESSION_LOCKED_X') }),
    'p1/core/src/error_codes.rs 与注册表不一致',
  )
  expectError(
    run({ catalogText: base.catalogText.replace("fallbackErrorCode = 'app.unexpected'", "fallbackErrorCode = 'input.invalid'") }),
    'p1/web/src/error-catalog.ts 与注册表不一致',
  )
  expectError(run({ catalogText: null }), '缺少 p1/web/src/error-catalog.ts 文本')
  expectError(run({ rustCodesText: null }), '缺少 p1/core/src/error_codes.rs 文本')
  assert.equal(renderRustCodes(base.registry), base.rustCodesText)
  assert.equal(renderCatalog(base.registry), base.catalogText)
  assert.ok(base.rustCodesText.includes('pub const SESSION_LOCKED: &str = "session.locked";'))
  assert.ok(base.rustCodesText.includes('pub const APP_UNEXPECTED: &str = "app.unexpected";'))
})

test('negative: docs/14 table drift is rejected', () => {
  const spec = base.spec.replace('| `session.locked` | session |', '| `session.locked` | auth |')
  expectError(run({ spec }), '规范码表格与注册表不一致')
  const spec2 = base.spec.replace('| `badLogin` | `renamed` |', '| `badLogin` | `merged` |')
  expectError(run({ spec: spec2 }), '旧串映射表格与注册表不一致')
  const noMarkers = base.spec.replace('<!-- error-codes:codes:start -->', '')
  expectError(run({ spec: noMarkers }), '缺少规范码表格标记')
})

test('scanner ignores tests, comments, char literals and raw strings', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hd-ec-'))
  try {
    const src = path.join(dir, 'p1', 'core', 'src')
    fs.mkdirSync(path.join(src, 'sub'), { recursive: true })
    fs.writeFileSync(path.join(src, 'a.rs'), [
      'pub fn f() -> Result<()> {',
      '  // Err("commentedOut")',
      '  /* Err("blockCommented") */',
      '  let _ = \'x\';',
      '  let _ = r#"Err("rawAlpha")"#;',
      '  let _ = "plainBeta";',
      '  let _ = "two words here";',
      '  #[cfg(test)]',
      '  if true { return Err("inlineTest"); }',
      '  Err("prodAlpha")',
      '}',
      '#[cfg(test)]',
      'mod tests { #[test] fn t() { let _ = "modTest"; } }',
      '',
    ].join('\n'))
    fs.writeFileSync(path.join(src, 'sub', 'b.rs'), 'pub fn g() -> Result<()> { Err("subBeta") }\n')
    fs.writeFileSync(path.join(src, 'x_tests.rs'), 'pub fn h() -> Result<()> { Err("fileTest") }\n')
    const scan = scanCore(dir)
    assert.equal(scan.filesScanned, 2)
    assert.deepEqual([...scan.byValue.keys()].sort(), ['plainBeta', 'prodAlpha', 'subBeta'])
    assert.equal(scan.byValue.has('rawAlpha'), false)
    assert.equal(scan.byValue.get('plainBeta').count, 1)
    assert.equal(scan.byValue.has('inlineTest'), false)
    assert.equal(scan.byValue.has('modTest'), false)
    assert.equal(scan.byValue.has('fileTest'), false)
    assert.equal(scan.byValue.has('commentedOut'), false)
    assert.equal(scan.byValue.has('blockCommented'), false)
    assert.equal(scan.spaced.get('two words here').count, 1)
  } finally {
    fs.rmSync(dir, { recursive: true, force: true })
  }
})

test('applyScan rebuilds counts and non-error whitelist from a scan', () => {
  const next = applyScan(base.registry, base.scan)
  assert.deepEqual(next.legacy, base.registry.legacy)
  assert.deepEqual(next.inventory, base.registry.inventory)
  assert.deepEqual(next.inventory.nonErrorLiterals, base.registry.inventory.nonErrorLiterals)
  assert.equal(next.inventory.legacyLiteralOccurrences, 0)
  assert.equal(next.inventory.migratedLegacyLiterals, 65)
  assert.equal(next.inventory.migratedLegacyLiteralOccurrences, 481)
  assert.equal(next.inventory.legacyLiteralBaseline, 481)
  assert.equal(next.inventory.nonErrorLiteralOccurrences, 1604)
})

test('applyScan records migration progress and enforces monotonic legacy literals', () => {
  // 以 B2 终态为底，回退 input/invalid/storage 三项到迁移前的数量，重新演示迁移记账。
  const before = clone(base.registry)
  const seed = { input: 83, invalid: 116, storage: 20 }
  for (const [key, count] of Object.entries(seed)) {
    before.legacy[key].migrated = false
    before.legacy[key].count = count
    before.legacy[key].migratedCount = 0
    before.legacy[key].files = [{ path: `${key}.rs`, count }]
  }
  const beforeScan = clone(base.scan)
  for (const [key, count] of Object.entries(seed)) {
    beforeScan.byValue.set(key, { count, files: [{ path: `${key}.rs`, count }] })
  }
  const inputCount = seed.input
  const invalidCount = seed.invalid
  const migratedTotal = inputCount + invalidCount + 1
  const migrated = clone(beforeScan)
  migrated.byValue.delete('input')
  migrated.byValue.delete('invalid')
  migrated.byValue.set('storage', { count: seed.storage - 1, files: [{ path: 'storage.rs', count: seed.storage - 1 }] })
  const next = applyScan(before, migrated)
  assert.equal(next.legacy.input.migrated, true)
  assert.equal(next.legacy.input.count, 0)
  assert.deepEqual(next.legacy.input.files, [])
  assert.equal(next.legacy.input.migratedCount, inputCount)
  assert.equal(next.legacy.invalid.migratedCount, invalidCount)
  assert.equal(next.legacy.storage.migrated, false)
  assert.equal(next.legacy.storage.count, seed.storage - 1)
  assert.equal(next.legacy.storage.migratedCount, 1)
  assert.equal(next.inventory.legacyLiteralOccurrences, seed.input + seed.invalid + seed.storage - migratedTotal)
  assert.equal(next.inventory.migratedLegacyLiterals, 65 - 1)
  assert.equal(next.inventory.migratedLegacyLiteralOccurrences, 481 - (seed.input + seed.invalid + seed.storage) + migratedTotal)
  assert.equal(next.inventory.legacyLiteralBaseline, 481)
  // 重放同一扫描结果幂等
  const again = applyScan(next, migrated)
  assert.deepEqual(again.legacy, next.legacy)
  assert.deepEqual(again.inventory, next.inventory)
  // 旧串只减不增
  const increased = clone(beforeScan)
  increased.byValue.set('input', { count: inputCount + 1, files: [{ path: 'input.rs', count: inputCount + 1 }] })
  assert.throws(() => applyScan(before, increased), /只减不增/)
  // 已迁移旧串重新出现在生产代码
  const resurrected = clone(base.scan)
  resurrected.byValue.set('locked', { count: 1, files: [{ path: 'accounts.rs', count: 1 }] })
  assert.throws(() => applyScan(base.registry, resurrected), /已标记迁移/)
})

test('message parser keeps last definition like the JS object literal does', () => {
  const parsed = parseMessages("const pairs={a:['一','One'],b:['二','Two'],a:['三','Three']}")
  assert.equal(parsed.get('a').zh, '三')
  assert.equal(parsed.get('a').occurrences, 2)
})

test('new native error code admission uses real qualified production references', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hd-ec-native-'))
  try {
    const core = path.join(dir, 'p1/core/src')
    fs.mkdirSync(core, { recursive: true })
    fs.writeFileSync(path.join(core, 'accounts.rs'), [
      'fn real() { return Err(ec::SESSION_NEW); }',
      '// Err(ec::SESSION_COMMENT)',
      'const S: &str = "Err(ec::SESSION_STRING)";',
      '#[cfg(test)] fn test_only() { Err(ec::SESSION_TEST); }',
      'use crate::error_codes::SESSION_IMPORT_ONLY;',
    ].join('\n'))
    fs.writeFileSync(path.join(core, 'error_codes.rs'), 'const C: &str = ec::SESSION_GENERATED;')
    const scan = scanCore(dir)
    assert.deepEqual([...(scan.nativeCodeRefs ?? [])], ['SESSION_NEW'])
    const registry = clone(base.registry)
    registry.codes.push({ ...registry.codes[0], code: 'session.new', messageKey: 'errSessionNew' })
    const messages = new Map(base.messages)
    messages.set('errSessionNew', { zh: '新错误', en: 'New error', occurrences: 1 })
    const result = run({ registry, messages, scan: { ...base.scan, nativeCodeRefs: scan.nativeCodeRefs } })
    assert.ok(!result.some(e => e.includes('session.new') && e.includes('死码')), result.join('\n'))
    expectError(run({ registry, messages, scan: { ...base.scan, nativeCodeRefs: new Set() } }), 'session.new')
  } finally {
    fs.rmSync(dir, { recursive: true, force: true })
  }
})

test('generated registry verification tolerates Windows CRLF checkout only', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hd-ec-crlf-'))
  try {
    const root = path.resolve(import.meta.dirname,'../../..')
    const texts = [
      'docs/error-codes.json', 'docs/14-错误码与错误处理方案.md',
      'docs/15-错误码公开清单.md', 'p1/web/src/messages.ts',
      'p1/web/src/error-catalog.ts', 'p1/core/src/error_codes.rs',
    ]
    for (const rel of texts) {
      const f = path.join(dir,rel)
      fs.mkdirSync(path.dirname(f), {recursive:true})
      fs.writeFileSync(f,fs.readFileSync(path.join(root,rel),'utf8').replace(/\r?\n/g,'\r\n'))
    }
    const windows = loadInputs(dir)
    assert.equal(windows.spec, base.spec)
    assert.equal(windows.catalogText, renderCatalog(base.registry))
    assert.equal(windows.rustCodesText, renderRustCodes(base.registry))
    assert.equal(windows.publicText, renderPublicList(base.registry))
    // Normalizing EOL must not bless altered generated definitions.
    fs.appendFileSync(path.join(dir,'p1/core/src/error_codes.rs'),'// drift\r\n')
    assert.notEqual(loadInputs(dir).rustCodesText,renderRustCodes(base.registry))
  } finally { fs.rmSync(dir,{recursive:true,force:true}) }
})
