import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
const read=(name)=>readFileSync(new URL(name,import.meta.url))
const svg=(n)=>read('../public/brand/'+n).toString()
test('all live brand surfaces use one theme-aware identity, compact mark stays accessible',()=>{
  const component=read('../src/BrandMark.vue').toString()
  for(const path of ['Gate','Locked','WindowChrome']) assert.match(read('../src/'+path+'.vue').toString(),/<BrandMark\b/)
  assert.match(component,/theme-mode=dark/)
  assert.match(component,/aria-label="HealthDesk"/)
  assert.match(component,/brand-lockup-dark\.svg/)
  assert.match(component,/brand-heart\.svg/)
  assert.match(read('../index.html').toString(),/href="\/brand\/favicon\.svg"/)
})
test('web and PWA assets keep transparent lockups and valid relative manifest icon targets',()=>{
  for(const name of ['brand-lockup.svg','brand-lockup-dark.svg']){
    const data=svg(name)
    assert.match(data,/id="heart-without-tile"/);assert.match(data,/id="kaushan-outlined"/)
    assert.doesNotMatch(data,/<rect\b|<text\b/)
  }
  const manifest=JSON.parse(read('../public/brand/site.webmanifest').toString())
  assert.equal(manifest.start_url,'../')
  assert.equal(manifest.scope,'../')
  for(const icon of manifest.icons){
    const png=read('../public/brand/'+icon.src);const n=Number(icon.sizes.split('x')[0])
    assert.equal(png.readUInt32BE(16),n);assert.equal(png.readUInt32BE(20),n)
  }
  assert.ok(manifest.icons.some(x=>x.purpose==='maskable'))
})
test('Windows application icon keeps the verified multi-resolution frames',()=>{
  const buffer=read('../../core/icons/icon.ico')
  assert.equal(buffer.readUInt16LE(2),1)
  const sizes=Array.from({length:buffer.readUInt16LE(4)},(_,i)=>buffer[6+i*16]||256)
  for(const n of [16,24,32,48,256]) assert.ok(sizes.includes(n))
  assert.match(read('../../offline.nsi').toString(),/^Icon "core\\icons\\icon\.ico"/m)
})
