import {GlobalWorkerOptions,getDocument,OPS,type PDFDocumentProxy} from 'pdfjs-dist/legacy/build/pdf.mjs'
import worker from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url'
import {extract,type LabRow} from './reports'
import {textLayerUsable} from './ocr'
GlobalWorkerOptions.workerSrc=worker
export function openPdf(data:ArrayBuffer){
 const base=new URL('.',location.href).href
 return getDocument({data:new Uint8Array(data),cMapUrl:base+'cmaps/',cMapPacked:true,
  standardFontDataUrl:base+'standard_fonts/',useWorkerFetch:true,
  maxImageSize:24000000,enableXfa:false,useWasm:false,stopAtErrors:true})
}
const rasterPaint=new Set<number>([
 OPS.paintImageXObject,OPS.paintInlineImageXObject,OPS.paintInlineImageXObjectGroup,OPS.paintImageXObjectRepeat,
 OPS.paintImageMaskXObject,OPS.paintImageMaskXObjectGroup,OPS.paintImageMaskXObjectRepeat,
])
/** Extract text-layer rows first; OCR scanned pages and raster pages with no supported text rows. */
export async function candidates(doc:PDFDocumentProxy){
 const rows:LabRow[]=[],ocrPages:number[]=[],unrecognizedPages:number[]=[]
 if(doc.numPages>40)throw Error()
 for(let n=1;n<=doc.numPages;n++){
  const p=await doc.getPage(n)
  try{
   const items=await p.getTextContent().then(result=>result.items,()=>[])
   if(!textLayerUsable(items.flatMap(i=>'str' in i?[{text:i.str}]:[]))){
    ocrPages.push(n)
    continue
   }
   {
    const view=p.getViewport({scale:1})
    const cells=items.flatMap(i=>{
     if(!('str' in i)||!i.str.trim()||i.dir==='ttb')return []
     // Use the same displayed coordinate space as the PDF canvas. Only accept
     // upright text after page rotation, never rotate a sideways numeric box by guesswork.
     const [a,b,c,d,x0,y0]=i.transform
     if(a*d-b*c<=0||Math.abs(a*c+b*d)>1e-4)return []
     const [ex,ey]=view.convertToViewportPoint(x0+a,y0+b)
     const [left,base]=view.convertToViewportPoint(i.transform[4],i.transform[5])
     if(ex<=left||Math.abs(ey-base)>1e-4)return []
     const x=Math.round(1000*left/view.width),y=Math.round(1000*(base-i.height*.88)/view.height)
     const w=Math.round(1000*i.width/view.width),h=Math.round(1000*i.height/view.height)
     return x>=0&&y>=0&&w>0&&h>0&&x+w<=1000&&y+h<=1000?[{text:i.str.trim(),x,y,w,h}]:[]
    })
    const extracted=extract(cells,n)
    if(extracted.length){rows.push(...extracted);continue}
   }
   // A selectable title or date is not proof that the table itself is selectable.
   // If inspection fails, let the existing OCR path report the page if rendering also fails.
   const imageBacked=await p.getOperatorList().then(ops=>ops.fnArray.some(op=>rasterPaint.has(op)),()=>true)
   if(imageBacked)ocrPages.push(n)
   else unrecognizedPages.push(n)
  }finally{p.cleanup()}
 }
 return {rows,ocrPages,unrecognizedPages}
}
/** Render one page to PNG bytes (base64) for the native OCR command; long side capped at 2000 px. */
export async function pageImage(doc:PDFDocumentProxy,n:number){
 const p=await doc.getPage(n)
 try{
  const base=p.getViewport({scale:1})
  const scale=Math.min(2,2000/Math.max(base.width,base.height))
  const viewport=p.getViewport({scale})
  const canvas=document.createElement('canvas')
  canvas.width=Math.ceil(viewport.width);canvas.height=Math.ceil(viewport.height)
  await p.render({canvas,viewport}).promise
  return {canvas,png:await pngData(canvas)}
 }finally{p.cleanup()}
}
export async function rotateScan(original:HTMLCanvasElement,angle:number){
 const canvas=document.createElement('canvas')
 canvas.width=original.width;canvas.height=original.height
 const ctx=canvas.getContext('2d')
 if(!ctx)throw Error('report.ocrInputInvalid')
 ctx.fillStyle='#fff';ctx.fillRect(0,0,canvas.width,canvas.height)
 ctx.translate(canvas.width/2,canvas.height/2);ctx.rotate(-angle)
 ctx.drawImage(original,-canvas.width/2,-canvas.height/2)
 return pngData(canvas)
}
async function pngData(canvas:HTMLCanvasElement){
 const blob=await new Promise<Blob>((resolve,reject)=>canvas.toBlob(b=>b?resolve(b):reject(Error('report.ocrInputInvalid')),'image/png'))
 return encoded(await blob.arrayBuffer())
}
export function encoded(data:ArrayBuffer){
 const bytes=new Uint8Array(data)
 let s=''
 for(let n=0;n<bytes.length;n+=32768)s+=String.fromCharCode(...bytes.subarray(n,n+32768))
 return btoa(s)
}
