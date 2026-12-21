import {test} from 'node:test'
import assert from 'node:assert/strict'
import {parseRow,readingKey} from '../src/importRows.ts'
import {csv} from '../src/sheets.ts'
const cols={date:1,time:0,first:2,second:3,unit:4,note:5}
const read=(date,time='9:07',format='YMD',epoch=false,unit='mmHg',value='120.00')=>parseRow([time,date,value,'79',unit,' note '],cols,'bp','left','mmHg',format,epoch)
test('CSV quotes, UTF-8 BOM, reordered fields and preserved precision',()=>{
 assert.deepEqual(csv('\ufeff日期,备注\n2025-01-01,"A,B"').rows[1],['2025-01-01','A,B'])
 const row=read('2024/2/29')
 assert.deepEqual([row.date,row.time,...row.values,row.note],['2024-02-29','09:07','120.00','79',' note '])
 assert.equal(readingKey(row),readingKey({...row,values:['120','79']}))
 assert.notEqual(readingKey(row),readingKey({...row,time:'09:08'}))
})
test('explicit date order, both Excel epochs and minute precision',()=>{
 assert.equal(read('02/03/2025','9:00','DMY').date,'2025-03-02')
 assert.equal(read('02/03/2025','9:00','MDY').date,'2025-02-03')
 const excel=read('45658','0.5','Excel')
 assert.equal(excel.date,'2025-01-01')
 assert.equal(excel.time,'12:00')
 assert.equal(read('44196','0.5','Excel',true).date,excel.date)
})
test('invalid fields never become guessed data',()=>{
 for(const args of [['2025-02-29'],['2025-03-01',''],['2025-03-01','15:30:02'],['60','0','Excel'],['45658','0.001','Excel']])assert.throws(()=>read(...args),/badDate/)
 assert.throws(()=>read('2025-01-01',undefined,undefined,false,'kPa'),/badUnit/)
 assert.throws(()=>read('2025-01-01',undefined,undefined,false,'mmHg','=1+1'),/input\.invalid/)
})


test('2000 data rows with final newline fit, overflow is rejected',()=>{
 const file='a,b\r\n'+'1,2\r\n'.repeat(2000)
 assert.equal(csv(file).rows.length,2001)
 assert.throws(()=>csv(file+'3,4\r\n'),/sheetError/)
})
