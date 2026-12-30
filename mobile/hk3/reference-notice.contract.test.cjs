'use strict';
// HK3 reference wording/placement host contract; checks actual Kotlin source, not Android rendering.
// Run: node mobile/hk3/reference-notice.contract.test.cjs (from any working directory).
// --stdin: equivalent Git blob contents passed as JSON for a read-only cloud host.
const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const dir=path.join(__dirname,'src/main/kotlin/org/healthdesk/hk3');
const input=process.argv.includes('--stdin')?JSON.parse(fs.readFileSync(0,'utf8')):{
  labels:fs.readFileSync(path.join(dir,'Labels.kt'),'utf8'),
  reader:fs.readFileSync(path.join(dir,'ReaderActivity.kt'),'utf8'),
  catalog:fs.readFileSync(path.join(dir,'Catalog.kt'),'utf8'),
  v1:JSON.parse(fs.readFileSync(path.join(__dirname,'../../p1/core/medical-reference/catalog.json'),'utf8'))
};
const pair=name=>{
  const m=input.labels.match(new RegExp('val '+name+' = label\\("([^"]*)",\\s*"([^"]*)"\\)'));
  assert.ok(m,'Missing bilingual label: '+name);
  return m.slice(1);
};
const stagePair=name=>{
  const m=input.labels.match(new RegExp((name==='else'?'else':'"'+name+'"')+' -> label\\("([^"]*)",\\s*"([^"]*)"\\)'));
  assert.ok(m,'Missing stage: '+name);
  return m.slice(1);
};
test('approved short wording in both languages',()=>{
  assert.deepEqual(pair('referenceShort'),['仅供健康科普与资料查阅参考，不替代专业医疗意见。','For general health education and reference only; does not replace professional medical advice.']);
});
test('approved full wording in both languages',()=>{
  assert.deepEqual(pair('referenceFull'),['本知识库仅供健康科普与资料查阅参考，不作为权威医学结论、诊断或治疗依据，不能替代专业医疗意见。如对健康状况、检查结果或内容有疑问，请咨询合格的专业人员或医疗机构。','This library is for general health education and reference only. It is not an authoritative medical conclusion, a diagnosis, or a basis for treatment, and it does not replace professional medical advice. If you have questions about your health, test results, or the content, consult a qualified health professional or healthcare institution.']);
});
test('all 34 legacy sources lack independent date fields: notes must not infer omission from source page or parse version',()=>{
  assert.equal(input.v1.sources.length,34);
  for(const s of input.v1.sources)assert.deepEqual(Object.keys(s).sort(),['id','locator','publisher','titleEn','titleZh','url','version']);
  assert.deepEqual(pair('originalDateNote'),['原始日期待核实','Original date not yet verified']);
  assert.deepEqual(pair('checkDateNote'),['核查日期待核实','Check date not yet verified']);
  assert.match(input.catalog,/data class Source\(val title: TextPair, val publisher: String, val version: String, val locator: String,\s*val url: String, val stage: String\)/);
});
test('preserve initial/title-only status; make only unmatched source stage explicitly unverified',()=>{
  assert.deepEqual(stagePair('initial'),['来源初核','Initial check']);
  assert.deepEqual(stagePair('title-only'),['仅核题名','Title only']);
  assert.deepEqual(stagePair('else'),['来源待核实','Source not yet verified']);
  assert.deepEqual(pair('blocked'),['未批准分发','Distribution blocked']);
});
test('short notice only on home and full notice at the end of every detail independent of expanding citations',()=>{
  assert.match(input.reader,/if \(home\) Text\(text\.referenceShort,\s*Modifier\.testTag\("reference-short"\)/);
  assert.equal((input.reader.match(/Text\(text\.referenceShort/g)||[]).length,1);
  assert.match(input.reader,/Text\(source\.url,[^\n]+\)\s*}\s*Text\(text\.referenceFull,\s*Modifier\.testTag\("reference-full"\)/);
  assert.equal((input.reader.match(/Text\(text\.referenceFull/g)||[]).length,1);
});
test('source card retains metadata and status with visible date and check uncertainty inside expanded citations',()=>{
  const block=input.reader.match(/if \(expanded\) item\.sources\.forEach \{ id ->([\s\S]+?)Text\(source\.url,/);
  assert.ok(block);
  assert.match(block[1],/Text\(source\.title\.show\(text\.en\)/);
  assert.match(block[1],/Text\(source\.publisher \+ " · " \+ source\.version\)/);
  assert.match(block[1],/Text\(source\.locator\)/);
  assert.match(block[1],/Text\(text\.stage\(source\.stage\) \+ " · " \+ text\.blocked\)/);
  assert.match(block[1],/Text\(text\.originalDateNote,\s*Modifier\.testTag\("source-date-note"\)/);
  assert.match(block[1],/Text\(text\.checkDateNote,\s*Modifier\.testTag\("source-check-date-note"\)/);
  assert.match(input.reader,/if \(item\.kind == "metric"\) text\.pending else text\.sample/);
  assert.match(input.reader,/if \(item\.sections\.isEmpty\(\)\) Text\(text\.hold\)/);
});

test('missing linked source warning is bilingual and visible only on an empty source list, even before disclosure',()=>{
  assert.deepEqual(pair('sourceMissing'),['来源待核实（暂无关联来源）','Source not yet verified (no linked source)']);
  assert.match(input.reader,/if \(item\.sources\.isEmpty\(\)\) Text\(text\.sourceMissing,\s*Modifier\.testTag\("source-missing"\)/);
  assert.equal((input.reader.match(/Text\(text\.sourceMissing/g)||[]).length,1);
  assert.match(input.reader,/item\.sources\.isEmpty\(\)\) Text\(text\.sourceMissing,[\s\S]*?var expanded by remember/);
});
