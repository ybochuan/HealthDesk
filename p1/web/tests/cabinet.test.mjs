import test from 'node:test'
import assert from 'node:assert/strict'
import { stockPreview, validLot } from '../src/cabinet.ts'

const lot = { category:'medicine', name:'Example', owner:'Family', batch:'A', unit:'mL', balance:'0.10',
  location:'Drawer', purchased:'2020-01-01', opened:'2020-02-01', expires:'2022-01-01' }
const today = '2024-01-01'
const change = (direction,amount,date=today) => stockPreview(lot,{direction,amount,date},today)

test('lot fields and calendar dates are checked without converting units', () => {
  assert.equal(validLot(lot,today),true)
  for (const invalid of [{unit:' '},{opened:'2019-01-01'},{expires:'2023-02-29'},{purchased:'2100-01-01'},{balance:'1e5'}]) {
    assert.equal(validLot({...lot,...invalid},today),false)
  }
})
test('stock review uses exact decimals, absolute counts and separate movements', () => {
  assert.deepEqual(change('receive','0.20'),{after:'0.3',difference:'0.2'})
  assert.deepEqual(change('issue','0.001'),{after:'0.099',difference:'-0.001'})
  assert.deepEqual(change('count','10'),{after:'10',difference:'9.9'})
  assert.deepEqual(change('correct','0'),{after:'0',difference:'-0.1'})
  assert.deepEqual(change('dispose','0.10'),{after:'0',difference:'-0.1'})
  assert.equal(lot.balance,'0.10')
})
test('invalid or excessive movements and premature disposal are blocked', () => {
  for (const amount of ['0.100001','-1','0','1e-2','.1','0.0000001','1.','']) assert.equal(change('issue',amount),null)
  assert.equal(change('dispose','0.1',lot.expires),null)
  assert.equal(change('receive','1','2025-01-01'),null)
  assert.equal(change('receive','999999999999.999999'),null)
})
