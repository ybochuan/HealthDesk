import test from 'node:test'
import assert from 'node:assert/strict'
import {ocrUnitIssue} from '../src/ocr.ts'
test('OCR distinguishes an unreadable unit from a recognizable but mismatched one',()=>{
 const check=(metric,unit,confidence=.99)=>ocrUnitIssue({metric,unit,confidence})
 assert.equal(check('血红蛋白','7/6'),'unknown')
 assert.equal(check('空腹血糖','U/L'),'mismatch')
 assert.equal(check('糖化血红蛋白','mmol/L'),'mismatch')
 assert.equal(check('LDL-C','%'),'mismatch')
 assert.equal(check('自定义体检项目','g/L'),undefined)
 assert.equal(check('尿肌酐','mg/L'),undefined)
 assert.equal(check('肌酐清除率','mL/min'),undefined)
 assert.equal(check('eGFR','mL/min/1.73m²'),undefined)
 assert.equal(ocrUnitIssue({metric:'血红蛋白',unit:'mmol/L'}),undefined)
})
test('OCR unit guidance accepts valid alternatives and never rewrites the record',()=>{
 const pairs=[['血红蛋白','g/L'],['血紅蛋白','g / dL'],['空腹血糖','mmol/L'],['空腹血糖','mg/dL'],['空腹血糖','g/L'],['血红蛋白','mmol/L'],
  [' HbA1c ','mmol/mol'],['糖化血红蛋白','％'],['血清肌酐','µmol/L'],['血清肌酐','μmol/L'],['血清肌酐','mg/dL'],
  ['低密度脂蛋白胆固醇','mg/dL'],['甘油三酯','mmol/L']]
 for(const [metric,unit] of pairs){
  const row=Object.freeze({metric,unit,value:'5.20',confidence:.98})
  assert.equal(ocrUnitIssue(row),undefined,metric+' '+unit)
  assert.equal(row.unit,unit); assert.equal(row.value,'5.20')
 }
})

test('OCR ASCII u in a recognized micro-unit still requests source verification',()=>{
 const row=Object.freeze({metric:'\u5c3f\u9178',unit:'umol/L',value:'186',confidence:.92})
 assert.equal(ocrUnitIssue(row),'unknown')
 assert.equal(ocrUnitIssue({...row,unit:'\u03bcmol/L'}),undefined)
 assert.equal(row.unit,'umol/L')
})