import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import test from 'node:test'
import {CARD_MAX, CARD_MIN, parseCardCache, validCardSelection} from '../src/cards.ts'

const kinds = ['bp', 'pulse', 'weight', 'glucose', 'temp']
const src = name => readFileSync(new URL('../src/' + name, import.meta.url), 'utf8')

test('overview card cache keeps the 4–6 card limit', () => {
  assert.equal(CARD_MIN, 4)
  assert.equal(CARD_MAX, 6)
  assert.deepEqual(parseCardCache(['bp', 'pulse', 'weight', 'glucose'], kinds), ['bp', 'pulse', 'weight', 'glucose'])
  assert.equal(parseCardCache(['bp', 'pulse', 'weight'], kinds), null)
  assert.equal(parseCardCache(['bp', 'bp', 'weight', 'glucose'], kinds), null)
  assert.equal(parseCardCache(['bp', 'pulse', 'weight', 'unknown'], kinds), null)
  assert.equal(parseCardCache(['bp', 'pulse', 'weight', 3], kinds), null)
  assert.equal(parseCardCache('bp', kinds), null)
  assert.equal(parseCardCache(null, kinds), null)
  // 未来指标超过 6 个时，缓存也不允许超过上限。
  const six = ['bp', 'pulse', 'weight', 'glucose', 'temp', 'a']
  const seven = [...six, 'b']
  assert.deepEqual(parseCardCache(six, seven), six)
  assert.equal(parseCardCache(seven, seven), null)
  assert.equal(validCardSelection(['bp', 'pulse', 'weight', 'glucose', 'temp']), true)
  assert.equal(validCardSelection(['bp', 'pulse', 'weight']), false)
  assert.equal(validCardSelection(seven), false)
  assert.equal(validCardSelection(['bp', 'bp', 'weight', 'glucose']), false)
})

test('overview validates the cache before use and bounds custom cards independently from optional body metrics', () => {
  const view = src('Desk.vue')
  assert.ok(src('device-preferences.ts').includes('parseCardCache(v.cards,kinds)'))
  assert.ok(view.includes("decodeWorkspacePreferences(await invoke('workspace_preferences'"))
  assert.ok(!view.includes("localStorage.setItem('ui.cards'"))
  assert.ok(!view.includes('isList(list)&&list.length>=4'))
  assert.ok(view.includes("selection.length<(panel==='edit'?0:CARD_MIN)"))
  assert.ok(view.includes("selection.length>(panel==='edit'?kinds.length:CARD_MAX)"))
  assert.ok(view.includes('selection.value.length<CARD_MIN||selection.value.length>CARD_MAX'))
})
