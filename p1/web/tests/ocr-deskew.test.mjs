import test from 'node:test'
import assert from 'node:assert/strict'
import {deskewAngle,recoverDeskewRows} from '../src/ocr.ts'
const line=(text,x,y,w=60,h=25,confidence=.98)=>({text,confidence,rect:[x,y,w,h]})
const heads=[line('项目',100,220),line('上次',410,220),line('本次',610,220),line('单位',800,220)]
const data=[line('采样日期2026-10-01',90,100,260),...heads,line('血糖',100,350),line('8.04',410,350),line('5.17',610,350),line('mmol/L',800,350,100)]
const tilt=(lines,s)=>lines.map(l=>({...l,rect:[l.rect[0],l.rect[1]+Math.round(s*(l.rect[0]+l.rect[2]/2-500)),...l.rect.slice(2)]}))
test('only clearly tilted, unique four-column tables qualify in either direction',()=>{
 for(const s of [-.075,.075]){
  const a=deskewAngle(tilt(data,s),1240,1400)
  assert(Math.sign(a)===Math.sign(s)&&Math.abs(a)>.07&&Math.abs(a)<.09)
 }
 for(const lines of [data,tilt(data,.16),tilt(data.filter(l=>l.text!=='本次'),.075),
  tilt([...data,line('本次',610,690)],.075),
  tilt(data.map(l=>l.text==='本次'?{...l,confidence:.7}:l),.075),
  tilt(data.map(l=>l.text==='本次'?{...l,text:'结果'}:l),.075)
 ])assert.equal(deskewAngle(lines,1240,1400),null)
})
test('retry must preserve column order, original numeric token, date safety, and original source box',()=>{
 const raw=tilt(data,-.075),a=deskewAngle(raw,1240,1400)
 const rerun=(lines,original=raw)=>recoverDeskewRows(original,lines,3,a,1240,1400)
 const rows=rerun(data)
 assert.equal(rows.length,1)
 assert.equal(rows[0].value,'5.17')
 assert.equal(rows[0].date,'2026-10-01')
 assert.equal(rows[0].page,3)
 assert.deepEqual(rows[0].rect,raw.find(l=>l.text==='5.17').rect)
 assert.deepEqual(rerun(data.map(l=>l.text==='5.17'?{...l,text:'5.11'}:l)),[])
 assert.deepEqual(rerun(data.map(l=>l.text==='本次'?{...l,text:'上次'}:l.text==='上次'?{...l,text:'本次'}:l)),[])
 assert.equal(rerun(data,raw.map(l=>l.text.includes('采样')?{...l,text:'采样日期2026-10-02'}:l))[0].date,'')
})
