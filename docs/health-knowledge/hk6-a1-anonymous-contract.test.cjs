/*
HK6-A1 独立合成合同候选（不是业务实现，也不是医疗/权利/发布审批）
冻结父 864441b38fb1f3a4fe43b8e4188dbf2286d768fa。
已读取证据：hk6-a-entry-mapping-20261230.md bf76629b；旧
medical-reference-view.ts 553ffeaf；native medical_reference_commands.rs
a6f06bd8 / medical_reference/mod.rs 373bf4c8；HK2 Reader.vue 750ca110；
HK3 Catalog.kt c88b412；catalog.json f83bbc19。旧 IPC、range/flag、DB、
历史测试、默认注册不改。原目录及生产文件均无修改。
运行 node docs/health-knowledge/hk6-a1-anonymous-contract.test.cjs
（云端 Node v24.24.0 实际以相同源码 stdin 执行；只读环境，不落盘）。
第一轮 RED: stub→13/13 断言失败 exit 1；GREEN:13/13 exit 0。
第二轮主动检索/静态词来源测试 RED: 3/14 失败 exit 1；GREEN:14/14 exit 0。
覆盖33真实主题ID和173公开词键、9类；无真实健康记录或草稿正文。
合成通过仅表示 decoded-object白名单/候选映射/内存状态机设计可测。
公开词表元数据不是批准内容；approved-test 仅合成门禁值。
报告sample/method必须由未来真实适配层独立证实，documented是合成
“方法已有证据”枚举而非医学编码；不表示原项目元数据已足够。
公共主动输入可以包含个人文字，必须保持本地内存；禁止日志/网络/存储；
此文件无相应调用，不等于实际平台零出站/零落盘已实测。
请求ticket可在调用者内存存活至异步释放，不声称字节级内存擦除；
状态转换销毁本地持有的pending、result与回跳资格。
测试宿主不模拟原始JSON重复字段解析、并发原生IPC、批准内容签名验证、
真实Reader导航/权限/SQLCipher/成员库快照/新默认注册为0。
历史套件保留原样但未重跑（仅白名单Git blob读取，未检出/构建全库）。
后续A2/A3要验证真正业务接线、零网络/持久化、session gate及旧V1回归；
真实HK4审批前及新发布授权前，生产继续OFF。
*/
'use strict';
// HK6-A1 test-only host contract; no production imports, no I/O paths.
// Source: catalog.json f83bbc197c23899e39a7b74947315265439273b7
// Only public vocabulary projection, NOT approved knowledge content.
const {test}=require('node:test');
const assert=require('node:assert/strict');
const vocab=[
  {
    "id": "bp",
    "category": "vitals",
    "nameZh": "血压（收缩压／舒张压）",
    "nameEn": "Blood pressure (systolic/diastolic)",
    "aliases": [
      "血压",
      "高压",
      "低压",
      "SBP",
      "DBP",
      "BP",
      "收缩压",
      "舒张压"
    ]
  },
  {
    "id": "fasting-glucose",
    "category": "glycemia",
    "nameZh": "空腹血浆葡萄糖",
    "nameEn": "Fasting plasma glucose",
    "aliases": [
      "空腹血糖",
      "FPG",
      "空腹血浆葡萄糖",
      "fasting blood glucose"
    ]
  },
  {
    "id": "hba1c",
    "category": "glycemia",
    "nameZh": "糖化血红蛋白",
    "nameEn": "Hemoglobin A1c",
    "aliases": [
      "HbA1c",
      "A1C",
      "糖化",
      "糖化血色素",
      "glycated hemoglobin"
    ]
  },
  {
    "id": "ldl-c",
    "category": "lipids",
    "nameZh": "低密度脂蛋白胆固醇",
    "nameEn": "LDL cholesterol",
    "aliases": [
      "LDL-C",
      "LDL",
      "低密度脂蛋白胆固醇",
      "低密度胆固醇"
    ]
  },
  {
    "id": "total-cholesterol",
    "category": "lipids",
    "nameZh": "总胆固醇",
    "nameEn": "Total cholesterol",
    "aliases": [
      "TC",
      "总胆固醇",
      "胆固醇总量"
    ]
  },
  {
    "id": "hdl-c",
    "category": "lipids",
    "nameZh": "高密度脂蛋白胆固醇",
    "nameEn": "HDL cholesterol",
    "aliases": [
      "HDL-C",
      "HDL",
      "高密度脂蛋白胆固醇"
    ]
  },
  {
    "id": "non-hdl-c",
    "category": "lipids",
    "nameZh": "非高密度脂蛋白胆固醇",
    "nameEn": "Non-HDL cholesterol",
    "aliases": [
      "non-HDL-C",
      "非HDL-C",
      "非高密度脂蛋白胆固醇"
    ]
  },
  {
    "id": "triglycerides",
    "category": "lipids",
    "nameZh": "甘油三酯",
    "nameEn": "Triglycerides",
    "aliases": [
      "TG",
      "甘油三脂",
      "三酰甘油"
    ]
  },
  {
    "id": "alt",
    "category": "liver",
    "nameZh": "丙氨酸氨基转移酶",
    "nameEn": "Alanine aminotransferase",
    "aliases": [
      "ALT",
      "谷丙转氨酶",
      "GPT"
    ]
  },
  {
    "id": "ast",
    "category": "liver",
    "nameZh": "天门冬氨酸氨基转移酶",
    "nameEn": "Aspartate aminotransferase",
    "aliases": [
      "AST",
      "谷草转氨酶",
      "GOT"
    ]
  },
  {
    "id": "ggt",
    "category": "liver",
    "nameZh": "γ-谷氨酰转移酶",
    "nameEn": "Gamma-glutamyl transferase",
    "aliases": [
      "GGT",
      "γ-GT",
      "谷氨酰转肽酶"
    ]
  },
  {
    "id": "albumin-serum",
    "category": "liver",
    "nameZh": "血清白蛋白",
    "nameEn": "Serum albumin",
    "aliases": [
      "ALB",
      "血白蛋白",
      "albumin serum"
    ]
  },
  {
    "id": "bilirubin-total",
    "category": "liver",
    "nameZh": "总胆红素",
    "nameEn": "Total bilirubin",
    "aliases": [
      "TBIL",
      "TBili",
      "总胆红素"
    ]
  },
  {
    "id": "creatinine-serum",
    "category": "kidney",
    "nameZh": "血清肌酐",
    "nameEn": "Serum creatinine",
    "aliases": [
      "SCr",
      "Scr",
      "血肌酐",
      "血清肌酸酐"
    ]
  },
  {
    "id": "egfr",
    "category": "kidney",
    "nameZh": "估算肾小球滤过率",
    "nameEn": "Estimated glomerular filtration rate",
    "aliases": [
      "eGFR",
      "估算肾小球滤过率",
      "肾丝球过滤率"
    ]
  },
  {
    "id": "uric-acid-serum",
    "category": "kidney",
    "nameZh": "血尿酸",
    "nameEn": "Blood uric acid",
    "aliases": [
      "SUA",
      "UA",
      "血清尿酸",
      "serum urate"
    ]
  },
  {
    "id": "urine-acr",
    "category": "urine",
    "nameZh": "尿白蛋白／肌酐比",
    "nameEn": "Urine albumin-to-creatinine ratio",
    "aliases": [
      "UACR",
      "ACR",
      "尿微量白蛋白肌酐比"
    ]
  },
  {
    "id": "urine-protein-strip",
    "category": "urine",
    "nameZh": "尿蛋白（试纸）",
    "nameEn": "Urine protein (dipstick)",
    "aliases": [
      "尿蛋白定性",
      "PRO",
      "protein dipstick"
    ]
  },
  {
    "id": "urine-blood-strip",
    "category": "urine",
    "nameZh": "尿潜血（试纸）",
    "nameEn": "Urine blood (dipstick)",
    "aliases": [
      "尿隐血",
      "尿潜血",
      "BLD",
      "occult blood urine"
    ]
  },
  {
    "id": "urine-sg",
    "category": "urine",
    "nameZh": "尿比重",
    "nameEn": "Urine specific gravity",
    "aliases": [
      "USG",
      "尿液比重",
      "尿比重",
      "specific gravity"
    ]
  },
  {
    "id": "hemoglobin",
    "category": "cbc",
    "nameZh": "血红蛋白",
    "nameEn": "Hemoglobin",
    "aliases": [
      "HGB",
      "Hb",
      "血色素",
      "血红蛋白浓度"
    ]
  },
  {
    "id": "wbc",
    "category": "cbc",
    "nameZh": "白细胞计数",
    "nameEn": "White blood cell count",
    "aliases": [
      "WBC",
      "白细胞总数",
      "leukocyte count"
    ]
  },
  {
    "id": "platelets",
    "category": "cbc",
    "nameZh": "血小板计数",
    "nameEn": "Platelet count",
    "aliases": [
      "PLT",
      "血小板总数",
      "thrombocyte count"
    ]
  },
  {
    "id": "rbc",
    "category": "cbc",
    "nameZh": "红细胞计数",
    "nameEn": "Red blood cell count",
    "aliases": [
      "RBC",
      "红细胞总数",
      "erythrocyte count"
    ]
  },
  {
    "id": "hematocrit",
    "category": "cbc",
    "nameZh": "红细胞比容",
    "nameEn": "Hematocrit",
    "aliases": [
      "HCT",
      "血细胞比容",
      "红细胞压积"
    ]
  },
  {
    "id": "sleep-duration",
    "category": "sleep",
    "nameZh": "睡眠时长",
    "nameEn": "Sleep duration",
    "aliases": [
      "总睡眠时间",
      "TST",
      "total sleep time",
      "睡眠总时长"
    ]
  },
  {
    "id": "sleep-stages",
    "category": "sleep",
    "nameZh": "睡眠分期（设备估计）",
    "nameEn": "Sleep stages (device estimates)",
    "aliases": [
      "REM",
      "浅睡",
      "深睡",
      "wearable sleep stages"
    ]
  },
  {
    "id": "activity-minutes",
    "category": "activity",
    "nameZh": "身体活动时长",
    "nameEn": "Physical activity duration",
    "aliases": [
      "运动时长",
      "运动时间",
      "中等强度",
      "activity duration",
      "training duration"
    ]
  },
  {
    "id": "steps",
    "category": "activity",
    "nameZh": "步数",
    "nameEn": "Step count",
    "aliases": [
      "步数",
      "计步",
      "pedometer",
      "steps"
    ]
  },
  {
    "id": "pulse",
    "category": "vitals",
    "nameZh": "脉搏",
    "nameEn": "Pulse rate",
    "aliases": [
      "脉搏",
      "心率",
      "pulse rate",
      "heart rate"
    ]
  },
  {
    "id": "weight",
    "category": "vitals",
    "nameZh": "体重",
    "nameEn": "Body weight",
    "aliases": [
      "体重",
      "体质量",
      "body mass"
    ]
  },
  {
    "id": "temp",
    "category": "vitals",
    "nameZh": "体温",
    "nameEn": "Body temperature",
    "aliases": [
      "体温",
      "温度",
      "temperature"
    ]
  },
  {
    "id": "glucose",
    "category": "glycemia",
    "nameZh": "日常血糖读数",
    "nameEn": "Daily glucose reading",
    "aliases": [
      "指尖血糖",
      "血糖自测",
      "glucose meter",
      "SMBG",
      "日常血糖"
    ]
  }
];

