import {GlobalWorkerOptions,getDocument, type PDFDocumentProxy} from 'pdfjs-dist'
import worker from 'pdfjs-dist/build/pdf.worker.min.mjs?url'
import {extract,type LabRow} from './reports'
GlobalWorkerOptions.workerSrc=worker
export function openPdf(data:ArrayBuffer){
 const base=new URL('.',location.href).href
 return getDocument({data:new Uint8Array(data),cMapUrl:base+'cmaps/',cMapPacked:true,
  standardFontDataUrl:base+'standard_fonts/',useWorkerFetch:true,
  maxImageSize:24000000,enableXfa:false,useWasm:false,stopAtErrors:true})
}
export async function candidates(doc:PDFDocumentProxy){
 const rows:LabRow[]=[]
 if(doc.numPages>40)throw Error()
 for(let n=1;n<=doc.numPages;n++){
  const p=await doc.getPage(n)
  if(p.rotate!==0)continue
  const view=p.getViewport({scale:1})
  const cells=(await p.getTextContent()).items.flatMap(i=>{
   if(!('str' in i)||!i.str.trim()||i.transform[1]||i.transform[2])return []
   const [left,base]=view.convertToViewportPoint(i.transform[4],i.transform[5])
   const x=Math.round(1000*left/view.width),y=Math.round(1000*(base-i.height*.88)/view.height)
   const w=Math.round(1000*i.width/view.width),h=Math.round(1000*i.height/view.height)
   return x>=0&&y>=0&&w>0&&h>0&&x+w<=1000&&y+h<=1000?[{text:i.str.trim(),x,y,w,h}]:[]
  })
  rows.push(...extract(cells,n))
  p.cleanup()
 }
 return rows.slice(0,500)
}
export function encoded(data:ArrayBuffer){
 const bytes=new Uint8Array(data)
 let s=''
 for(let n=0;n<bytes.length;n+=32768)s+=String.fromCharCode(...bytes.subarray(n,n+32768))
 return btoa(s)
}
