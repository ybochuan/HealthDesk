export type LabRow={page:number,rect:number[],metric:string,date:string,value:string,unit:string,context:string,range:string,flag:string,confidence?:number}
export const NOT_PROVIDED='原报告未提供'
export const MAX_CANDIDATES=500
export type FieldState='recorded'|'notRecorded'|'notProvided'
export function fieldState(value:string|undefined):FieldState{
 const text=(value??'').trim()
 if(text===NOT_PROVIDED)return 'notProvided'
 return text?'recorded':'notRecorded'
}
export type Decision={index:number,row:LabRow,skip:boolean}
export type Action='correct'|'voidResult'|'reinstate'
export type Revision={at:string,change:{operation:string,index:number,action:Action,expected:number,row:LabRow|null,reason:string}}
export type OcrPageIssue='noCandidates'|'failed'
export type Report={ocr_issues?:Record<number,OcrPageIssue>;id:string,name:string,pages:number,candidates:LabRow[],decisions:Decision[],audit:string[],revisions?:Revision[]}
export function currentResults(report:Report){
 const byIndex=new Map(report.decisions.map(d=>[d.index,{...d,voided:false,version:1}]))
 for(const {change:c} of report.revisions??[]){
  const result=byIndex.get(c.index)!
  if(c.row)result.row=c.row
  result.voided=c.action==='voidResult'
  result.version++
 }
 return [...byIndex.values()]
}
export type Cell={text:string,x:number,y:number,w:number,h:number}
export type LabPoint=LabRow & {id:string,index:number,name:string}
// Revisions can remove the selected group; fall back to the first one instead of an empty card.
export const labGroupKey=(p:Pick<LabRow,'metric'|'unit'|'context'>)=>JSON.stringify([p.metric,p.unit,p.context])
export function groupIndex(groups:LabPoint[][],current:string){
 return Math.max(0,groups.findIndex(([point])=>point&&labGroupKey(point)===current))
}
export function series(reports:Report[]){
 const groups=new Map<string,LabPoint[]>()
 for(const report of reports)for(const {index,row,skip,voided} of currentResults(report)){
  if(skip||voided)continue
  const key=labGroupKey(row)
  if(!groups.has(key))groups.set(key,[])
  groups.get(key)!.push({...row,id:report.id,index,name:report.name})
 }
 return Array.from(groups.values(),points=>points.sort((a,b)=>a.date.localeCompare(b.date)))
}
export function pending(r:Report){return r.candidates.length-r.decisions.filter(d=>d.index<r.candidates.length).length}
// Only suggest rows for a single, explicit current/previous table. Never infer missing dates.
import {columnLabel,genericResult,sampleLabel,samplingDay,type LabColumn} from './labHeaders.ts'
export function extract(cells:Cell[],page:number):LabRow[]{
 const labels=cells.filter(c=>sampleLabel(c.text))
 const find=(key:LabColumn)=>cells.filter(c=>columnLabel(c.text)===key)
 const metrics=find('metric'),currents=find('current'),priors=find('previous'),units=find('unit')
 if(labels.length!==1||metrics.length!==1||currents.length!==1||priors.length>1||units.length!==1)return []
 const [label]=labels,[metric]=metrics,[now]=currents,[prev]=priors,[unit]=units
 const aligned=(a:Cell,b:Cell)=>Math.abs(a.y+a.h/2-b.y-b.h/2)<=Math.max(5,Math.min(a.h,b.h)*.6)
 if(!(label.y<metric.y&&[now,...priors,unit].every(c=>aligned(c,metric))))return []
 if(cells.some(c=>aligned(c,metric)&&genericResult(c.text)))return []
 type Key=LabColumn
 const columns:{key?:Key,c:Cell}[]=[{key:'metric',c:metric},{key:'current',c:now},{key:'unit',c:unit}]
 if(prev)columns.push({key:'previous',c:prev})
 for(const key of ['range','flag'] as const){
  const matches=find(key).filter(c=>aligned(c,metric))
  columns.push(...matches.map(c=>({key:matches.length===1?key:undefined,c})))
 }
 const center=(c:Cell)=>c.x+c.w/2
 columns.sort((a,b)=>center(a.c)-center(b.c))
 if(columns[0].c!==metric||columns.some((a,i)=>i>0&&center(a.c)-center(columns[i-1].c)<30&&(a.key||columns[i-1].key)))return []
 // A missing previous header must never turn a numeric history column into the current value.
 if(!prev&&cells.some(c=>aligned(c,metric)&&c.text.trim()&&!columnLabel(c.text)))return []
 const columnOf=(c:Cell):Key|undefined=>{let i=0,best=Infinity;for(let k=0;k<columns.length;k++){const d=Math.abs(center(c)-center(columns[k].c));if(d<best){best=d;i=k}}return best<=Math.max(50,columns[i].c.w*.8)?columns[i].key:undefined}
 const dates=cells.filter(c=>aligned(c,label)&&c.x>=label.x+label.w-5&&/^\d{4}[-/.年]/.test(c.text))
 if(dates.length!==1)return []
 const date=samplingDay(dates[0].text)
 if(!date)return []
 const rows:LabRow[]=[]
 for(const m of cells.filter(c=>c.y>metric.y+metric.h&&Math.abs(c.x-metric.x)<35)){
  const line=cells.filter(c=>aligned(c,m)).sort((a,b)=>a.x-b.x)
  if(line[0]!==m||line.some(c=>/^[<>=≤≥＜＞]+$/.test(c.text.trim())))continue
  if(!prev&&line.some(c=>!columnOf(c)&&/\d/.test(c.text)))continue
  const by:Record<Key,Cell[]>={metric:[],current:[],previous:[],unit:[],range:[],flag:[]}
  for(const c of line){const k=columnOf(c);if(k)by[k].push(c)}
  const word=(xs:Cell[])=>xs.map(c=>c.text).join('').trim()
  const metricText=word(by.metric),unitText=word(by.unit)
  const numbers=by.current.filter(c=>/^\d{1,6}(\.\d{1,4})?$/.test(c.text))
  if(by.metric.length!==1||by.current.length!==1||by.previous.length!==priors.length||by.unit.length!==1)continue
  if(Math.abs(by.current[0].x-now.x)>35||(prev&&Math.abs(by.previous[0].x-prev.x)>35)||Math.abs(by.unit[0].x-unit.x)>35)continue
  if(!metricText||!unitText||numbers.length!==1||metricText.length>96||unitText.length>96)continue
  const rangeText=word(by.range),flagText=word(by.flag)
  if(rangeText.length>96||flagText.length>96)continue
  const v=numbers[0]
  rows.push({page,rect:[v.x,v.y,v.w,v.h],metric:metricText,date,value:v.text,unit:unitText,context:'',range:rangeText,flag:flagText})
 }
 return rows
}
