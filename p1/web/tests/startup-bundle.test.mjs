import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import test from 'node:test'
const src = name => readFileSync(new URL('../src/' + name, import.meta.url), 'utf8')

test('the workbench stays out of the login entry bundle', () => {
  const app = src('App.vue')
  assert.ok(app.includes("const Desk=defineAsyncComponent(()=>import('./Desk.vue'))"))
  assert.ok(!app.includes("import Desk from './Desk.vue'"))
})

test('component libraries are imported through their own entry points', () => {
  const locked = src('Locked.vue')
  assert.ok(locked.includes("import TInput from 'tdesign-vue-next/es/input'"))
  assert.ok(!locked.includes("from 'tdesign-vue-next'"))
})

test('the reference page checks the shared not-provided marker instead of a literal copy', () => {
  const reference = src('MedicalReference.vue')
  assert.ok(reference.includes("import {NOT_PROVIDED} from './reports'"))
  assert.ok(reference.includes('reading.range.trim()!==NOT_PROVIDED'))
  assert.ok(!reference.includes("!=='原报告未提供'"))
})
