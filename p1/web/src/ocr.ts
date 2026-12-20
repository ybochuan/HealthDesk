import type {LabRow} from './reports'

/** One OCR line returned by the native engine; rect is [x, y, width, height] in 0..1000 page units. */
export type OcrLine={text:string,confidence:number,rect:[number,number,number,number]}
/** Candidates below this recognition confidence are highlighted for extra care. */
export const OCR_LOW=0.9
export function lowConfidence(row:{confidence?:number}){return row.confidence!==undefined&&row.confidence<OCR_LOW}
/** Common units used only to flag a recognized unit for review; the stored text is never changed. */
export const COMMON_UNITS=['mmol/L','μmol/L','nmol/L','pmol/L','U/L','IU/L','mIU/L','mU/L','IU/mL','mIU/mL','10^9/L','10^12/L','g/L','g/dL','mg/dL','mg/L','μg/L','ng/mL','pg/mL','%','‰','mL/min','mL/min/1.73m²','mmHg','cmH2O','kg','g','cm','m','kg/m²','°C','℃','bpm','次/分','秒','s','fL','pg','10^6/μL']
export function unitSuspect(unit:string){return !COMMON_UNITS.includes(unit.trim().replace(/\s+/g,'').replace(/µ/g,'μ'))}

// A deliberately small exact-name catalog for review hints, not a clinical validity rule.
const GLUCOSE_LIPIDS=['mmol/L','mg/dL','mg/L','g/L']
const UNIT_GROUPS:ReadonlyArray<readonly [readonly string[],readonly string[]]>=[
 [['空腹血糖','空腹血浆葡萄糖','空腹血漿葡萄糖','FPG','Fasting glucose'],GLUCOSE_LIPIDS],
 [['总胆固醇','總膽固醇','低密度脂蛋白胆固醇','低密度脂蛋白膽固醇','高密度脂蛋白胆固醇','高密度脂蛋白膽固醇',
   '甘油三酯','三酸甘油酯','LDL-C','HDL-C','Total cholesterol','Triglycerides'],GLUCOSE_LIPIDS],
 [['血红蛋白','血紅蛋白','HGB','Hemoglobin','Haemoglobin'],['g/L','g/dL','g/100mL','mmol/L']],
 [['糖化血红蛋白','糖化血紅蛋白','HbA1c','糖化血红蛋白A1c','糖化血紅蛋白A1c'],['%','mmol/mol']],
 [['血清肌酐','血清肌酸酐','Serum creatinine'],['μmol/L','umol/L','mmol/L','mg/dL','mg/L']],
]
const nameKey=(name:string)=>name.normalize('NFKC').replace(/\s+/g,'').toLowerCase()
const unitKey=(unit:string)=>unit.normalize('NFKC').trim().replace(/\s+/g,'')
const knownUnitKeys=new Set([...COMMON_UNITS,...UNIT_GROUPS.flatMap(([,units])=>units)].map(unitKey))
const unitsByName=new Map(UNIT_GROUPS.flatMap(([names,units])=>names.map(name=>[nameKey(name),units] as const)))
export function ocrUnitIssue(row:{metric:string,unit:string,confidence?:number}) {
 if(row.confidence===undefined)return undefined
 const unit=unitKey(row.unit)
 const expected=unitsByName.get(nameKey(row.metric))
 if(expected?.some(u=>unitKey(u)===unit))return undefined
 if(!knownUnitKeys.has(unit))return 'unknown'
 return expected?'mismatch':undefined
}

/** A text layer with fewer non-space characters than this is treated as scanned/unusable. */
export const TEXT_LAYER_MIN=12
export function textLayerUsable(cells:{text:string}[]){
 const text=cells.map(c=>c.text).join('').replace(/[\s\uFFFD\u0000-\u001f\ue000-\uf8ff]/g,'')
 return text.length>=TEXT_LAYER_MIN && /\d/.test(text) && /[\p{L}]/u.test(text)
}

