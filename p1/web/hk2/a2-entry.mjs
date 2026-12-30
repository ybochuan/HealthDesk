// HK6-A2 standalone synthetic entry host. Public vocabulary projection copied from frozen A1 (98f9f545).
// No health store/IPC/network/update imports. Never feed production reports into this candidate.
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
function business(domain,kind){
  let id=null;
  if(domain==='measurement'&&['bp','pulse','weight','temp','glucose'].includes(kind))id=kind;
  if(domain==='activity'&&['walk','run','cycle','swim','strength'].includes(kind))id='activity-minutes';
  if(domain==='sleep'&&kind==='span')id='sleep-duration';
  if(domain==='steps'&&kind==='daily_steps')id='steps';
  return id?{op:'detail',id}:null;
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
  return confirmed===true&&typeof id==='string'&&reportCandidate(row)===id?{op:'detail',id}:null;
}

export const IDS=Object.freeze([...index.ids]);
export const labels=Object.freeze(vocab.map(({id,nameZh,nameEn})=>Object.freeze({id,zh:nameZh,en:nameEn})));
export class EntryGate {
  #enabled=false; #status='missing'; #version=null; #ids=new Set(); #epoch=0; #packEpoch=0;
  #pending=null; #return=null; #selected=null;
  get selected(){return this.#selected}
  #ready(){return this.#enabled&&this.#status==='approved-test'&&typeof this.#version==='string'&&this.#version.length>0}
  invalidate(){this.#epoch++;this.#pending=null;this.#return=null;this.#selected=null}
  setEnabled(on){this.#enabled=on===true;this.invalidate()}
  setPack(version,status,ids=IDS){this.#version=version;this.#status=status;this.#ids=new Set(ids.filter(id=>index.ids.has(id)));this.#packEpoch++;this.invalidate()}
  #start(id,focus){
    this.invalidate();
    if(!this.#ready()||!this.#ids.has(id))return null;
    const ticket=Object.freeze({request:Object.freeze({op:'detail',id})});
    this.#pending={ticket,epoch:this.#epoch,packEpoch:this.#packEpoch,focus:typeof focus==='function'?focus:null};
    return ticket;
  }
  beginPublic(id){return this.#start(id,null)}
  beginKind(domain,kind,focus){return this.#start(business(domain,kind)?.id,focus)}
  reportHint(row,evidence){
    if(!this.#ready()||row?.confirmed!==true||row.skip!==false||row.voided!==false)return null;
    // Independent evidence is synthetic here. Never infer evidence from row.context, names, units, flags or OCR.
    const id=reportCandidate({label:row.metric,confirmed:true,voided:false,context:evidence});
    return this.#ids.has(id)?id:null;
  }
  beginReport(row,evidence,id,confirmed,focus){
    return this.#start(confirmed===true&&id===this.reportHint(row,evidence)?id:null,focus)
  }
  accept(ticket){
    const p=this.#pending;
    if(!ticket||!p||p.ticket!==ticket||!this.#ready()||p.epoch!==this.#epoch||p.packEpoch!==this.#packEpoch)return false;
    this.#pending=null;this.#selected=ticket.request.id;this.#return=p.focus;return true;
  }
  back(){
    const focus=this.#ready()?this.#return:null;
    this.invalidate();
    if(!focus)return false;
    focus();return true;
  }
}
export function syntheticLibrary(){
  return {
    domains:[{id:'metrics',zh:'指标',en:'Measures'}],hash:'HK6-A2-SYNTHETIC-NOT-APPROVED',sources:[],
    entries:vocab.map(({id,category,nameZh,nameEn,aliases})=>({id,category,zh:nameZh,en:nameEn,aliases:[...aliases],kind:'metric',domain:'metrics',state:'demo',terms:[nameZh,nameEn,...aliases].join(' ').normalize('NFKC').toLowerCase(),unit:'',sections:[],refs:[]}))
  };
}
