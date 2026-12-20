export type LabRow={page:number,rect:number[],metric:string,date:string,value:string,unit:string,context:string,range:string,flag:string,confidence?:number}
export const NOT_PROVIDED='原报告未提供'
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
export function extract(cells:Cell[],page:number):LabRow[]{
 const find=(text:string)=>cells.filter(c=>c.text===text)
 const headers=['采样日期','项目','本次','上次','单位'].map(find)
 if(headers.some(h=>h.length!==1))return []
 const [[label],[metric],[now],[prev],[unit]]=headers
 const aligned=(a:Cell,b:Cell)=>Math.abs(a.y+a.h/2-b.y-b.h/2)<=Math.max(5,Math.min(a.h,b.h)*.6)
 if(!(label.y<metric.y&&metric.x<now.x&&now.x<prev.x&&prev.x<unit.x&&[now,prev,unit].every(c=>aligned(c,metric))))return []
 const dates=cells.filter(c=>aligned(c,label)&&c.x>label.x&&/^\d{4}-\d\d-\d\d$/.test(c.text))
 if(dates.length!==1)return []
 const date=dates[0].text
 if(!Number.isFinite(Date.parse(date))||new Date(date).toISOString().slice(0,10)!==date)return []
 const rows:LabRow[]=[]
 for(const m of cells.filter(c=>c.y>metric.y+metric.h&&Math.abs(c.x-metric.x)<35)){
  const line=cells.filter(c=>aligned(c,m)).sort((a,b)=>a.x-b.x)
  if(line.length!==4||line[0]!==m)continue
  const [,v,p,u]=line
  if(Math.abs(v.x-now.x)>35||Math.abs(p.x-prev.x)>35||Math.abs(u.x-unit.x)>35)continue
  if(!/^\d{1,6}(\.\d{1,4})?$/.test(v.text)||!/[a-zA-Z%°μ]/.test(u.text)||m.text.length>96||u.text.length>96)continue
  rows.push({page,rect:[v.x,v.y,v.w,v.h],metric:m.text,date,value:v.text,unit:u.text,context:'',range:'',flag:''})
 }
 return rows
}