const compact=(s:string)=>s.replace(/\s+/g,'')
const METRIC=['检验项目','检查项目','项目名称','检验项目名称','检查项目名称','项目']
const CURRENT=['本次结果','本次测定','本次值','本次','当前结果','测定结果','结果值','结果']
const PREVIOUS=['上次结果','上次测定','上次值','上次','前次结果','前次','既往结果']
const UNIT=['单位名称','计量单位','单位']
const RANGE=['参考区间','参考范围','参考值','参考值范围','正常参考区间','正常参考范围','本次参考区间','本次参考范围']
const FLAG=['原文标记','原报告标记','原始标记','异常提示','异常标记','提示']
type Kind='metric'|'current'|'previous'|'unit'|'range'|'flag'
function kindOf(text:string):Kind|undefined{
 const t=compact(text)
 if(METRIC.includes(t))return 'metric'
 if(CURRENT.includes(t))return 'current'
 if(PREVIOUS.includes(t))return 'previous'
 if(UNIT.includes(t))return 'unit'
 if(RANGE.includes(t))return 'range'
 if(FLAG.includes(t))return 'flag'
 return undefined
}
type Cell={text:string,x:number,y:number,w:number,h:number,confidence:number}
const cell=(l:OcrLine):Cell=>{const [x,y,w,h]=l.rect;return {text:l.text.trim(),x,y,w,h,confidence:l.confidence}}
const cx=(c:Cell)=>c.x+c.w/2
const cy=(c:Cell)=>c.y+c.h/2
const median=(xs:number[])=>{const s=[...xs].sort((a,b)=>a-b);return s.length?s[Math.floor(s.length/2)]:0}

function datesIn(text:string){
 const out:string[]=[],re=/(\d{4})\s*[-/.年]\s*(\d{1,2})\s*[-/.月]\s*(\d{1,2})\s*日?/g
 let m:RegExpExecArray|null
 while((m=re.exec(text))){
  const y=+m[1],mo=+m[2],d=+m[3]
  if(y<1900||y>2100)continue
  const t=new Date(Date.UTC(y,mo-1,d))
  if(t.getUTCFullYear()!==y||t.getUTCMonth()!==mo-1||t.getUTCDate()!==d)continue
  out.push(`${y}-${String(mo).padStart(2,'0')}-${String(d).padStart(2,'0')}`)
 }
 return out
}
/** Use an explicit sampling date on the page; ambiguous pages leave the date empty for manual entry. */
export function ocrDate(lines:OcrLine[]){
 const sampled=new Set<string>()
 for(const l of lines){
  if(!/采样|采集|留样/.test(l.text))continue
  const ds=datesIn(l.text)
  if(ds.length){for(const d of ds)sampled.add(d);continue}
  const [x,y,w,h]=l.rect
  const right=lines.filter(r=>r.rect[0]>=x+w-5&&Math.abs(r.rect[1]+r.rect[3]/2-y-h/2)<Math.max(h,r.rect[3])*.55).sort((a,b)=>a.rect[0]-b.rect[0])
  const next=right[0]
  if(next&&next.rect[0]-x-w<260&&/^\s*\d{4}/.test(next.text))
   for(const d of datesIn(next.text))sampled.add(d)
 }
 if(sampled.size===1)return [...sampled][0]
 return ''
}

/**
 * Turn OCR lines into pending lab candidates using only explicit table headers.
 * Values and units are kept exactly as recognized (trimmed); nothing is guessed or converted.
 */
