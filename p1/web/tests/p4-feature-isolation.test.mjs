import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'

const weather = [
  'p4-w12-history-candidate',
  'p4-location-candidate', 'p4-forecast-smoke',
  'p4-weather-providers-candidate', 'p4-weather-credentials-candidate',
  'p4-weather-commercial-live-candidate', 'p4-weatherapi-live-candidate',
  'p4-weather-qweather-extended-candidate', 'p4-forecast-live-candidate', 'p4-air-live-candidate',
]
const ai = ['p4-runtime-candidate', 'p4-evidence-candidate', 'p4-analysis-transport-candidate']
const p4 = ['p4-settings-candidate', ...weather, ...ai]
// These are dependency features, not features of this crate. Explicitly review
// any new external edge rather than silently ignoring arbitrary "/" or "dep:".
const external = new Set([
  'dep:windows', 'dep:windows-future', 'windows-sys/Win32_System_Com',
  'windows-sys/Win32_Graphics_Gdi', 'windows-sys/Win32_UI_HiDpi',
])

// Node-only, deliberately limited to Cargo.toml's bare feature keys and arrays
// of simple string literals. Unsupported syntax fails closed, not a best-effort
// TOML parser. Cargo still validates the external dependencies themselves.
function readFeatures(manifest) {
  const lines = manifest.split(/\r?\n/).map(line => line.replace(/#.*$/, '').trim())
  const headers = lines.map((line, i) => line === '[features]' ? i : -1).filter(i => i >= 0)
  assert.equal(headers.length, 1, 'expected exactly one [features] table')
  const features = new Map()
  let pending = ''
  for (const line of lines.slice(headers[0] + 1)) {
    if (!line) continue
    if (/^\[[A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+)*\]$/.test(line)) {
      assert.equal(pending, '', 'unfinished feature declaration before next table')
      break
    }
    pending += (pending ? ' ' : '') + line
    if (!pending.endsWith(']')) continue
    const entry = /^([A-Za-z0-9_-]+)\s*=\s*\[(.*)\]$/.exec(pending)
    assert.ok(entry, 'unsupported or malformed feature declaration: ' + pending)
    assert.ok(!features.has(entry[1]), 'duplicate feature: ' + entry[1])
    const items = entry[2].trim() ? entry[2].split(',') : []
    if (items.at(-1)?.trim() === '') items.pop() // trailing TOML comma
    features.set(entry[1], items.map(item => {
      const literal = /^(?:"([A-Za-z0-9_+.:/?-]+)"|'([A-Za-z0-9_+.:/?-]+)')$/.exec(item.trim())
      assert.ok(literal, 'malformed feature dependency: ' + item)
      return literal[1] ?? literal[2]
    }))
    pending = ''
  }
  assert.equal(pending, '', 'unfinished feature declaration')
  for (const [name, dependencies] of features)
    for (const dependency of dependencies)
      assert.ok(features.has(dependency) || external.has(dependency),
        `unknown feature dependency: ${name} -> ${dependency}`)
  return features
}

function closure(features, requested) {
  const pending = [...requested]
  if (features.has('default')) pending.push('default') // Cargo's normal default feature behavior
  const enabled = new Set()
  while (pending.length) {
    const name = pending.pop()
    if (enabled.has(name)) continue
    assert.ok(features.has(name), 'unknown feature: ' + name)
    enabled.add(name)
    pending.push(...features.get(name).filter(edge => !external.has(edge)))
  }
  return enabled
}

function assertIsolated(features, requested, forbidden) {
  for (let mask = 0; mask < 2 ** requested.length; mask++) {
    const seeds = requested.filter((_, i) => (mask & (1 << i)) !== 0)
    const enabled = closure(features, seeds)
    const leaked = forbidden.filter(feature => enabled.has(feature))
    assert.deepEqual(leaked, [], `Cargo feature selection [${seeds.join(', ')}] enables ${leaked.join(', ')}`)
  }
}

const features = readFeatures(readFileSync(new URL('../../core/Cargo.toml', import.meta.url), 'utf8'))

test('default Cargo feature closure contains no P4 capability', () => {
  // New P4 flags must be classified explicitly rather than slipping out of the matrix.
  assert.deepEqual([...features.keys()].filter(name => name.startsWith('p4-')).sort(), [...p4].sort())
  assertIsolated(features, [], p4)
})

test('all 1024 weather, location and smoke feature selections exclude AI runtime, evidence and send', () => {
  assertIsolated(features, weather, ai)
})

test('all 8 AI feature selections exclude weather, location and smoke features', () => {
  assertIsolated(features, ai, weather)
})

test('feature closure check detects indirect cross-domain edges and default leakage', () => {
  const fixture = readFeatures(`[features]
    default = ["normal"]
    normal = []
    weather = [
      "shared", # local only
      "bridge",
    ]
    ai = ['shared']
    shared = []
    bridge = ["ai"]
    [dependencies]
  `)
  assert.deepEqual([...closure(fixture, [])].sort(), ['default', 'normal'])
  assert.throws(() => assertIsolated(fixture, ['weather'], ['ai']), /enables ai/)

  fixture.set('bridge', [])
  fixture.set('ai', ['shared', 'bridge'])
  fixture.set('bridge', ['weather'])
  assert.throws(() => assertIsolated(fixture, ['ai'], ['weather']), /enables weather/)

  fixture.set('normal', ['ai'])
  assert.throws(() => assertIsolated(fixture, [], ['ai']), /enables ai/)
})

test('feature table rejects malformed, duplicate and unknown dependencies instead of losing edges', () => {
  for (const bad of [
    'weather = ["ai",,]', 'weather = ["ai"', 'weather = ["ai" "shared"]',
    'weather = ["missing"]', 'weather = ["dep:not-a-dependency"]',
    'weather = ["missing/feature"]', 'weather = []\nweather = ["ai"]',
  ]) {
    assert.throws(() => readFeatures('[features]\nai = []\nshared = []\n' + bad + '\n[dependencies]\n'),
      {name: 'AssertionError'}, bad)
  }
})

test('w12_isolated_before_builder_default_negative', () => {
  const main = readFileSync(new URL('../../core/src/main.rs', import.meta.url), 'utf8')
  const pre = main.slice(main.indexOf('fn main()'), main.indexOf('tauri::Builder::default()'))
  assert.ok(pre.includes('HEALTHDESK_W12_CANDIDATE'))
  assert.ok(pre.includes('feature="p4-w12-history-candidate"'))
  assert.ok(pre.includes('RootLease::acquire(&paths.root)'))
  assert.ok(pre.includes('set_var("WEBVIEW2_USER_DATA_FOLDER",&paths.profile)'))
  assert.deepEqual([...closure(features, ['p4-w12-history-candidate'])].filter(x=>weather.includes(x)), ['p4-w12-history-candidate'])
})

test('w12_receipt_menu_wrong_product_and_forged_payload_denied', () => {
  const source = name => readFileSync(new URL('../../core/src/' + name + '.rs', import.meta.url), 'utf8')
  const history = source('p4_weather/history')
  assert.doesNotMatch(history, /pub\(super\) fn freeze/)
  for (const owner of ['p4_weather_live','p4_weather_commercial','p4_air_live','p4_location_runtime','p4_weather/cache']) {
    assert.doesNotMatch(source(owner), /PublishedHistory|history::freeze|history::ArchiveInput/)
  }
  assert.doesNotMatch(source('main'), /w12_(?:publish|mint|freeze|fixture)/)
})

test('w12_default_ipc_has_no_write_capability', () => {
  const main=readFileSync(new URL('../../core/src/main.rs',import.meta.url),'utf8')
  assert.match(main,/p4_weather_history_available,/)
  assert.match(main,/#[\[]cfg\(all\(windows,debug_assertions,feature="p4-w12-history-candidate"\)\)\]\s*p4_weather_history,/)
  assert.match(main,/fn invalidate_forecast_live\(\)[\s\S]{1,260}W12_OWNER/)
  assert.doesNotMatch(main,/async fn p4_weather_history\(/)
})
