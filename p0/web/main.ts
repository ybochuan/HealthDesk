import { createApp, h, nextTick, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { init, use, type ECharts } from "echarts/core";
import { LineChart } from "echarts/charts";
import { GridComponent, TooltipComponent, DataZoomComponent } from "echarts/components";
import { CanvasRenderer } from "echarts/renderers";
import { getDocument, GlobalWorkerOptions, type PDFDocumentProxy } from "pdfjs-dist";
import worker from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import "./style.css";

use([LineChart, GridComponent, TooltipComponent, DataZoomComponent, CanvasRenderer]);
GlobalWorkerOptions.workerSrc = worker;
type Fact = { page:number; date:string; raw:string; unit:string; bbox:number[] };
type Result = { cipher:string; sha256:string; test:boolean; snapshot:{ obs:Fact[]; bp:[string, number, number][] } };
const selected = ref(0), message = ref("读取恢复结果…"), facts = ref<Fact[]>([]);
const $ = (id:string) => document.getElementById(id)!;
let pdf:PDFDocumentProxy, chart:ECharts, last:Promise<void>, generation=0;
const checked:number[]=[];
function ensure(ok:unknown, reason:string) { if(!ok) throw Error(reason); }
function choose(index:number) {
  selected.value = index;
  last = renderPage(facts.value[index], ++generation);
  return last;
}
createApp({render:()=>h("div", {id:"pane"},[
  h("p", "HealthDesk P0 · 合成样本 · 不接受个人资料"),
  h("div",{id:"chart"}),
  h("div",{id:"split"},[
    h("div",{id:"source"},[h("canvas",{id:"page"})]),
    h("section", [
      h("b","已恢复的核对记录"),
      ...facts.value.map((r,i)=>h("button",{onClick:()=>choose(i),"aria-pressed":selected.value===i},
        r.date+"　"+r.raw+" "+r.unit+"　P"+r.page)),
      h("p",{id:"status"},message.value)
    ])
  ])
])}).mount("#app");

async function renderPage(row:Fact, n:number) {
  const page=await pdf.getPage(row.page);
  const view=page.getViewport({scale:2});
  const canvas=document.createElement("canvas");
  canvas.width=view.width;canvas.height=view.height;
  await page.render({canvas,viewport:view}).promise;
  const ctx=canvas.getContext("2d")!;
  const [l,t,r,b]=row.bbox;
  const x=Math.floor(l*canvas.width),y=Math.floor(t*canvas.height);
  const w=Math.ceil((r-l)*canvas.width),ht=Math.ceil((b-t)*canvas.height);
  ensure(x>0 && y>0 && w>0 && ht>0 && x+w<canvas.width && y+ht<canvas.height,"bounds");
  const pixels=ctx.getImageData(x,y,w,ht).data;
  ensure(pixels.some((v,i)=>i%4===0 && v<105),"blank anchor");
  if(n!==generation) return;
  ctx.strokeStyle="#b04600";ctx.lineWidth=3;ctx.strokeRect(x-5,y-5,w+10,ht+10);
  const visible=$("page") as HTMLCanvasElement;
  visible.width=canvas.width;visible.height=canvas.height;
  visible.getContext("2d")!.drawImage(canvas,0,0);
  checked.push(page.pageNumber);
  message.value="原件第 "+row.page+" 页 · 已校验原文区域";
}
const errors:string[]=[];
window.addEventListener("error",e=>errors.push(e.message));
window.addEventListener("securitypolicyviolation",e=>errors.push(e.violatedDirective));
async function run(){
  const result=await invoke<Result>("snapshot");
  const data=await invoke<ArrayBuffer>("evidence");
  const digest=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",data)),b=>b.toString(16).padStart(2,"0")).join("");
  ensure(digest===result.sha256,"PDF digest");
  const base=new URL(".",location.href).href;
  pdf=await getDocument({data:new Uint8Array(data),cMapUrl:base+"cmaps/",cMapPacked:true,
    standardFontDataUrl:base+"standard_fonts/",useWorkerFetch:true}).promise;
  const text=await (await pdf.getPage(1)).getTextContent();
  const tokens=text.items.flatMap(i=>"str" in i?[i.str]:[]).join("");
  ensure(["血糖","本次","上次","5.2","4.9"].every(s=>tokens.includes(s)),"PDF.js text layer");
  ensure(pdf.numPages===3,"page count");
  const bp=result.snapshot.bp;
  facts.value=result.snapshot.obs;
  await nextTick();
  chart=init($("chart"));
  const series=(i:1|2)=>facts.value.map(row=>bp.find(e=>e[0]===row.date)?.[i]??null);
  chart.setOption({
    animation:false,tooltip:{trigger:"axis",renderMode:"richText"},
    grid:{left:50,right:60,top:28,bottom:44},
    xAxis:{type:"category",data:facts.value.map(r=>r.date.slice(5))},
    yAxis:[{type:"value",min:5,max:5.6,name:"mmol/L"},{type:"value",min:60,max:140,name:"mmHg"}],
    dataZoom:[{type:"inside",filterMode:"none"}],
    series:[
      {name:"血糖",type:"line",symbol:"circle",showAllSymbol:true,symbolSize:14,data:facts.value.map(r=>Number(r.raw))},
      ...([1,2] as const).map(i=>({name:i===1?"收缩压":"舒张压",type:"line",yAxisIndex:1,connectNulls:false,data:series(i)}))
    ]});
  chart.on("click",p=>{if(p.seriesIndex===0)choose(p.dataIndex);});
  new ResizeObserver(()=>chart.resize()).observe($("chart"));
  await choose(0);
  if(!result.test) return;
  ensure(series(1)[1]===null && series(2)[1]===null,"missing BP");
  const layouts:number[][]=[];
  for(const width of [1440,1280])for(const scale of [1,1.25,1.5]){
    const logical=Math.floor(width/scale);
    $("pane").style.width=logical+"px";chart.resize();
    const split=$("split");
    ensure(split.scrollWidth<=logical && $("pane").scrollWidth<=logical && chart.getWidth()===logical,"overflow "+logical);
    layouts.push([width,scale,logical]);
  }
  $("pane").style.width="";chart.resize();
  chart.dispatchAction({type:"dataZoom",start:20,end:90});
  ensure((chart.getOption().dataZoom as {start:number}[])[0].start===20,"zoom");
  chart.dispatchAction({type:"dataZoom",start:0,end:100});
  chart.getZr().flush();
  const canvas=$("chart").querySelector("canvas")!;
    const rect=canvas.getBoundingClientRect();
  const events:string[]=[];
  chart.getZr().on("mousedown",e=>void events.push("down:"+e.offsetX+","+e.offsetY+" "+e.target?.type));
  chart.getZr().on("mouseup",e=>void events.push("up:"+e.offsetX+","+e.offsetY+" "+e.target?.type));
  chart.getZr().on("click",e=>void events.push("click:"+e.offsetX+","+e.offsetY+" "+e.target?.type));
  for(const i of [1,2,0]){
    const [x,y]=chart.convertToPixel({seriesIndex:0},[i,Number(facts.value[i].raw)]) as number[];
    const before=checked.length;
    for(const type of ["pointermove","mousemove","pointerdown","mousedown","pointerup","mouseup","click"]){
      canvas.dispatchEvent(new PointerEvent(type,{pointerType:"mouse",clientX:rect.left+x,clientY:rect.top+y,bubbles:true,view:window}));
    }
    await last;
    ensure(checked.length===before+1 && checked.at(-1)===i+1,"chart click "+JSON.stringify({i,x,y,rect,events}));
  }
  const external=performance.getEntriesByType("resource").filter(r=>new URL(r.name).origin!==location.origin && !r.name.startsWith("blob:") && !r.name.startsWith("http://ipc.localhost/")).length;
  ensure(!external && !errors.length,JSON.stringify({external,errors}));
  await invoke("finish",{report:{ok:true,layouts,checked,sha256:digest,zoom:true,missingBP:true,external,errors,dpr:devicePixelRatio,ua:navigator.userAgent}});
}
run().catch(async e=>{
  message.value=String(e);
  await invoke("finish",{report:{ok:false,error:String(e),checked,errors}});
});