export function ocrRows(lines:OcrLine[],page:number):LabRow[]{
 const cells=lines.map(cell).filter(c=>c.text&&c.w>0&&c.h>0)
 const labels=cells.map(c=>({c,k:kindOf(c.text)!})).filter(v=>v.k)
 const band=Math.max(14,.75*median(labels.map(v=>v.c.h)))
 let best:{m:Cell,cur:Cell,unit:Cell,prev?:Cell,range?:Cell,flag?:Cell}|undefined
 for(const {c:m,k} of labels){
  if(k!=='metric')continue
  const near=(kind:Kind,minX:number)=>labels
   .filter(v=>v.k===kind&&Math.abs(cy(v.c)-cy(m))<=band&&cx(v.c)>minX)
   .sort((a,b)=>Math.abs(cy(a.c)-cy(m))-Math.abs(cy(b.c)-cy(m))||Math.abs(cx(a.c)-cx(m))-Math.abs(cx(b.c)-cx(m)))
  const cur=near('current',cx(m))[0]?.c
  if(!cur)continue
  const unit=near('unit',cx(cur))[0]?.c
  if(!unit)continue
  const prev=labels.filter(v=>v.k==='previous'&&Math.abs(cy(v.c)-cy(m))<=band&&cx(v.c)>cx(m)&&cx(v.c)<cx(unit))
   .sort((a,b)=>Math.abs(cy(a.c)-cy(m))-Math.abs(cy(b.c)-cy(m)))[0]?.c
  const extra=(kind:Kind)=>{const hits=labels.filter(v=>v.k===kind&&Math.abs(cy(v.c)-cy(m))<=band&&cx(v.c)>cx(m));return hits.length===1?hits[0].c:undefined}
  best={m,cur,unit,prev,range:extra('range'),flag:extra('flag')};break
 }
 if(!best)return []
 const headers=[{c:best.m,k:'metric' as Kind},{c:best.cur,k:'current' as Kind},{c:best.unit,k:'unit' as Kind}]
 if(best.prev)headers.push({c:best.prev,k:'previous'})
 if(best.range)headers.push({c:best.range,k:'range'})
 if(best.flag)headers.push({c:best.flag,k:'flag'})
 headers.sort((a,b)=>cx(a.c)-cx(b.c))
 const centers=headers.map(h=>cx(h.c))
 const headBottom=Math.max(...headers.map(h=>cy(h.c)))+.6*median(headers.map(h=>h.c.h))
 const skip=new Set<Cell>([best.m,best.cur,best.unit,...(best.prev?[best.prev]:[]),...(best.range?[best.range]:[]),...(best.flag?[best.flag]:[])])
 const column=(x:number):Kind|undefined=>{let i=0,best=Infinity;for(let k=0;k<centers.length;k++){const d=Math.abs(x-centers[k]);if(d<best){best=d;i=k}}return best<=Math.max(50,headers[i].c.w*.8)?headers[i].k:undefined}
 const body=cells.filter(c=>!skip.has(c)&&cy(c)>headBottom).sort((a,b)=>cy(a)-cy(b)||a.x-b.x)
 if(!body.length)return []
 const rowTol=Math.max(8,.6*median(body.map(c=>c.h)))
 const rows:{y:number,cells:Cell[]}[]=[]
 for(const c of body){
  const last=rows.at(-1),y=cy(c)
  if(last&&Math.abs(y-last.y)<=rowTol){last.cells.push(c);last.y=(last.y*(last.cells.length-1)+y)/last.cells.length}
  else rows.push({y,cells:[c]})
 }
 const date=ocrDate(lines),out:LabRow[]=[]
 for(const r of rows){
  const by:{[k in Kind]:Cell[]}={metric:[],current:[],previous:[],unit:[],range:[],flag:[]}
  for(const c of r.cells){const k=column(cx(c));if(k)by[k].push(c)}
  for(const k of Object.keys(by) as Kind[])by[k].sort((a,b)=>a.y-b.y||a.x-b.x)
  const metric=by.metric.map(c=>c.text).join('').trim()
  const unit=by.unit.map(c=>c.text).join('').trim()
  const numbers=by.current.filter(c=>/^\d{1,6}(\.\d{1,4})?$/.test(c.text))
  if(!metric||!unit||numbers.length!==1||by.current.length!==1||metric.length>96||unit.length>96)continue
  const value=numbers[0]
  const range=by.range.map(c=>c.text).join('').trim()
  const flag=by.flag.map(c=>c.text).join('').trim()
  if(range.length>96||flag.length>96)continue
  const confidence=Math.min(...by.metric.map(c=>c.confidence),value.confidence,...by.unit.map(c=>c.confidence),...by.range.map(c=>c.confidence),...by.flag.map(c=>c.confidence))
  out.push({page,rect:[value.x,value.y,value.w,value.h],metric,date,value:value.text,unit,context:'',range,flag,confidence:Math.round(confidence*1000)/1000})
 }
 return out
}

