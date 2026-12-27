import {test} from 'node:test'
import assert from 'node:assert/strict'
import {receiptQuery,localCounts} from '../src/local-receipt.ts'
test('M3 local comparison retains the exact original locator and omits caller authority',()=>{
 const form={bindingId:'a'.repeat(32),generation:'3',sourceInstance:'demo-01',batchId:'weight-01',digest:'b'.repeat(64)}
 assert.deepEqual(receiptQuery({...form,memberId:'other'}),{...form,generation:3})
 for(const patch of [{generation:'0'},{generation:'1e2'},{generation:'4294967296'},{digest:form.digest+'a'},{batchId:' weight-01'},{bindingId:''},{sourceInstance:''}])
  assert.equal(receiptQuery({...form,...patch}),null)
})
test('M3 counts distinguish all unchanged from unconfirmed',()=>{
 const hit={batchId:'b',inserted:0,revised:0,unchanged:2}
 assert.deepEqual(localCounts(hit,'b'),{inserted:0,revised:0,unchanged:2})
 for(const data of [null,{},true,{...hit,batchId:'c'},{...hit,revised:-1},{...hit,unchanged:0},{...hit,inserted:99},{...hit,inserted:'0'}])
  assert.equal(localCounts(data,'b'),null)
})
