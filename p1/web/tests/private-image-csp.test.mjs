import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

test('local revoked object URLs are permitted for image previews only',()=>{
  const config=JSON.parse(readFileSync(new URL('../../core/tauri.conf.json',import.meta.url),'utf8'))
  const directives=Object.fromEntries(config.app.security.csp.split(';').map(s=>{
    const [name,...values]=s.trim().split(/\s+/);return [name,values]
  }))
  assert.deepEqual(directives['img-src'],["'self'",'data:','blob:'])
  assert.deepEqual(Object.entries(directives).filter(([,v])=>v.includes('blob:')).map(([k])=>k),['img-src'])
  assert.deepEqual(directives['script-src'],["'self'"])
  assert.deepEqual(directives['connect-src'],['ipc:','http://ipc.localhost'])
  assert.deepEqual(directives['object-src'],["'none'"])
  assert.deepEqual(directives['frame-src'],["'none'"])
})
