import Papa from 'papaparse'
import {unzipSync,strFromU8} from 'fflate'
export type Sheet={name:string,rows:string[][],epoch1904:boolean}
const fail=():never=>{throw Error('sheetError')}
export function csv(text:string):Sheet{
 const result=Papa.parse<string[]>(text.replace(/(?:\r\n|\n|\r)$/,''),{delimitersToGuess:[',',';','\t'],preview:2002})
 if(result.errors.length||result.data.length>2001||result.data.some(r=>r.length>80))fail()
 return {name:'CSV',rows:result.data,epoch1904:false}
}
export function workbook(bytes:Uint8Array):Sheet[]{
 let size=0
 const files=unzipSync(bytes,{filter:f=>{
  if(!/^xl\/(workbook.xml|_rels\/workbook.xml.rels|sharedStrings.xml|worksheets\/[^/]+\.xml)$/.test(f.name))return false
  size+=f.originalSize
  if(size>16*1024*1024)fail()
  return true
 }})
 const xml=(name:string)=>{
  const src=strFromU8(files['xl/'+name]??fail())
  if(/<!DOCTYPE|<!ENTITY/i.test(src))fail()
  const doc=new DOMParser().parseFromString(src,'application/xml')
  if(doc.querySelector('parsererror'))fail()
  return doc
 }
 const all=(node:Document|Element,name:string)=>Array.from(node.getElementsByTagNameNS('*',name))
 const rich=(el:Element)=>all(el,'t').map(t=>t.textContent).join('')
 const book=xml('workbook.xml')
 const epoch1904=['1','true'].includes(all(book,'workbookPr')[0]?.getAttribute('date1904')||'')
 const rel=new Map(all(xml('_rels/workbook.xml.rels'),'Relationship').map(r=>[r.getAttribute('Id'),r.getAttribute('Target')]))
 const strings=files['xl/sharedStrings.xml']?all(xml('sharedStrings.xml'),'si').map(rich):[]
 const sheets=all(book,'sheet').filter(s=>!['hidden','veryHidden'].includes(s.getAttribute('state')||''))
 if(!sheets.length||sheets.length>32)fail()
 let cells=0,characters=0
 return sheets.map(sheet=>{
  const target=rel.get(sheet.getAttribute('r:id'))?.replace(/^\/xl\//,'')??fail()
  if(!/^worksheets\/[^/]+\.xml$/.test(target))fail()
  const rows:string[][]=[]
  for(const c of all(xml(target),'c')){
   const m=/^([A-Z]{1,2})(\d+)$/.exec(c.getAttribute('r')||'')??fail()
   const col=[...m[1]].reduce((a,l)=>a*26+l.charCodeAt(0)-64,0)-1
   const row=Number(m[2])-1
   if(col>=80||row<0||row>2000||++cells>120000)fail()
   const type=c.getAttribute('t'),v=all(c,'v')[0]?.textContent??''
   const value=all(c,'f').length||type==='e'||type==='b'?'\u0000':type==='inlineStr'?rich(c):type==='s'?(/^\d+$/.test(v)?strings[Number(v)]??fail():fail()):v
   characters+=value.length
   if(characters>16000000||value.length>32767)fail()
   const line=rows[row]??=[]
   if(line[col]!==undefined)fail()
   line[col]=value
  }
  return {name:sheet.getAttribute('name')??fail(),epoch1904,rows:Array.from(rows,r=>r||[])}
 })
}
