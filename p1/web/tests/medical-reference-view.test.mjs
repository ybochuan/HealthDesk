import assert from 'node:assert/strict'
import test from 'node:test'
import { readFileSync } from "node:fs"
import { referenceMessages } from "../src/medical-reference-copy.ts"
import { canLinkReading, sourceUrl, referenceField, formatBound } from '../src/medical-reference-view.ts'

const d={id:'ldl',nameZh:'低密度脂蛋白胆固醇',nameEn:'LDL cholesterol',aliases:['LDL-C']}
test('link suggestion is exact or explicit stable identity; never fuzzy name/substring',()=>{
 assert.equal(canLinkReading({metric:'ldl-c'},d),true)
 assert.equal(canLinkReading({metric:'LDL'},d),false)
 assert.equal(canLinkReading({metric:'different',indicatorId:'ldl'},d),true)
 assert.equal(canLinkReading({metric:'LDL-C',indicatorId:'other'},d),false)
 assert.equal(canLinkReading({metric:''},d),false)
})
test('raw report fields keep zero, inequality, explicitly absent and unrecorded separate',()=>{
 assert.equal(referenceField('0','zh'),'0');assert.equal(referenceField(' <5.2 ','en'),' <5.2 ')
 assert.notEqual(referenceField('原报告未提供','en'),referenceField('','en'))
})
test('sources must be public HTTPS; no embedded credentials or untrusted URL schemes',()=>{
 assert.equal(sourceUrl('file:///etc/passwd'),null);assert.equal(sourceUrl('https://foo:pw@example.org/a'),null)
 assert.equal(sourceUrl('https://www.nhlbi.nih.gov/health'), 'https://www.nhlbi.nih.gov/health')
})
test('inclusive bounds stay visible, even at zero',()=>{
 assert.equal(formatBound({lower:{value:'0',inclusive:true},upper:{value:'5.2',inclusive:false}},'mmol/L'),'0 ≤ x < 5.2 mmol/L')
 assert.equal(formatBound({upper:{value:'5',inclusive:true}},'%'),'x ≤ 5 %')
})

test('both search hints demonstrate terms in the bundled catalog index',()=>{
 const {indicators}=JSON.parse(readFileSync(new URL('../../core/medical-reference/catalog.json',import.meta.url),'utf8'))
 const terms=indicators.flatMap(r=>[r.id,r.nameZh,r.nameEn,...r.aliases]).map(term=>term.trim().toLowerCase())
 const hints=[referenceMessages.zh.placeholder.split('：')[1],referenceMessages.en.placeholder.replace(/^e\.g\. /,'')]
 for(const hint of hints) for(const example of hint.split(/[、,]/)){
  assert(terms.includes(example.trim().toLowerCase()),example+' is not an indexed search term')
 }
})

test('report-row comparison carries the original locator and uses the already-open viewer',()=>{
 const reports=readFileSync(new URL('../src/Reports.vue',import.meta.url),'utf8')
 const desk=readFileSync(new URL('../src/Desk.vue',import.meta.url),'utf8')
 assert.match(reports,/emit\('reference',row,\{id:reportId,index:rowIndex,open:/)
 assert.match(desk,/if\(point\.open\)\{close\(\);point\.open\(\);return\}/)
})
