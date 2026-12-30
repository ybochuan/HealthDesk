import test from 'node:test'
import assert from 'node:assert/strict'
import * as labels from './copy.ts'
import v1 from '../../core/medical-reference/catalog.json' with {type:'json'}

test('exact approved bilingual reference notices, with concise entry copy',()=>{
 assert.deepEqual(labels.copy.referenceBrief,[
  '仅供健康科普与资料查阅参考，不替代专业医疗意见。',
  'For general health education and reference only; does not replace professional medical advice.'
 ])
 assert.deepEqual(labels.copy.referenceFull,[
  '本知识库仅供健康科普与资料查阅参考，不作为权威医学结论、诊断或治疗依据，不能替代专业医疗意见。如对健康状况、检查结果或内容有疑问，请咨询合格的专业人员或医疗机构。',
  'This library is for general health education and reference only. It is not an authoritative medical conclusion, a diagnosis, or a basis for treatment, and it does not replace professional medical advice. If you have questions about your health, test results, or the content, consult a qualified health professional or healthcare institution.'
 ])
})
test('source stage initial and title-only remain distinct; absent/unknown is explicitly unverified',()=>{
 assert.equal(typeof labels.sourceNotice,'function')
 for(const [language,index] of [['zh',0],['en',1]]){
  assert.equal(labels.sourceNotice('initial',language).stage,labels.copy.checked[index])
  assert.equal(labels.sourceNotice('title-only',language).stage,labels.copy.titleOnly[index])
  for(const stage of ['unknown','',undefined,'unexpected']){
   assert.equal(labels.sourceNotice(stage,language).stage,labels.copy.sourceUnverified[index])
  }
 }
})
test('34 frozen V1 sources have no structured original or check date; versions are never treated as dates',()=>{
 assert.equal(v1.sources.length,34)
 assert.equal(typeof labels.sourceNotice,'function')
 for(const source of v1.sources){
  assert.deepEqual(Object.keys(source).sort(),['id','locator','publisher','titleEn','titleZh','url','version'])
  for(const [language,index] of [['zh',0],['en',1]]){
   const notes=labels.sourceNotice(source.stage,language)
   assert.equal(notes.originalDate,labels.copy.originalDateUnknown[index])
   assert.equal(notes.checkDate,labels.copy.checkDateUnknown[index])
   assert.ok(!notes.originalDate.includes(source.version))
   assert.ok(!/20\d\d|YYYY|未标注日期|No date shown/i.test(notes.originalDate))
  }
 }
})
test('source-less synthetic detail has a visible missing-source label and engineering fences remain',()=>{
 assert.deepEqual(labels.copy.sourceMissing,['来源待核实（暂无关联来源）','Source not yet verified (no linked source)'])
 assert.deepEqual(labels.copy.rights,['未批准分发','Distribution blocked'])
 assert.deepEqual(labels.copy.hold,['正文待授权核对，暂不展示。','Text withheld pending rights review.'])
 assert.deepEqual(labels.copy.note,['仅供工程核对，不能用于个人判读。','Engineering preview only. Do not use for personal interpretation.'])
})