/** Strict four-column evidence for the optional retry, not a relaxation of normal OCR. */
function deskewHeaders(lines:OcrLine[]){
 const kinds:Kind[]=['metric','current','previous','unit']
 const matches=kinds.map(k=>lines.filter(l=>kindOf(l.text)===k))
 if(matches.some(xs=>xs.length!==1||xs[0].confidence<.90))return null
 if(['结果','结果值','测定结果'].includes(compact(matches[1][0].text)))return null
 const [m,c,p,u]=matches.map(([l])=>cell(l))
 const x=[m,c,p,u].map(cx)
 if(x[3]-x[0]<350||Math.min(x[1],x[2])-x[0]<75||
    x[3]-Math.max(x[1],x[2])<75||Math.abs(x[1]-x[2])<75)return null
 return {cells:[m,c,p,u],currentFirst:x[1]<x[2]}
}
/** Angle of the original bitmap, estimated from four explicit, well-separated header centers. */
export function deskewAngle(lines:OcrLine[],width:number,height:number){
 if(!(width>0&&height>0))return null
 const headers=deskewHeaders(lines)
 if(!headers)return null
 const points=headers.cells
 const x0=points.reduce((sum,c)=>sum+cx(c),0)/4,y0=points.reduce((sum,c)=>sum+cy(c),0)/4
 const slope=points.reduce((sum,c)=>sum+(cx(c)-x0)*(cy(c)-y0),0)/
             points.reduce((sum,c)=>sum+(cx(c)-x0)**2,0)
 const angle=Math.atan(slope*height/width)
 const deg=Math.abs(angle)*180/Math.PI
 if(!Number.isFinite(deg)||deg<2||deg>6||points.some(c=>Math.abs(cy(c)-y0-slope*(cx(c)-x0))>4))return null
 return angle
}
export function recoverDeskewRows(original:OcrLine[],rotated:OcrLine[],page:number,angle:number,width:number,height:number){
 const a=deskewHeaders(original),b=deskewHeaders(rotated)
 if(!a||!b||a.currentFirst!==b.currentFirst||!Number.isFinite(angle)||!(width>0&&height>0))return []
 const originalDate=ocrDate(original)
 const sin=Math.sin(angle),cos=Math.cos(angle)
 // A retry can help identify units and row grouping, but must confirm the exact same
 // number at the same physical location. Use the first pass box for original-PDF anchors.
 return ocrRows(rotated,page).flatMap(row=>{
  const [x,y,w,h]=row.rect
  const u=((x+w/2)/1000-.5)*width,v=((y+h/2)/1000-.5)*height
  const sx=((u*cos-v*sin)/width+.5)*1000,sy=((u*sin+v*cos)/height+.5)*1000
  const matches=original.filter(l=>l.text.trim()===row.value).map(cell)
   .filter(c=>Math.abs(cx(c)-sx)<=Math.max(8,c.w*.35)&&Math.abs(cy(c)-sy)<=Math.max(8,c.h*.35))
  if(matches.length!==1)return []
  const {x:ox,y:oy,w:ow,h:oh,confidence}=matches[0]
  return [{...row,rect:[ox,oy,ow,oh],date:row.date===originalDate?row.date:'',
   confidence:Math.round(Math.min(confidence,row.confidence??confidence)*1000)/1000}]
 })
}
