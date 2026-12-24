import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { stripTypeScriptTypes } from 'node:module'
import {
  normalizeError,
  presentError,
  isKnownErrorCode,
  isErrorCode,
  isLockedError,
  errorMessageKey,
} from '../src/errors.ts'
import { errorCatalog, fallbackErrorCode } from '../src/error-catalog.ts'
import { loadInputs } from '../scripts/error-codes.mjs'

const base = loadInputs()

test('generated catalog mirrors the registry and its copy keys', () => {
  assert.equal(Object.keys(errorCatalog).length, 103)
  assert.deepEqual(Object.keys(errorCatalog), base.registry.codes.map((c) => c.code))
  for (const c of base.registry.codes) {
    assert.deepEqual(errorCatalog[c.code], {
      code: c.code,
      domain: c.domain,
      ui: c.ui,
      retryable: c.retryable,
      messageKey: c.messageKey,
    })
    assert.ok(base.messages.has(c.messageKey), c.code)
  }
  assert.equal(fallbackErrorCode, 'app.unexpected')
  assert.equal(errorCatalog[fallbackErrorCode].messageKey, 'errAppUnexpected')
})

test('normalizeError keeps canonical codes and never echoes unknown values', () => {
  for (const code of Object.keys(errorCatalog)) assert.deepEqual(normalizeError(code), { code })
  for (const junk of ['brandNewFailure', '', 'desktop', 'toString', '__proto__', 'constructor', 'hasOwnProperty']) {
    assert.deepEqual(normalizeError(junk), { code: 'app.unexpected' }, junk)
  }
  // C 阶段已移除旧串兼容层：旧串不再是可识别的拒绝值，不能用于行为分支。
  for (const legacy of ['locked', 'badLogin', 'password', 'privateLocked', 'revisionConflict', 'storage']) {
    assert.deepEqual(normalizeError(legacy), { code: 'app.unexpected' }, legacy)
  }
  for (const junk of [undefined, null, 42, true, new Error('locked'), ['session.locked'], {}, { code: 'not.a.code' }]) {
    assert.deepEqual(normalizeError(junk), { code: 'app.unexpected' })
  }
  assert.deepEqual(normalizeError(new Error('session.locked')), { code: 'session.locked' })
})

test('object payloads keep only a known canonical code and optional traceId', () => {
  assert.deepEqual(normalizeError({ code: 'session.locked' }), { code: 'session.locked' })
  assert.deepEqual(normalizeError({ code: 'session.locked', traceId: 'tr_abc123' }), { code: 'session.locked', traceId: 'tr_abc123' })
  assert.deepEqual(normalizeError({ code: 'session.locked', traceId: '   ' }), { code: 'session.locked' })
  assert.deepEqual(normalizeError({ code: 'session.locked', traceId: 7 }), { code: 'session.locked' })
  // 对象载荷只接受规范码；旧串不是可识别的拒绝值，与裸字符串一致落 app.unexpected。
  assert.deepEqual(normalizeError({ code: 'privateLocked', traceId: 'tr_legacy' }), { code: 'app.unexpected', traceId: 'tr_legacy' })
  assert.deepEqual(normalizeError({ code: 'brandNewFailure', traceId: 'tr_x' }), { code: 'app.unexpected', traceId: 'tr_x' })
  assert.deepEqual(normalizeError({ code: 'session.locked', traceId: 'tr_x', raw: 'secret' }), { code: 'session.locked', traceId: 'tr_x' })
})

test('presentError resolves ui, retryable and messageKey from the catalog', () => {
  assert.deepEqual(presentError('session.locked'), { code: 'session.locked', ui: 'lock', retryable: true, messageKey: 'errSessionLocked' })
  assert.deepEqual(presentError('auth.invalidCredentials'), { code: 'auth.invalidCredentials', ui: 'form', retryable: true, messageKey: 'errAuthInvalidCredentials' })
  assert.deepEqual(presentError('private.credentialInvalid'), { code: 'private.credentialInvalid', ui: 'form', retryable: true, messageKey: 'errPrivateCredentialInvalid' })
  assert.deepEqual(presentError('brandNewFailure'), { code: 'app.unexpected', ui: 'dialog', retryable: true, messageKey: 'errAppUnexpected' })
  assert.deepEqual(presentError({ code: 'storage.failed', traceId: 'tr_1' }), {
    code: 'storage.failed',
    ui: 'toast',
    retryable: true,
    messageKey: 'errStorageFailed',
    traceId: 'tr_1',
  })
  for (const c of Object.values(errorCatalog)) {
    const p = presentError(c.code)
    assert.equal(p.code, c.code)
    assert.equal(p.ui, c.ui)
    assert.equal(p.retryable, c.retryable)
    assert.equal(p.messageKey, c.messageKey)
    assert.ok(base.messages.has(p.messageKey), c.code)
  }
})

