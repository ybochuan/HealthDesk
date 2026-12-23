// Only normalize column labels. Values, metric identities, source units and flags stay verbatim.
const names={
 metric:['检验项目','检查项目','项目名称','检验项目名称','检查项目名称','项目','Test','Test name','Analyte'],
 current:['本次结果','本次测定','本次值','本次','当前结果','Current result','Current value','Current'],
 previous:['上次结果','上次测定','上次值','上次','前次结果','前次','既往结果','Previous result','Previous value','Previous'],
 unit:['单位名称','计量单位','单位','Unit','Units'],
 range:['参考区间','参考范围','参考值','参考值范围','正常参考区间','正常参考范围','本次参考区间','本次参考范围','Reference interval','Reference range'],
 flag:['原文标记','原报告标记','原始标记','异常提示','异常标记','提示','Flag']
}
export type LabColumn=keyof typeof names
const norm=(s:string)=>s.replace(/\s+/g,'').toLowerCase()
const lookup=new Map<string,LabColumn>()
for(const k of Object.keys(names) as LabColumn[])for(const name of names[k])lookup.set(norm(name),k)
export const columnLabel=(text:string)=>lookup.get(norm(text))
export const genericResult=(text:string)=>['结果','结果值','测定结果','result','results'].includes(norm(text))
export const sampleLabel=(s:string)=>/^(?:采样日期|采集日期|留样日期|sample date|collection date|specimen collection date)\s*[:：]?$/i.test(s.trim())
export function samplingDay(raw:string){
 const m=/^(\d{4})[-/.年](\d{1,2})[-/.月](\d{1,2})日?$/.exec(raw)
 if(!m)return ''
 const date=m[1]+'-'+m[2].padStart(2,'0')+'-'+m[3].padStart(2,'0')
 const ms=Date.parse(date)
 return Number.isFinite(ms)&&new Date(ms).toISOString().slice(0,10)===date?date:''
}
