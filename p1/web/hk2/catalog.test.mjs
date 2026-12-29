import assert from 'node:assert/strict'
import test from 'node:test'
import {execFileSync} from 'node:child_process'
import {match,reader} from './catalog.ts'

const data=JSON.parse(execFileSync('python',['-B','hk2/project.py'],{encoding:'utf8'}))
test('bounded projection and literal discovery',()=>{
  assert.equal(data.domains.length,8)
  assert.equal(data.entries.length,34)
  assert.equal(data.sources.length,34)
  assert.equal(data.entries.filter(x=>x.kind==='metric').length,33)
  assert.ok(data.entries.every(x=>!x.rules&&!x.legacy&&!x.member))
  assert.equal(data.entries.find(x=>x.id==='temp').sections.length,0)
  for(const q of ['  ','%','*','_','\0','a'.repeat(129)]) assert.deepEqual(match(data.entries,q),[])
  for(const q of ['ｂｐ','xueya','血压']) assert.ok(match(data.entries,q).some(x=>x.id==='bp'))
  assert.deepEqual(match(data.entries,'样例','sexual').map(x=>x.id),['demo-privacy'])
})
test('stale, missing and withdrawn details never return',async()=>{
  const r=reader(data)
  const a=r.read('bp')
  r.clear()
  assert.equal(await a,null)
  await assert.rejects(r.read('missing'))
  assert.equal((await r.read('bp')).id,'bp')
  r.withdraw()
  await assert.rejects(r.read('bp'))
})
