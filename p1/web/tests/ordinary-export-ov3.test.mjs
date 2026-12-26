import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
const read=p=>fs.readFileSync(new URL(p,import.meta.url),'utf8')
test('OV3 formal writer has exactly the closed native selection and permit DTO IPC, no raw ExportData or parallel fallback',()=>{
 const main=read('../../core/src/main.rs'),low=read('../../core/src/export.rs'),lib=read('../../core/src/lib.rs'),visit=read('../src/Visit.vue')
 assert.match(main,/fn ordinary_export_catalog\([\s\S]*?request:\s*CatalogRequest/)
 assert.match(main,/fn prepare_export\([\s\S]*?request:\s*PrepareRequest/)
 assert.match(main,/fn commit_export\([\s\S]*?request:\s*CommitRequest/)
 assert.match(main,/fn cancel_export\([\s\S]*?request:\s*CancelRequest/)
 assert.doesNotMatch(main+low+lib,/\bExportData\b/)
 assert.doesNotMatch(main,/\.prepare_export\(&token|\.commit_export_guarded\(&token/)
 assert.match(visit,/'ordinary_export_catalog'/)
 assert.match(visit,/'prepare_export'\s*,\s*\{token:[^,]+,request/)
 assert.match(visit,/'commit_export'\s*,\s*\{token:[^,]+,request/)
 assert.doesNotMatch(visit,/'(?:prepare|commit)_export'[\s\S]{0,80}\bdata:/)
})