test('helpers: isKnownErrorCode, isErrorCode, isLockedError, errorMessageKey', () => {
  assert.equal(isKnownErrorCode('session.locked'), true)
  assert.equal(isKnownErrorCode('locked'), false)
  assert.equal(isKnownErrorCode('toString'), false)
  assert.equal(isKnownErrorCode(7), false)
  assert.equal(isErrorCode('locked', 'session.locked'), false)
  assert.equal(isErrorCode('session.locked', 'session.locked'), true)
  assert.equal(isErrorCode({ code: 'session.locked' }, 'session.locked'), true)
  assert.equal(isLockedError('locked'), false)
  assert.equal(isLockedError('session.locked'), true)
  assert.equal(isLockedError({ code: 'session.locked', traceId: 'tr_1' }), true)
  assert.equal(isLockedError('privateLocked'), false)
  assert.equal(isLockedError('private.previewUnavailable'), false)
  assert.equal(isLockedError('internal.unavailable'), false)
  assert.equal(isLockedError('brandNewFailure'), false)
  assert.equal(isLockedError(null), false)
  assert.equal(isLockedError(''), false)
  assert.equal(errorMessageKey('session.locked'), 'errSessionLocked')
  assert.equal(errorMessageKey('locked'), 'errAppUnexpected')
  assert.equal(errorMessageKey('brandNewFailure'), 'errAppUnexpected')
  assert.equal(errorMessageKey(undefined), 'errAppUnexpected')
})

test('presented message keys exist in both languages and never equal raw backend strings', () => {
  for (const code of Object.keys(errorCatalog)) {
    const p = presentError(code)
    const msg = base.messages.get(p.messageKey)
    assert.ok(msg && msg.zh.trim() && msg.en.trim(), code)
    assert.notEqual(msg.zh, code)
    assert.notEqual(msg.en, code)
  }
})

test('frontend modules route migrated codes through errors.ts instead of raw comparisons', () => {
  const root = new URL('../src/', import.meta.url)
  const offenders = []
  const legacy = Object.keys(base.registry.legacy).filter((name) => !name.includes(' '))
  const raw = new RegExp('(===|!==)\\s*[\'"](' + legacy.join('|') + ')[\'"]')
  for (const name of fs.readdirSync(root)) {
    if (!/\.(vue|ts)$/.test(name)) continue
    const text = fs.readFileSync(new URL(name, root), 'utf8')
    if (raw.test(text)) offenders.push(name)
  }
  assert.deepEqual(offenders, [])
})

test('private space auth still treats grant expiry as a denied credential, not a cleared module', () => {
  const source = fs.readFileSync(new URL('../src/PrivateSpaceV15.vue', import.meta.url), 'utf8')
  const block = stripTypeScriptTypes(
    source.slice(source.indexOf('function mapFailure('), source.indexOf('async function loadStatus(')),
  )
  let cleared = 0
  const errors = {}
  const api = new Function(
    'normalizeError',
    'errorMessageKey',
    'clearModule',
    'dismiss',
    'emit',
    'errors',
    block + '\nreturn { mapFailure, fail }',
  )(normalizeError, errorMessageKey, () => cleared++, () => {}, () => {}, errors)
  assert.equal(api.mapFailure('private.grantExpired', 'auth'), 'pvDenied')
  api.fail('card', 'private.grantExpired', 'auth')
  assert.equal(cleared, 0)
  assert.equal(errors.card, 'pvDenied')
  api.fail('card', 'private.grantExpired', 'write')
  assert.equal(cleared, 1)
  assert.equal(errors.card, 'pvExpired')
})

test('report import maps invalid PDF and limits to dedicated localized messages', () => {
  assert.equal(errorMessageKey(new Error('report.pdfInvalid')), 'errReportPdfInvalid')
  for (const key of ['pdfFileTooLarge', 'pdfTooManyPages', 'pdfTooManyRows']) {
    const msg = base.messages.get(key)
    assert.ok(msg && msg.zh.trim() && msg.en.trim(), key)
  }
  const source = fs.readFileSync(new URL('../src/Reports.vue', import.meta.url), 'utf8')
  assert.match(source, /errorMessageKey\('report\.pdfInvalid'\)/)
  assert.match(source, /pdfFileTooLarge/)
  assert.match(source, /pdfTooManyPages/)
  assert.match(source, /pdfTooManyRows/)
  assert.match(source, /doc\.numPages>40/)
})

test('private space releases newly issued nonces when unmounted before view returns', () => {
  const source = fs.readFileSync(new URL('../src/PrivateSpaceV15.vue', import.meta.url), 'utf8')
  assert.match(source, /function releaseNonce\([\s\S]*private15_revoke/)
  assert.equal((source.match(/if \(!alive\) \{ releaseNonce\(module, nonce\); return \}/g) ?? []).length, 2)
})

test('locked screen imports Input on demand and reference view reuses NOT_PROVIDED', () => {
  const locked = fs.readFileSync(new URL('../src/Locked.vue', import.meta.url), 'utf8')
  assert.match(locked, /from 'tdesign-vue-next\/es\/input'/)
  assert.doesNotMatch(locked, /from 'tdesign-vue-next'/)
  const reference = fs.readFileSync(new URL('../src/MedicalReference.vue', import.meta.url), 'utf8')
  assert.match(reference, /import \{NOT_PROVIDED\} from '\.\/reports\.ts'/)
  assert.doesNotMatch(reference, /'原报告未提供'/)
})