const fold=s=>s.normalize('NFC').trim().toLowerCase();
const reject=()=>{throw new Error('HK6_REJECT')};
function buildVocabulary(rows){
  const ids=new Set(),categories=new Set(),exact=new Map(),collisions=new Set();
  for(const {id,category,nameZh,nameEn,aliases} of rows){
    ids.add(id);categories.add(category);
    for(const term of [nameZh,nameEn,...aliases]){
      const key=fold(term);
      if(collisions.has(key))continue;
      if(exact.has(key)&&exact.get(key)!==id){exact.delete(key);collisions.add(key)}
      else exact.set(key,id);
    }
  }
  return {ids,categories,exact,collisions};
}
const index=buildVocabulary(vocab);
function validQuery(q){
  return typeof q==='string'&&[...q].length<=96&&Buffer.byteLength(q,'utf8')<=512&&
    !/[\p{Cc}\p{Cf}\p{Cs}]/u.test(q)&&/^[\p{L}\p{M}\p{N} .,_()（）／·－-]*$/u.test(q);
}
function validate(r){
  // Contract is the decoded JSON object, not a raw JSON parser.
  if(!r||Object.getPrototypeOf(r)!==Object.prototype)reject();
  const keys=Reflect.ownKeys(r);
  const has=k=>Object.hasOwn(r,k);
  const shape=(required,optional=[])=>required.every(has)&&keys.every(k=>required.includes(k)||optional.includes(k));
  if(r.op==='info'&&shape(['op']))return {op:'info'};
  if(r.op==='detail'&&shape(['op','id'])&&index.ids.has(r.id))return {op:'detail',id:r.id};
  if(r.op==='search'&&shape(['op','query','limit','offset'],['category'])&&validQuery(r.query)&&
      Number.isInteger(r.limit)&&r.limit>=1&&r.limit<=100&&
      Number.isInteger(r.offset)&&r.offset>=0&&r.offset<=4096&&
      (!has('category')||index.categories.has(r.category))){
    return {op:'search',query:r.query,...(has('category')?{category:r.category}:{}),limit:r.limit,offset:r.offset};
  }
  reject();
}
function business(domain,kind){
  let id=null;
  if(domain==='measurement'&&['bp','pulse','weight','temp','glucose'].includes(kind))id=kind;
  if(domain==='activity'&&['walk','run','cycle','swim','strength'].includes(kind))id='activity-minutes';
  if(domain==='sleep'&&kind==='span')id='sleep-duration';
  if(domain==='steps'&&kind==='daily_steps')id='steps';
  return id?validate({op:'detail',id}):null;
}
// Synthetic evidence enums. They mean the adapter has independently checked
// actual report metadata, not inferred from a label. Not medical coding.
const profiles=new Map([
  ['fasting-glucose',[['plasma','fasting-lab']]],
  ['hba1c',[['blood','documented']]],
  ['ldl-c',[['serum','direct'],['serum','calculated'],['plasma','direct'],['plasma','calculated']]],
  ...['total-cholesterol','hdl-c','non-hdl-c','triglycerides','alt','ast','ggt','bilirubin-total','egfr'].map(id=>[id,[['serum','documented'],['plasma','documented']]]),
  ...['albumin-serum','creatinine-serum','uric-acid-serum'].map(id=>[id,[['serum','documented']]]),
  ...['urine-acr','urine-sg'].map(id=>[id,[['urine','documented']]]),
  ...['urine-protein-strip','urine-blood-strip'].map(id=>[id,[['urine','dipstick']]]),
  ...['hemoglobin','wbc','platelets','rbc','hematocrit'].map(id=>[id,[['blood','documented']]])
]);
const ambiguous=new Set(['ua','acr','temperature','糖化','空腹血糖','fasting blood glucose','specific gravity','pro','bld','ldl','hdl','gpt','got','alb','tc','tg']);
function reportCandidate(row){
  if(row?.confirmed!==true||row.voided!==false||typeof row.label!=='string'||
    /[\p{Cc}\p{Cf}\p{Cs}]/u.test(row.label)||[...row.label].length>96||!row.context)return null;
  const term=fold(row.label);
  const id=index.exact.get(term);
  if(ambiguous.has(term)||!id||!profiles.has(id))return null;
  return profiles.get(id).some(([sample,method])=>row.context.sample===sample&&row.context.method===method)?id:null;
}
function confirmReport(row,id,confirmed){
  return confirmed===true&&typeof id==='string'&&reportCandidate(row)===id?validate({op:'detail',id}):null;
}
// In-memory only. Package/session epochs never travel with the request.
// Only synthetic "approved-test" fixture; cannot load a released pack.
class Session{
  #enabled=false;#version=null;#status='missing';#packGeneration=0;#uiGeneration=0;
  #activeIds=new Set();#pending=null;#returnStamp=null;
  result=null;
  #clear(){this.#pending=null;this.#returnStamp=null;this.result=null}
  #stamp(){return [this.#version,this.#packGeneration,this.#uiGeneration]}
  #matches(stamp){return stamp.every((v,i)=>v===this.#stamp()[i])}
  #ready(){return this.#enabled&&this.#status==='approved-test'&&typeof this.#version==='string'&&this.#version.length>0}
  setEnabled(enabled){this.#enabled=enabled===true;this.#uiGeneration++;this.#clear()}
  setPack(version,status,ids=[...index.ids]){
    this.#version=version;this.#status=status;
    this.#activeIds=new Set(ids.filter(id=>index.ids.has(id)));
    this.#packGeneration++;this.#clear();
  }
  invalidate(){this.#uiGeneration++;this.#clear()}
  begin(input,returnToBusiness=false){
    if(input?.op==='search'){this.invalidate();return null}
    return this.#begin(input,returnToBusiness);
  }
  publicSearch(query,userActivated,limit=24,offset=0,category){
    if(userActivated!==true){this.invalidate();return null}
    return this.#begin({op:'search',query,limit,offset,...(category===undefined?{}:{category})});
  }
  staticSearch(term){
    if(typeof term!=='string'||!index.exact.has(fold(term))||!validQuery(term)){this.invalidate();return null}
    return this.#begin({op:'search',query:fold(term),limit:24,offset:0});
  }
  #begin(input,returnToBusiness=false){
    this.#clear();this.#uiGeneration++;
    if(!this.#ready())return null;
    const request=Object.freeze(validate(input));
    if(request.op==='detail'&&!this.#activeIds.has(request.id))return null;
    if(returnToBusiness===true&&request.op!=='detail')return null;
    const ticket=Object.freeze({request});
    this.#pending={ticket,stamp:this.#stamp(),returnToBusiness:returnToBusiness===true};
    return ticket;
  }
  deliver(ticket){
    const pending=this.#pending;
    if(!pending||ticket!==pending.ticket||!this.#ready()||!this.#matches(pending.stamp))return false;
    this.#pending=null;
    const r=ticket.request;
    if(r.op==='info')this.result={indicatorCount:this.#activeIds.size,categories:[...index.categories].sort()};
    if(r.op==='detail')this.result={id:r.id,synthetic:true};
    if(r.op==='search'){
      const q=fold(r.query);
      const items=vocab.filter(v=>this.#activeIds.has(v.id)&&(!r.category||v.category===r.category)&&
        (!q||[v.nameZh,v.nameEn,...v.aliases].some(t=>fold(t).includes(q)))).map(v=>v.id).sort();
      this.result={items:items.slice(r.offset,r.offset+r.limit),total:items.length};
    }
    this.#returnStamp=pending.returnToBusiness?pending.stamp:null;
    return true;
  }
  back(){
    const valid=this.#ready()&&!!this.#returnStamp&&this.#matches(this.#returnStamp);
    this.invalidate();
    return valid;
  }
}

const expectReject=(f)=>assert.throws(f,/HK6_REJECT/);
test("frozen vocabulary: 33 IDs, 9 categories, 173 exact keys, no collisions",()=>{
  const v=buildVocabulary(vocab);
  assert.equal(v.ids.size,33); assert.equal(v.categories.size,9);
  assert.equal(v.exact.size,173); assert.equal(v.collisions.size,0);
});
test("all 33 exact detail IDs and invalid aliases/case/unknown",()=>{
  for(const {id} of vocab) assert.deepEqual(validate({op:'detail',id}),{op:'detail',id});
  for(const id of ['BP','unknown','血压','bp ','draft-article']) expectReject(()=>validate({op:'detail',id}));
});
test("info/search exact fields and types",()=>{
  assert.deepEqual(validate({op:'info'}),{op:'info'});
  const req={op:'search',query:'血压',category:'vitals',limit:100,offset:4096};
  assert.deepEqual(validate(req),req);
  assert.deepEqual(validate({op:'search',query:'',limit:1,offset:0}),{op:'search',query:'',limit:1,offset:0});
  for(const r of [null,[],{op:'update'},{op:'info',query:''},{op:'search',query:'x',limit:1,offset:0,category:null},{op:'search',query:'x',limit:1,offset:0,category:'unknown'},{op:'search',query:'x'},{op:'detail',id:'bp',limit:1}]) expectReject(()=>validate(r));
});
test("query scalar, UTF8, controls, pagination",()=>{
  for(const query of ['中'.repeat(96),'𝒜'.repeat(96)]) assert.deepEqual(validate({op:'search',query,limit:1,offset:0}),{op:'search',query,limit:1,offset:0});
  for(const query of ['中'.repeat(97),'𝒜'.repeat(129),'a\n','a\u0000','a\u202e','\ud800','https://invalid.test/a','a@b.test',1]) expectReject(()=>validate({op:'search',query,limit:1,offset:0}));
  for(const limit of [0,101,-1,1.2,'24',true,NaN])expectReject(()=>validate({op:'search',query:'',limit,offset:0}));
  for(const offset of [-1,4097,1.2,'0',null])expectReject(()=>validate({op:'search',query:'',limit:1,offset}));
});
test("all sensitive extra fields rejected; no echo in error",()=>{
  for(const k of "memberId token reportId value unit date doctor raw ocr range flag private sourceCredential url history generation".split(' ')) {
    const r={op:'detail',id:'bp',[k]:'SYNTHETIC_PRIVATE_SENTINEL'};
    assert.throws(()=>validate(r),e=>e.message==='HK6_REJECT');
    expectReject(()=>validate({op:'search',query:'bp',limit:1,offset:0,[k]:'SYNTHETIC_PRIVATE_SENTINEL'}));
  }
});
test("fixed business whitelist only; activity/span/daily steps are educational",()=>{
  for(const id of ['bp','pulse','weight','temp','glucose']) assert.deepEqual(business('measurement',id),{op:'detail',id});
  for(const k of ['walk','run','cycle','swim','strength'])assert.deepEqual(business('activity',k),{op:'detail',id:'activity-minutes'});
  assert.deepEqual(business('sleep','span'),{op:'detail',id:'sleep-duration'});
  assert.deepEqual(business('steps','daily_steps'),{op:'detail',id:'steps'});
  for(const args of [['measurement','fasting-glucose'],['measurement',{kind:'glucose',value:'SYNTHETIC'}],['activity','other'],['activity','unknown'],['steps','training_steps'],['sleep','stages'],['report','bp']])assert.equal(business(...args),null);
});
const row=(label,context={sample:'serum',method:'documented'})=>({label,confirmed:true,voided:false,context,syntheticRaw:'SYNTHETIC_PRIVATE_SENTINEL',range:'SYNTHETIC_RANGE',flag:'SYNTHETIC_FLAG'});
test("report exact public term only, explicit confirmation and no raw transfer",()=>{
  assert.equal(reportCandidate(row('  LDL-C  ',{sample:'serum',method:'direct'})),'ldl-c');
  assert.equal(reportCandidate(row('LDL-C elevated',{sample:'serum',method:'direct'})),null);
  assert.equal(reportCandidate(row('LDL-C',{sample:'serum',method:'unknown'})),null);
  assert.equal(reportCandidate(row('LDL-C',{sample:'urine',method:'direct'})),null);
  const r=row('LDL-C',{sample:'serum',method:'calculated'});
  assert.equal(confirmReport(r,'ldl-c',false),null);
  assert.equal(confirmReport(r,'hdl-c',true),null);
  assert.deepEqual(confirmReport(r,'ldl-c',true),{op:'detail',id:'ldl-c'});
  assert.equal(reportCandidate({...r,confirmed:false}),null);
  assert.equal(reportCandidate({...r,voided:true}),null);
  assert.equal(reportCandidate({...r,context:undefined}),null);
});
test("ambiguous aliases, same-looking names, sample/method mismatches fail closed",()=>{
  for(const q of ['UA','ACR','temperature','空腹血糖','尿蛋白','肌酐','ＬＤＬ－Ｃ','LＤL-C'])assert.equal(reportCandidate(row(q)),null);
  assert.equal(reportCandidate(row('空腹血浆葡萄糖',{sample:'plasma',method:'fasting-lab'})),'fasting-glucose');
  assert.equal(reportCandidate(row('FPG',{sample:'capillary',method:'fasting-lab'})),null);
  assert.equal(reportCandidate(row('尿蛋白（试纸）',{sample:'urine',method:'dipstick'})),'urine-protein-strip');
  assert.equal(reportCandidate(row('尿蛋白（试纸）',{sample:'urine',method:'documented'})),null);
});
test("ambiguity even when fixture has no collisions",()=>{
  const v=buildVocabulary([...vocab,{...vocab[0],id:'synthetic-other'}]);
  assert.equal(v.collisions.has('血压'),true);
  assert.equal(v.exact.has('血压'),false);
});
test("default OFF, only approved-test local pack, all status gates clear",()=>{
  const s=new Session();
  assert.equal(s.begin({op:'info'}),null);
  for(const status of ['missing','pending','revoked','error','incompatible']){
    s.setPack('v1','approved-test');s.setEnabled(true);
    const t=s.begin({op:'detail',id:'bp'},true);
    assert.ok(t);assert.equal(s.deliver(t),true);assert.equal(s.result.id,'bp');
    s.setPack('v1',status);
    assert.equal(s.result,null);assert.equal(s.back(),false);assert.equal(s.begin({op:'info'}),null);
  }
});
test("pack ABA and UI ABA reject stale results, old return cleared",()=>{
  const s=new Session();s.setEnabled(true);s.setPack('v1','approved-test');
  let t=s.begin({op:'detail',id:'bp'},true);assert.ok(t);
  s.setPack('v2','approved-test');s.setPack('v1','approved-test');
  assert.equal(s.deliver(t),false);assert.equal(s.result,null);assert.equal(s.back(),false);
  for(const ev of ['lock','member','logout','background','locale','report-revoked','report-pending','close']){
    t=s.begin({op:'detail',id:'bp'},true);
    s.invalidate(ev);s.invalidate(ev);
    assert.equal(s.deliver(t),false);assert.equal(s.result,null);assert.equal(s.back(),false);
  }
});
test("new request and replay invalidate old; anonymous transport contains only public payload",()=>{
  const s=new Session();s.setPack('v1','approved-test');s.setEnabled(true);
  const a=s.begin(business('measurement','glucose'),true);
  const b=s.publicSearch('血压',true,1,0);
  assert.ok(a);assert.ok(b);assert.deepEqual(a.request,{op:'detail',id:'glucose'});assert.equal(s.deliver(a),false);
  assert.equal(s.deliver(b),true);assert.equal(s.result.total,1);assert.equal(s.back(),false);assert.equal(s.deliver(b),false);
  const c=s.begin(confirmReport(row('LDL-C',{sample:'serum',method:'direct'}),'ldl-c',true),true);
  assert.deepEqual(c.request,{op:'detail',id:'ldl-c'});
  assert.equal(JSON.stringify(c.request).includes('SYNTHETIC'),false);
  assert.equal(s.deliver(c),true);assert.equal(s.back(),true);assert.equal(s.back(),false);assert.equal(s.result,null);
});
test("deleted ID and wrong generation; fixed synthetic query local pagination",()=>{
  const s=new Session();s.setEnabled(true);s.setPack('v1','approved-test',['bp']);
  assert.equal(s.begin({op:'detail',id:'hba1c'}),null);
  let t=s.publicSearch('',true,1,0);assert.equal(s.deliver(t),true); assert.deepEqual(s.result,{items:['bp'],total:1});
  t=s.publicSearch('',true,1,1);assert.equal(s.deliver(t),true);assert.deepEqual(s.result,{items:[],total:1});
  t=s.begin({op:'detail',id:'bp'});s.setEnabled(false);assert.equal(s.deliver(t),false);
});

test("isolated origins: public active input, static terms, business detail only",()=>{
  const s=new Session();s.setEnabled(true);s.setPack('v1','approved-test');
  assert.equal(s.begin({op:'search',query:'SYNTHETIC REPORT',limit:1,offset:0}),null);
  assert.equal(s.begin({op:'search',query:'SYNTHETIC REPORT',limit:1,offset:0},true),null);
  assert.equal(s.publicSearch('SYNTHETIC REPORT',false),null);
  assert.equal(s.staticSearch('SYNTHETIC REPORT'),null);
  let t=s.publicSearch('血压',true);assert.ok(t);assert.deepEqual(t.request,{op:'search',query:'血压',limit:24,offset:0});
  assert.equal(s.deliver(t),true);
  t=s.staticSearch('LDL-C');assert.ok(t);assert.equal(s.deliver(t),true);
});
