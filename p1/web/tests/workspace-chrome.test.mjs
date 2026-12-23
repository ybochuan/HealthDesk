import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import test from 'node:test'
import {manualFoldForResize,sidebarFold} from '../src/workspace-nav.ts'
const src=name=>readFileSync(new URL('../src/'+name,import.meta.url),'utf8')
test('sidebar follows width until the user explicitly chooses a mode',()=>{
 for(const small of [false,true,false]){
  assert.equal(sidebarFold(small,null),small)
  assert.equal(sidebarFold(small,true),true)
  assert.equal(sidebarFold(small,false),false)
 }
})
test('crossing the 1200 px breakpoint drops the manual fold choice from the old width',()=>{
 // 从宽变窄或从窄变宽都回到新宽度的默认状态；同一宽度内手动选择保持不变。
 for(const manual of [null,true,false]){
  assert.equal(manualFoldForResize(true,false,manual),null)
  assert.equal(manualFoldForResize(false,true,manual),null)
  assert.equal(manualFoldForResize(true,true,manual),manual)
  assert.equal(manualFoldForResize(false,false,manual),manual)
 }
 const view=src('Desk.vue')
 assert.ok(view.includes('manualFoldForResize(compactWidth.value,rail.matches,manualFold.value)'))
 assert.ok(view.includes('if(compactWidth.value!==rail.matches){'))
})

test('narrow navigation is separate and preserves current page and a compact brand',()=>{
 const view=src('Desk.vue')
 assert.match(view,/matchMedia\('\(width < 1200px\)'\)/)
 assert.match(view,/narrow\?open\('navigation'\):toggleSidebar\(\)/)
 assert.match(src('WindowChrome.vue'),/<BrandMark/)
 assert.match(view,/v-if="panel==='navigation'"/)
 assert.match(src('WindowChrome.vue'),/workspace-settings/);assert.match(src('WindowChrome.vue'),/chrome-more/);assert.doesNotMatch(view,/data-test="narrow-settings"|data-test="workspace-settings"/)
 assert.match(view,/aria-current/)
})
test('lab tooltip shares daily trend color tokens',()=>{
 for(const file of ['Trend.vue','LabTrends.vue'])
  assert.match(src(file),/trendTooltipColors\(/)
})

test('navigation, settings and backup share the accessible viewport-bounded dialog',()=>{
 const view=src('Desk.vue')
 const dialog=src('P2Dialog.vue')
 const css=src('app.css')
 assert.ok(view.includes(':key="panel" :visible="true"'))
 assert.ok(view.includes('v-else-if="panel===\'edit\'||panel===\'custom\'"'))
 assert.ok(dialog.includes("watch([() => props.visible, anchor], () => void nextTick(opened), {flush:'post'})"))
 assert.ok(view.includes('data-dialog-initial-focus="!reminderSettingsEntry||undefined" v-model="locale"'))
 assert.ok(view.includes('data-dialog-initial-field>{{t(\'passBackup\')}}'))
 assert.ok(dialog.includes("dialog.setAttribute('aria-modal', 'true')"))
 assert.ok(dialog.includes('querySelector<HTMLElement>(\'[data-dialog-initial-focus], [data-dialog-initial-field] input\')'))
 assert.match(css,/\.t-dialog\.p2-form-dialog\s*\{[^}]*max-height:calc\(100dvh - 24px\)/)
})

test('closing a workspace dialog falls back to the visible navigation trigger',()=>{
 const view=src('Desk.vue')
 assert.ok(view.includes('ref="navToggle"'))
 assert.ok(view.includes("if(!button||document.activeElement!==button)navToggle.value?.focus"))
})
test('notification settings have an initial focus target before the async read completes',()=>{
 const view=src('Desk.vue')
 assert.ok(view.includes("openSettings('notifications')"))
 assert.ok(view.includes("settingsCenter.value?.focusTitle()"))
 assert.ok(view.includes('<h3 tabindex="-1" :data-dialog-initial-focus="reminderSettingsEntry||undefined"'))
 assert.ok(!view.includes("querySelector<HTMLElement>('[data-test=alert-private]')?.focus()"))
})

test('quick entry drawer has modal semantics and captures keyboard traversal',()=>{
 const view=src('Desk.vue')
 assert.ok(view.includes('role="dialog" aria-modal="true" aria-labelledby="quick-entry-title"'))
 assert.ok(view.includes('@keydown.tab="keepQuickFocus"'))
 assert.ok(view.includes('ref="quickMetric"'))
 assert.ok(view.includes('watch(quickMetric,'))
})
