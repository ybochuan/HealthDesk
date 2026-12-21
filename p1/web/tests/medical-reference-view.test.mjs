import assert from 'node:assert/strict'
import test from 'node:test'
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
