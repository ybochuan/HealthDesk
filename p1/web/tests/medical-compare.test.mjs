import test from 'node:test'
import assert from 'node:assert/strict'
import * as api from '../src/medical-compare.ts'

const lower = (value, inclusive = true) => ({ value, inclusive })
const rule = { id: 'synthetic.interval', indicatorId: 'synthetic.assay', status: 'comparable',
  unit: 'u/L', requiredContext: { specimen: 'specimen-a', aggregation: 'single' }, kind: 'interval',
  lower: lower('10'), upper: lower('20', false) }
const reading = { indicatorId: rule.indicatorId, unit: rule.unit, value: '10',
  context: { aggregation: 'single', specimen: 'specimen-a' } }
const compare = (v, r = rule, selected = true) => api.compareReading({ ...reading, value: v }, r, selected)
const outcome = relation => ({ state: 'compared', relation })
const rejected = (result, reason) => { assert.equal(result.state, 'unavailable'); assert.equal(result.reason, reason) }

test('nothing is compared without explicit choice; an information-only rule stays informational', () => {
  rejected(compare('10', rule, false), 'notSelected')
  rejected(api.compareReading(reading, rule), 'notSelected')
  rejected(compare('10', { ...rule, status: 'informational' }), 'informationOnly')
})

test('open and closed boundaries and exact decimal precision are preserved', () => {
  assert.deepEqual(compare('10.000'), outcome('within'))
  assert.deepEqual(compare('9.9999999999999999999999'), outcome('below'))
  assert.deepEqual(compare('19.9999999999999999999999'), outcome('within'))
  assert.deepEqual(compare('20'), outcome('above'))
  assert.deepEqual(compare('-0', { ...rule, lower: lower('-2.500'), upper: lower('0') }), outcome('within'))
  assert.deepEqual(compare('-2.51', { ...rule, lower: lower('-2.5'), upper: lower('0') }), outcome('below'))
  const large = { ...rule, lower: lower('9007199254740993'), upper: lower('9007199254740994') }
  assert.deepEqual(compare('9007199254740992', large), outcome('below'))
})

test('a threshold answers only whether its selected numeric predicate holds', () => {
  const upperOnly = { ...rule, kind: 'threshold', lower: undefined, upper: lower('20', false) }
  assert.deepEqual(compare('20', upperOnly), outcome('doesNotMeet'))
  assert.deepEqual(compare('19.99', upperOnly), outcome('meets'))
  assert.deepEqual(compare('20', { ...upperOnly, upper: lower('20') }), outcome('meets'))
  assert.deepEqual(compare('20', { ...rule, kind: 'threshold', lower: lower('21'), upper: undefined }), outcome('doesNotMeet'))
})

test('interpretation never guesses a unit, analyte, context, aggregate or component', () => {
  const check = (changes, reason) => rejected(api.compareReading({ ...reading, ...changes }, rule, true), reason)
  check({ unit: 'U/l' }, 'differentUnit')
  check({ unit: '' }, 'differentUnit')
  check({ indicatorId: 'synthetic.other' }, 'differentIndicator')
  check({ context: { aggregation: 'single' } }, 'missingContext')
  check({ context: { specimen: 'unknown', aggregation: 'single' } }, 'missingContext')
  check({ context: { specimen: 'specimen-b', aggregation: 'single' } }, 'contextMismatch')
  check({ context: { specimen: 'specimen-a', aggregation: 'monthly-average' } }, 'contextMismatch')
  check({ context: Object.create(reading.context) }, 'missingContext')
  for (const value of ['12/8', '10–11', '', 'negative', '≤10', '±', '1e1', '10 mg', '1,0', 'NaN', '9'.repeat(96), 10, ['10','11']]) {
    rejected(compare(value), 'unsupportedValue')
  }
})

test('missing aggregation, malformed or empty bounds and impossible intervals do not produce results', () => {
  for (const r of [
    { ...rule, requiredContext: {} }, { ...rule, requiredContext: null }, { ...rule, requiredContext: {aggregation:'unknown'} },
    { ...rule, kind: 'threshold' }, { ...rule, kind: 'other' }, { ...rule, lower: undefined, upper: undefined },
    { ...rule, lower: lower('21') }, { ...rule, lower: lower('20') },
    { ...rule, lower: lower('1e1') }, { ...rule, lower: { value: '10', inclusive: 'yes' } },
    { ...rule, id: '' }, { ...rule, status: 'draft' }, { ...rule, unit:'' },
  ]) rejected(compare('10', r), 'invalidRule')
  assert.deepEqual(compare('0', { ...rule, lower: lower('0'), upper: lower('0.00') }), outcome('within'))
})

test('parse only explicit report bounds and keep the untouched source text', () => {
  const raw = '  ≤ 05.20  '
  assert.deepEqual(api.parseReportRange(raw), {raw,upper:lower('05.20')})
  assert.deepEqual(api.parseReportRange('> -1.0'), {raw:'> -1.0',lower:lower('-1.0',false)})
  assert.deepEqual(api.parseReportRange('[3.1, 5)'), {raw:'[3.1, 5)',lower:lower('3.1'),upper:lower('5',false)})
  for(const raw of ['原报告未提供', '', '正常', '3–5', '男 < 5，女 < 4', '<5.2 mmol/L', '[5,3]', '(3,3]', '<1e2', '＜5,2']) {
    assert.equal(api.parseReportRange(raw), null, raw)
  }
})

test('same-row comparisons require an explicit click, scalar value, present unit and parseable report range', () => {
  const go = (v,r,u,yes=true) => api.compareReportReading(v,r,u,yes)
  assert.deepEqual(go('5','<5','u/L'),outcome('above'))
  assert.deepEqual(go('5','≤ 5','u/L'),outcome('within'))
  assert.deepEqual(go('4.1','[3, 4.1)','u/L'),outcome('above'))
  rejected(go('4','<5','u/L', false),'notSelected')
  rejected(go('4','<5',''),'differentUnit')
  rejected(go('阴性','<5','u/L'),'unsupportedValue')
  rejected(go('<4','<5','u/L'),'unsupportedValue')
  rejected(go('4','男 < 5；女 < 4','u/L'),'invalidRule')
  rejected(go('4','原报告未提供','u/L'),'invalidRule')
  rejected(go('4/2','3~5','u/L'),'unsupportedValue')
})

test('unspecified endpoints remain unknown at equality, not everywhere', () => {
  for(const span of ['3 - 5','3–5','3～5','3~5','3 至 5','3—5']) {
    const go = value => api.compareReportReading(value,span,'u/L',true)
    assert.deepEqual(go('2.999999999999999'),outcome('below'))
    assert.deepEqual(go('4.999999999999999'),outcome('within'))
    assert.deepEqual(go('5.000000000001'),outcome('above'))
    rejected(go('5.00'),'ambiguousBoundary')
    rejected(go('3.000'),'ambiguousBoundary')
  }
  assert.deepEqual(api.compareReportReading('-2','-3 – -1','u/L',true),outcome('within'))
  for(const span of ['5~3','1 - 2 - 3','3.1–5.2 mmol/L','4(3–5)','3,5']) {
    rejected(api.compareReportReading('4',span,'u/L',true),'invalidRule')
  }
})
