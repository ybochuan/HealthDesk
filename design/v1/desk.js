// Standalone design study. All dates, names, reports and readings are fictional.
const $=s=>document.querySelector(s), $$=s=>[...document.querySelectorAll(s)]
const query=new URLSearchParams(location.search),pref=matchMedia('(prefers-color-scheme:dark)'),narrow=matchMedia('(max-width:959px)'),mid=matchMedia('(max-width:1199px)')
const read=(k,d)=>{try{return localStorage.getItem('hd.preview.'+k)||d}catch{return d}}
const remember=(k,v)=>{try{localStorage.setItem('hd.preview.'+k,v)}catch{}}
let en=(query.get('lang')||read('lang','zh'))==='en',theme=query.get('theme')||read('theme','system')
const single=query.get('state')==='single',today=Date.UTC(2026,11,18),day=86400000
let page=query.get('page')||'home',openPanel='',folded=mid.matches,chosen=single?4:query.get('state')==='weight'?2:0,offset=0,range=30,years=0,full=false,chart,focusId,noticeTimer,tab=query.get('state')==='original'?'source':'review',selected=query.get('state')==='original'?1:0,zoom=1
let cards=single?[4,0,1,2]:[0,1,2,3],checked=new Set(),saved=[],fromPage='home',positions={source:0,review:0}
const t=(zh,eng)=>en?eng:zh,locale=()=>t('zh-CN','en-US')
const fmt=(d,opts)=>new Date(today+d*day).toLocaleDateString(locale(),{timeZone:'UTC',...opts})
const when=d=>fmt(d,{month:'short',day:'numeric'}),stamp=d=>fmt(d,{year:'numeric',month:'short',day:'numeric'})
const short=d=>d===0?t('今天','Today'):when(d),number=v=>Number(v).toLocaleString(locale(),{minimumFractionDigits:String(v).split('.')[1]?.length||0,maximumFractionDigits:4})
const svg=(id,n=19)=>`<svg aria-hidden="true" width="${n}" height="${n}" viewBox="0 0 24 24" stroke="currentColor" fill="none" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round">${icons[id]}</svg>`
const btn=(act,icon,label,cls='',extra='')=>`<button type="button" data-a="${act}" class="${cls}" ${extra}>${icon?svg(icon,18):''}${label}</button>`
const ic=(act,icon,label,cl='')=>btn(act,icon,'','ico '+cl,`aria-label="${label}" title="${label}"`)
const segment=(key,options,value)=>`<div class="segment">${options.map(([id,label])=>btn(key+':'+id,'',label,id===value?'on':'',`aria-pressed="${value===id}"`)).join('')}</div>`
const names=()=>[t('血压','Blood pressure'),t('心率','Heart rate'),t('体重','Weight'),t('空腹血糖','Fasting glucose'),t('总胆固醇','Cholesterol'),t('体温','Temperature')]
const units=['mmHg','bpm','kg','mmol/L','mmol/L','°C'],marks=['heart-pulse','activity','scale','droplet','flask-conical','thermometer'],tones=['main','blue','iris','sea','blue','iris']
const source=i=>[t('家用血压计','Home monitor'),t('脉搏仪','Pulse meter'),t('体重秤','Scales'),t('血糖仪','Glucose meter'),t('体检报告','Lab report'),t('体温计','Thermometer')][i]
const clock=['07:42','07:43','07:30','07:35','','07:32']
const labs=()=>[[t('总胆固醇','Total cholesterol'),'4.62','mmol/L'],[t('甘油三酯','Triglycerides'),'1.18','mmol/L'],[t('高密度脂蛋白胆固醇','HDL cholesterol'),'1.46','mmol/L'],[t('低密度脂蛋白胆固醇','LDL cholesterol'),'2.51','mmol/L']]
const origin=['总胆固醇','甘油三酯','高密度脂蛋白胆固醇','低密度脂蛋白胆固醇']
const bp=[117,121,119,125,128,123,121,116,119,124,122,130,126,120,118,123,127,125,121,115,119,122,128,132,125,122,117,121,124,122]
const low=[73,75,72,79,81,77,75,70,74,78,76,82,81,74,73,75,80,78,74,71,75,77,80,83,80,76,72,74,78,76]
const hr=[71,70,72,75,69,72,74,72,71,76,70,73,75,73,70,71,69,70,75,71,70,74,72,71,67,71,73,69,70,72]
const wt=[68.6,68.8,68.7,68.9,68.7,68.8,68.6,68.4,68.7,68.5,68.4,68.6,68.5,68.7,68.8,68.5,68.6,68.4,68.7,68.5,68.4,68.5,68.4,68.3,68.4,68.3,68.1,68.2,68.3,68.2]
const glu=[5,5.1,5.4,5.3,5.1,5.2,5.3,5.1,4.9,5.2,5.3,5.1,5.4,5.1,5,5.2,5.3,5.1,5.2,5.4,5.3,5.1,5,5.1,5.2,5.1,5.3,5.4,5.2,5.1]
function record(i,d){
 const manual=saved.find(r=>r.i===i&&r.d===d)
 if(manual)return manual
 if(i===4){
  const v=single?({'-2':'4.62'})[d]:({'-720':'4.39','-418':'4.58','-135':'4.51','-2':checked.has(0)?'4.62':null})[d]
  return v?{i,d,v:[v],time:''}:null
 }
 if(single||d< -89||d>0||[-64,-55,-54,-40].includes(d)||i===3&&d===-17)return null
 const k=(d+89)%30,j=Math.floor(-d/30),val=[ [bp[k]-j,low[k]+j],[hr[k]+j],[(wt[k]+j*.1).toFixed(1)],[glu[k].toFixed(1)],[],[(36.3+hr[k]%5/10).toFixed(1)] ][i]
 return {i,d,v:val,time:clock[i]}
}
const seriesFor=i=>i===4?[-720,-418,-135,-2].filter(d=>d<=offset&&(!years||d>offset-365)).map(d=>record(i,d)).filter(Boolean):Array.from({length:range},(_,k)=>record(i,offset-range+1+k))
const lastRow=i=>seriesFor(i).filter(Boolean).at(-1)
const val=r=>r?r.v.map(number).join('<em>/</em>')+`<span class="unit">${units[r.i]}</span>`:'—'
const desc=r=>r?[short(r.d),r.time,' · ',r.manual?t('手动记录','Manual'):source(r.i)].join(' ').trim():t('暂无记录','No records')
function spark(i){
 const vals=seriesFor(i).slice(-15).map(x=>x?+x.v[0]:null),nums=vals.filter(v=>v!==null),lo=Math.min(...nums),span=Math.max(...nums)-lo
 if(nums.length<2)return ''
 const pt=(v,k)=>[2+k*96/(vals.length-1),29-23*(v-lo)/(span||1)]
 let path='',area=''
 vals.forEach((v,k)=>{if(v==null)return
 const [x,y]=pt(v,k),start=vals[k-1]==null,end=vals[k+1]==null
 path+=(start?'M':'L')+x+','+y
 area+=(start?'M'+x+',37':'')+'L'+x+','+y+(end?'L'+x+',37Z':'')})
 return `<svg class="spark" viewBox="0 0 100 38" aria-hidden="true"><defs><linearGradient id="g${i}" x2="0" y2="1"><stop stop-color="currentColor" stop-opacity=".19"/><stop offset="1" stop-color="currentColor" stop-opacity="0"/></linearGradient></defs><path fill="url(#g${i})" d="${area}"/><path d="${path}" stroke="currentColor" fill="none" stroke-width="1.7" stroke-linejoin="round" stroke-linecap="round"/></svg>`
}
const brand=`<svg width="35" height="35" viewBox="0 0 40 40" aria-hidden="true"><rect x="1" y="1" width="38" height="38" rx="12" fill="currentColor"/><path d="M7 21h7l4-10 5 18 4-10h6" stroke="var(--on)" fill="none" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/></svg>`
function landscape(){
 let seed=33;const r=()=>((seed=seed*16807%2147483647)/2147483647)
 let art='<circle cx="140" cy="67" r="22" opacity=".10"/>'
 for(let l=0;l<5;l++){
  let p='M-2 290',trees=''
  for(let x=-2;x<=224;x+=2){
   const y=105+l*22+Math.sin(x/42+l*2)*20+Math.sin(x/14+l*3)*3+r()*3
   p+='L'+x+' '+y
   if(l>=2&&r()>.44){
    const h=(r()*10+3)*(l-1)*(1+Math.cos(x/35)*.5)
    trees+=`M${x} ${y-h}l${-h*.13} ${h+2}h${h*.26}z`
   }
  }
  art+=`<path fill="currentColor" opacity="${.055+l*.026}" d="${p}V290Z${trees}"/>`
 }
 return `<div class="scenery"><svg viewBox="0 0 220 268" aria-hidden="true" fill="currentColor"><defs><linearGradient id="fade" x2="0" y2="1"><stop offset=".56" stop-color="white"/><stop offset="1" stop-color="white" stop-opacity="0"/></linearGradient><mask id="mist"><rect width="220" height="268" fill="url(#fade)"/></mask></defs><g mask="url(#mist)">${art}<path d="M55 65q4 0 6 3q1-4 6-5m4-10q4 0 6 3q2-4 6-4m5 12q3 0 5 2q1-3 4-3" stroke="currentColor" stroke-width="1.3" opacity=".48" fill="none"/></g></svg></div>`
}
function nav(){
 const links=[['home','layout-grid',t('总览','Overview')],['records','notebook-text',t('健康记录','Records')],['review','files',t('体检档案','Lab reports')],['todo','list-checks',t('待办','Tasks')]]
 return `<nav class="nav">${links.map(([id,icon,txt])=>btn('go:'+id,icon,`<span class="wide">${txt}</span>`+(id==='todo'&&!single?`<span class="count">${checked.size===4?1:2}</span>`:''),page===id?'active':'',`aria-label="${txt}" title="${txt}"${page===id?' aria-current="page"':''}`)).join('')}</nav>`
}
const settings=()=>btn('settings','settings-2',`<span class="wide">${t('偏好设置','Preferences')}</span>`,'setting',`aria-label="${t('偏好设置','Preferences')}" title="${t('偏好设置','Preferences')}"`)
function sidebar(){return `<aside><div class="brand">${brand}<span class="wide">HealthDesk</span></div>${nav()}${landscape()}${settings()}<div class="who"><span class="avatar">${t('林','L')}</span><div class="wide"><b>${t('林知远','Lin Zhiyuan')}</b><small>${t('合成数据','Sample data')}</small></div>${ic('theme',dark()?'sun':'moon',t('切换主题','Toggle theme'),'wide')}</div></aside>`}

function header(){
 const title={home:t('健康总览','Overview'),review:t('体检核对','Lab review'),records:t('健康记录','Records'),todo:t('待办','Tasks')}[page]
 const date=`<div class="date">${btn('date','calendar-days',stamp(offset)+svg('chevron-down',14),'','aria-expanded="false" aria-haspopup="dialog"')}${offset?btn('today','',t('今天','Today'),'link'):''}</div>`
 return `<header class="spread"><div class="heading">${ic('menu',narrow.matches?'menu':folded?'panel-left':'panel-left-close',t('切换导航','Toggle navigation'))}<h1>${title}</h1>${page==='home'?date:''}</div>
 ${page==='home'?viewControl():''}
 <div class="tools">${narrow.matches?ic('settings','settings-2',t('偏好设置','Preferences')):''}${page==='home'?btn('import','upload',t('导入','Import'),'outline'):btn('go:home','arrow-left',t('返回总览','Overview'),'outline')}${btn('quick','plus',t('快速记录','Quick entry'),'primary')}</div></header>`
}
function tasks(){
 const count=4-checked.size
 const item=(id,icon,title,sub,style)=>btn(id,'',`<span class="tile ${style}">${svg(icon,22)}</span><span><b>${title}</b><small>${sub}</small></span>${svg('chevron-right',18)}`,'task')
 return single?'':`<section class="card tasks">${item('go:review','file-search',count?t('体检报告待核对','Review lab report'):t('体检报告已核对','Report reviewed'),when(-2)+t(' 年度体检 · ',' annual exam · ')+count+t(' 项待核对',' pending'),count?'wait':'done')}${item('follow','calendar-clock',t('血脂复查','Lipid follow-up'),stamp(5)+t(' · 还有 5 天',' · In 5 days'),'done')}</section>`
}
function trendPanel(){
 const r=lastRow(chosen),lab=chosen===4
 const dates=lab?segment('years',[[1,t('近一年','1 year')],[0,t('全部','All')]],years):segment('range',[7,30,90].map(d=>[d,d+t(' 天',' days')]),range)
 return `<section class="card hero ${full?'full':''}">
 <div class="spread"><div class="row"><h2>${names()[chosen]}${lab&&seriesFor(chosen).length===1?`<span class="live-info">${t('仅 1 次采样','One sample')}</span>`:t('趋势',' trend')}</h2></div>
 <div class="row">${dates}${ic('full',full?'minimize-2':'maximize-2',full?t('还原','Restore'):t('展开图表','Expand chart'))}</div></div>
 <div class="spread reading"><div class="data"><span class="value">${val(r)}</span><span class="small">${desc(r)}</span></div>
 ${chosen===0?`<div class="legend"><span class="row"><i></i>${t('收缩压','Systolic')}</span><span class="row"><i class="second"></i>${t('舒张压','Diastolic')}</span></div>`:lab?`<small>${t('按采样日期','By collection date')}</small>`:''}</div>
 <div id="plot" tabindex="0" role="group" aria-label="${t('左右键查看读数，回车打开记录','Arrow keys to read, Enter for details')}"></div><div id="announce" class="sr" aria-live="polite"></div>
 </section>`
}
function home(){
 if(overview==='body'&&!full)return bodyMap()
 return trendPanel()+(full?'':`<div class="spread section-line"><h2>${t('关注指标','My metrics')}</h2><div class="row">${btn('custom','sliders-horizontal',t('自定义','Customize'))}</div></div>
 <section class="metrics ${cards.length>4?'more':''}" style="--cols:${cards.length}">${cards.map(i=>{
 const latest=lastRow(i)
 return btn('pick:'+i,'',`<div class="metric-top"><span class="row"><span class="tile">${svg(marks[i])}</span>${names()[i]}</span>${spark(i)}</div><div class="num">${val(latest)}</div><small>${desc(latest)}</small>`,'card metric',`style="--accent:var(--${tones[i]})" aria-pressed="${chosen===i}"`)
 }).join('')}</section>${activity()}`)
}
const css=k=>getComputedStyle(document.documentElement).getPropertyValue('--'+k).trim()
function draw(){
 const elem=$('#plot'),lab=chosen===4,rows=seriesFor(chosen),valid=rows.map((r,j)=>r?j:-1).filter(j=>j>=0)
 if(!valid.length){elem.innerHTML=`<div class="empty">${t('所选时段没有可比记录','No comparable readings for this period')}${btn('quick','plus',t('快速记录','Quick entry'),'outline')}</div>`;return}
 chart=echarts.init(elem,null,{renderer:'svg'})
 const vals=rows.filter(Boolean).flatMap(r=>r.v.map(Number)),min=Math.min(...vals),max=Math.max(...vals)
 const step=[20,5,.5,.2,.2,.2][chosen],bounds=[Math.floor((min-step*.4)/step)*step,Math.ceil((max+step*.4)/step)*step]
 if(chosen===0){bounds[0]=Math.min(60,bounds[0]);bounds[1]=Math.max(140,bounds[1])}
 const one=valid.length===1,small=elem.clientWidth<600
 const label=k=>when(lab?rows[k].d:offset-range+1+k)
 const descAt=r=>stamp(r.d)+' '+r.time+' · '+(r.manual?t('手动记录','Manual'):source(chosen))
 const accent=css('main'),blue=css('blue'),text=css('muted'),card=css('card')
 const grid={left:42,right:lab||small?36:62,top:16,bottom:34}
 const opts={
 animation:false,grid,textStyle:{fontFamily:'Segoe UI, Microsoft YaHei UI, sans-serif',color:text},
 xAxis:lab?{type:'time',min:today+(rows[0].d-(one?5:22))*day,max:today+(rows.at(-1).d+(one?5:22))*day,axisLabel:{show:false},axisTick:{show:false},axisLine:{show:false},splitLine:{show:false}}:
 {type:'category',boundaryGap:false,data:rows.map((r,k)=>k),axisTick:{show:false},axisLine:{show:false},axisLabel:{color:text,fontSize:12,margin:14,interval:(k)=>k===rows.length-1||k<rows.length-(small&&range!==7?4:2)&&k%(range===7?(small?2:1):range===30?(small?7:5):small?21:15)==0,formatter:(_,k)=>label(k),hideOverlap:true}},
 yAxis:{type:'value',min:+bounds[0].toFixed(2),max:+bounds[1].toFixed(2),interval:(bounds[1]-bounds[0])/step>7?undefined:step,splitNumber:4,axisLabel:{color:text,margin:14,formatter:v=>number(+v.toFixed(3)),hideOverlap:true},splitLine:{lineStyle:{type:'dashed',color:css('edge')}}},
 tooltip:{trigger:'axis',confine:true,renderMode:'html',borderWidth:1,borderColor:css('edge'),backgroundColor:card,textStyle:{color:css('ink'),fontSize:13},transitionDuration:0,axisPointer:{type:'line',lineStyle:{color:accent,type:'dashed'}},formatter:p=>{
 const k=p[0]?.dataIndex,r=rows[k]
 return r?`<b>${descAt(r)}</b><div>${names()[chosen]}　${r.v.map(number).join(' / ')} ${units[chosen]}</div>`:t('未测量','No measurement')
 }},
 series:(chosen===0?[0,1]:[0]).map(j=>{
 const color=j?blue:accent
 return {type:lab?'scatter':'line',name:chosen?names()[chosen]:j?t('舒张压','Diastolic'):t('收缩压','Systolic'),connectNulls:false,smooth:false,showAllSymbol:true,clip:false,
 symbol:j?'roundRect':'circle',symbolSize:lab?14:range===90?4:range===7?9:6.5,
 itemStyle:{color:lab?color:card,borderColor:color,borderWidth:lab?1:2,opacity:1},
 lineStyle:{width:j?2.3:2.7,type:j?[6,4]:'solid',color,join:'round'},
 areaStyle:lab?undefined:{color:new echarts.graphic.LinearGradient(0,0,0,1,[{offset:0,color:color+'32'},{offset:1,color:color+'01'}])},
 endLabel:{show:!small&&!lab&&!!rows.at(-1),formatter:()=>rows.at(-1)?number(rows.at(-1).v[j]):'',fontSize:13,fontWeight:600,color,backgroundColor:card,padding:[3,4],distance:10},
 label:lab?{show:true,position:'top',distance:10,color:accent,fontSize:14,fontWeight:600,formatter:p=>number(rows[p.dataIndex].v[0])}:undefined,
 data:rows.map(r=>r?lab?[today+r.d*day,+r.v[0]]:+r.v[j]:null)}
 })
 }
 if(lab)opts.grid.top=42
 chart.setOption(opts)
 function dates(){
 if(!lab)return
 const graphics=[],w=chart.getWidth()
 rows.forEach((r,i)=>{const x=chart.convertToPixel({xAxisIndex:0},today+r.d*day)
 graphics.push({id:'date'+i,type:'text',x:Math.max(53,Math.min(w-54,x)),y:chart.getHeight()-15,style:{text:stamp(r.d),align:'center',fill:text,font:'12px Segoe UI, Microsoft YaHei UI'}})})
 chart.setOption({graphic:graphics})}
 dates()
 chart.on('click',p=>{if(rows[p.dataIndex])detail(rows[p.dataIndex])})
 let idx=valid.length-1
 function focus(){const k=valid[idx],r=rows[k];chart.dispatchAction({type:'showTip',seriesIndex:0,dataIndex:k});$('#announce').textContent=descAt(r)+' '+r.v.join('/')+' '+units[chosen]}
 elem.onfocus=()=>{if(elem.matches(':focus-visible'))focus()}
 elem.onblur=()=>chart?.dispatchAction({type:'hideTip'})
 elem.onkeydown=e=>{if(['ArrowLeft','ArrowRight','Enter'].includes(e.key)){e.preventDefault();if(e.key==='Enter')return detail(rows[valid[idx]]);idx=Math.min(valid.length-1,Math.max(0,idx+(e.key==='ArrowLeft'?-1:1)));focus()}}
 chart.redraw=dates
}

function report(){
 return `<div class="tabs">${segment('tab',[['source',t('原文','Original')],['review',t('核对','Review')]],tab)}</div>
 <div class="review"><section class="viewer ${tab==='review'?'hidden':''}"><div class="spread vbar"><b class="row">${svg('file-text')}${t('报告原件','Original')}　1 / 1</b>
 <div class="row">${ic('minus','zoom-out',t('缩小','Zoom out'))}${Math.round(zoom*100)}%${ic('plus','zoom-in',t('放大','Zoom in'))}</div></div>
 <article class="sheet" lang="zh-CN" style="zoom:${zoom}"><h2>青岚体检中心</h2><p>生化检验报告单</p>
 <div class="paper-info">姓名　林知远　　　标本　血清<br>采样日期　2026-12-16　　　项目　血脂四项</div>
 <table><thead><tr><th>检验项目</th><th>结果</th><th>单位</th><th>上次</th></tr></thead><tbody>${labs().map((v,i)=>`<tr class="${i===selected?'marked':''}"><td>${origin[i]}</td><td><b>${v[1]}</b></td><td>${v[2]}</td><td>${['4.51','1.21','1.40','2.48'][i]}</td></tr>`).join('')}</tbody></table>
 <div>报告日期　2026-12-16</div><div style="margin-top:22px;text-align:center;font-size:12px">合成样本　·　仅供界面设计预览</div></article></section>
 <section class="card audit ${tab==='source'?'hidden':''}"><div class="spread"><h2>${t('血脂四项','Lipid panel')}</h2><small>${checked.size} / 4 ${t('已确认','confirmed')}</small></div>
 <small>${stamp(-2)} · ${t('血清 · 原件第 1 页','Serum · Page 1')}</small><progress max="4" value="${checked.size}" aria-label="${t('核对进度','Review progress')}"></progress>
 ${labs().map((v,i)=>btn('row:'+i,'',`<span><b>${v[0]}</b><small>${en?origin[i]+' · P1':'血清 · 第 1 页'}</small></span><span>${number(v[1])} ${v[2]}</span><span class="pill ${checked.has(i)?'done':'wait'}">${checked.has(i)?svg('check',14)+t('已确认','Confirmed'):t('待核对','Pending')}</span>`,'spread lab',`aria-pressed="${i===selected}"`)).join('')}
 <div class="decision spread"><span>${t('本次结果','Selected result')}　<b>${labs()[selected][1]}</b> mmol/L</span>${btn('confirm',checked.has(selected)?'circle-check':'check',checked.has(selected)?t('已确认','Confirmed'):t('确认此项','Confirm row'),'primary',checked.has(selected)?'disabled':'')}</div></section></div>`
}
function history(){
 const rows=seriesFor(chosen).filter(Boolean).reverse()
 return `<div class="stack"><div class="flex wrap">${names().map((name,i)=>btn('pick:'+i,marks[i],name,i===chosen?'primary':'outline')).join('')}</div><section class="card list">${rows.map((r,j)=>btn('detail:'+j,'',`<span>${stamp(r.d)}　${r.time}<br><small>${r.manual?t('手动记录','Manual'):source(chosen)}</small></span><b>${val(r)}</b>${svg('chevron-right')}`,'item')).join('')||`<div class="empty">${t('所选范围暂无记录','No entries in this period')}</div>`}</section></div>`
}
const dark=()=>theme==='dark'||theme==='system'&&pref.matches
function render(restore){
 if(picker&&!picker.entry)closeCalendar(false)
 const pos=window.scrollY,scrolls=['.viewer','.audit'].map(k=>[$(k)?.scrollTop||0,$(k)?.scrollLeft||0])
 chart?.dispose();chart=null
 document.documentElement.lang=locale();document.documentElement.className=dark()?'dark':''
 document.title='HealthDesk · '+t('合成数据预览','Synthetic preview')
 $('#app').className=folded?'fold':''
 $('#app').innerHTML=sidebar()+`<main>${header()}${page==='home'?home():page==='review'?report():page==='records'?history():tasks()||`<div class="card empty">${t('暂无待办','No tasks')}</div>`}</main>`
 if($('#plot'))draw()
 if(restore)$(`[data-a="${restore}"]`)?.focus({preventScroll:true})
 ;['.viewer','.audit'].forEach((k,j)=>$(k)?.scrollTo(scrolls[j][1],scrolls[j][0]))
 window.scrollTo(0,pos)
}
const dlg=$('#overlay')
function modal(key,title,content,foot='',drawer=false){
 if(!dlg.open)focusId=document.activeElement?.dataset.a||document.activeElement?.id||'plot'
 openPanel=key
 dlg.className=drawer?'drawer':''
 dlg.setAttribute('aria-labelledby','dialog-title')
 dlg.innerHTML=`<div class="d-head spread"><h2 id="dialog-title">${title}</h2>${ic('close','x',t('关闭','Close'))}</div><div class="inside stack">${content}</div>${foot?`<div class="d-foot flex">${foot}</div>`:''}`
 if(!dlg.open)dlg.showModal()
}
function closePanel(){
 closeCalendar(false)
 openPanel=''
 if(dlg.open)dlg.close()
 if(focusId)($(`[data-a="${focusId}"]`)||document.getElementById(focusId))?.focus({preventScroll:true})
}
dlg.oncancel=e=>{e.preventDefault();closePanel()}
function notice(s){clearTimeout(noticeTimer);$('#notice').innerHTML=svg('circle-check')+s;noticeTimer=setTimeout(()=>$('#notice').innerHTML='',2200)}
function detail(r){
 if(!r)return
 modal('detail',names()[r.i],`<div class="value">${val(r)}</div><p>${stamp(r.d)}　${r.time} · ${r.manual?t('手动记录','Manual'):source(r.i)}</p>
 <p class="small" id="note"></p>${r.i===4?`<div class="item">${t('原文','Original')}　总胆固醇　${r.v[0]} mmol/L　·　P1</div>`:''}`,r.i===4&&r.d===-2?btn('original','file-text',t('查看原文','View original'),'primary'):btn('close','',t('关闭','Close'),'outline'))
 $('#note').textContent=r.note||''
}
function preferences(){
 modal('settings',t('偏好设置','Preferences'),`<div class="field">${t('外观','Appearance')}<div>${segment('mode',[['system',t('跟随系统','System')],['light',t('暖瓷白','Light')],['dark',t('深海石墨','Dark')]],theme)}</div></div>
 <div class="field">${t('界面语言','Language')}<div>${segment('lang',[['zh','简体中文'],['en','English']],en?'en':'zh')}</div></div>
 <div class="spread"><b>${bodyTitle()}</b>${btn('visibility',bodyVisible?'check':'',bodyVisible?t('已显示','Shown'):t('已隐藏','Hidden'),'outline',`aria-pressed="${bodyVisible}"`)}</div>
 <p class="small">${t('设计预览使用合成数据，记录仅保留在当前页面。','Synthetic design preview. Entries last until reload.')}</p>`,btn('close','check',t('完成','Done'),'primary'))
}
const cancel=()=>btn('close','',t('取消','Cancel'),'outline')
function quick(i=chosen===4?0:chosen){
 const labels=i===0?[t('收缩压','Systolic'),t('舒张压','Diastolic')]:[names()[i]]
 const opts=[0,1,2,3,5].map(k=>`<option value="${k}" ${k===i?'selected':''}>${names()[k]}</option>`).join('')
 modal('quick',t('快速记录','Quick entry'),`<p class="small">${t('仅供设计预览，请使用合成数据。','Design preview. Use synthetic values only.')}</p>
 <label class="field">${t('测量项目','Metric')}<select id="type">${opts}</select></label>
 <div class="${i===0?'pair':'stack'}">${labels.map((s,j)=>`<label class="field">${s} (${units[i]})<input type="number" class="measure" step="any" inputmode="decimal" required placeholder="${['122','76'][j]&&i===0?['122','76'][j]:[0,72,68.2,5.1,0,36.5][i]}" aria-describedby="error"></label>`).join('')}</div>
 <div class="pair"><div class="field"><span id="date-caption">${t('测量日期','Date')}</span><button type="button" id="day" data-a="entryDate" aria-labelledby="date-caption entry-day" aria-haspopup="dialog" aria-expanded="false" value="${offset}">${svg('calendar-days',16)}<span id="entry-day">${stamp(offset)}</span></button></div><label class="field">${t('时间','Time')}<input id="time" type="time" value="08:15" required></label></div>
 <label class="field">${t('备注（可选）','Note (optional)')}<textarea rows="3" maxlength="180" id="memo"></textarea></label>
 <p class="small" id="error" role="alert"></p>`,cancel()+btn('save','check',t('保存记录','Save entry'),'primary'),true)
 $('#type').onchange=e=>{
  const d=+$('#day').value,time=$('#time').value,memo=$('#memo').value
  quick(+e.target.value)
  $('#day').value=d;$('#entry-day').textContent=stamp(d);$('#time').value=time;$('#memo').value=memo
 }
 $('.measure').focus({preventScroll:true})
}
function save(){
 const fields=$$('.measure'),bad=[...fields,$('#time')].find(el=>!el.validity.valid||!el.value)
 if(bad){$('#error').textContent=t('请填写有效的测量值和时间。','Enter valid readings and a time.');bad.focus();return}
 const r={i:+$('#type').value,d:+$('#day').value,v:fields.map(el=>el.value),time:$('#time').value,note:$('#memo').value,manual:true}
 actions.unshift(r);saved.unshift(r);chosen=r.i;offset=r.d;page='home';full=false;editingLinks=false
 if(overview==='body'){
  if(links.some(row=>row.includes(chosen)))matchRegion()
  else {overview='trend';remember('overview','trend')}
 }
 if(!cards.includes(chosen))cards.splice(-1,1,chosen)
 const trigger=$('[data-a="save"]');trigger.disabled=true;trigger.innerHTML=svg('loader-circle',17)+t('保存中…','Saving…')
 render();window.scrollTo(0,0)
 setTimeout(()=>{if(openPanel==='quick')closePanel();revealPlot();showActivity();notice(t('已保存，趋势已更新','Saved. Trend updated.'))},300)
}

function go(dest){
 closePanel();page=dest;full=false;editingLinks=false
 if(page==='home'&&overview==='body')matchRegion()
 render();window.scrollTo(0,0);enterView()
}
function changeTab(dest){
 positions[tab]=window.scrollY;tab=dest;render();window.scrollTo(0,positions[tab])
}
function highlight(){
 const el=$('.marked')
 if(!el)return
 el.classList.add('flash')
 const box=el.getBoundingClientRect(),v=$('.viewer').getBoundingClientRect()
 if(box.top<Math.max(0,v.top)+60||box.bottom>Math.min(innerHeight,v.bottom)||box.right>v.right)$('.viewer').scrollBy({top:box.top-v.top-v.height/2+box.height/2,left:box.left-v.left-v.width/2+box.width/2})
}
function action(a){
 const [k,v]=a.split(':'),n=+v
 switch(k){
 case 'view':return switchView(v)
 case 'selectMetric':case 'zone':case 'chooseZone':case 'mapDetail':case 'mapTrend':case 'editLinks':case 'cancelLinks':case 'storeLinks':case 'visibility':return mapAction(k,n)
 case 'go':return go(v)
 case 'menu':if(narrow.matches)return modal('menu','HealthDesk',nav()+settings()+`<small>${t('合成数据','Sample data')}</small>`);folded=!folded;render(a)
 tween($('main'),{transform:[`translateX(${folded?18:-18}px)`,'translateX(0px)'],opacity:[.7,1]},210)
 tween($('aside'),{opacity:[.45,1]},180);return
 case 'theme':theme=dark()?'light':'dark';remember('theme',theme);render(a);tween($('#app'),{opacity:[.68,1]},180);return
 case 'mode':case 'lang':
 if(k==='mode')theme=v;else en=v==='en'
 remember(k==='mode'?'theme':'lang',v);render();preferences();$(`[data-a="${a}"]`).focus();return
 case 'settings':return preferences()
 case 'close':return closePanel()
 case 'full':full=!full;render(a);enterView();return
 case 'pick':chosen=n;render(a);$('.metric[aria-pressed=true]')?.classList.add('picked');revealPlot();tween($('.metric[aria-pressed=true] .spark'),{opacity:[.2,1]},190);if($('.hero')?.getBoundingClientRect().top<0)window.scrollTo(0,0);return
 case 'range':range=n;return segmentChange(a)
 case 'years':years=n;return segmentChange(a)
 case 'today':offset=0;expanded=false;render('date');revealPlot();return
 case 'date':case 'entryDate':return openCalendar(k==='entryDate')
 case 'day':return chooseDay(n)
 case 'month':return calMove(n)
 case 'event':return showEvent(n)
 case 'more':expanded=!expanded;render(a);tween($('.feed'),{opacity:[.6,1]},175);return
 case 'custom':return modal('custom',t('自定义关注指标','Customize metrics'),`<p class="small" id="hint" role="status">${t('选取 4–6 项显示在总览','Select 4–6 metrics for your overview')}</p><div>${names().map((s,i)=>`<label class="flex item"><input type="checkbox" value="${i}" ${cards.includes(i)?'checked':''}>${svg(marks[i])}${s}</label>`).join('')}</div>`,cancel()+btn('customize','check',t('应用','Apply'),'primary'))
 case 'customize':{
 const ids=$$('dialog input:checked').map(el=>+el.value)
 if(ids.length<4){$('#hint').textContent=t('至少选择 4 项指标后再应用。','Select at least four metrics.');return}
 cards=ids;if(!cards.includes(chosen))chosen=cards[0];closePanel();render('custom');return}
 case 'quick':return quick()
 case 'save':return save()
 case 'detail':return detail(seriesFor(chosen).filter(Boolean).reverse()[n])
 case 'import':return modal('import',t('导入体检报告','Import report'),`<p class="small">${t('设计预览仅使用内置合成报告。','Only a synthetic report is available in this preview.')}</p><div class="item flex">${svg('file-text')}<div><b>年度体检 · 2026.pdf</b><br><small>${stamp(-2)} · ${t('血脂四项','Lipid panel')}</small></div></div>`,cancel()+btn('go:review','file-search',t('开始核对','Review'),'primary'))
 case 'follow':return modal('follow',t('血脂复查','Lipid follow-up'),`<b>${stamp(5)}</b><p>${t('个人复查计划 · 血脂四项','Personal follow-up plan · Lipid panel')}</p>`,btn('go:review','file-text',t('关联报告','Linked report'),'outline'))
 case 'row':selected=n;if(narrow.matches){changeTab('source');$('[data-a="tab:review"]').focus({preventScroll:true})}else render(a);highlight();return
 case 'original':selected=0;tab='source';go('review');highlight();return
 case 'tab':changeTab(v);$(`[data-a="${a}"]`).focus({preventScroll:true});return
 case 'plus':case 'minus':zoom=Math.min(1.6,Math.max(.8,zoom+(k==='plus'?.1:-.1)));break
 case 'confirm':
 if(checked.has(selected))return
 actions.unshift({lab:selected,d:-2})
 checked.add(selected);render('row:'+selected)
 tween($('.lab[aria-pressed=true] .pill'),{opacity:[0,1],transform:['translateX(5px)','translateX(0px)']},145)
 notice(t('已确认','Confirmed')+' · '+labs()[selected][0]);return
 }
 render(a)
}
document.addEventListener('click',e=>{const b=e.target.closest('[data-a]');if(b)action(b.dataset.a)})
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&full&&!dlg.open)action('full')})
pref.addEventListener('change',()=>{if(theme==='system')render()})
mid.addEventListener('change',()=>{folded=mid.matches;render()})
narrow.addEventListener('change',()=>{if(openPanel==='menu')closePanel();render()})
window.addEventListener('resize',()=>{chart?.resize();chart?.redraw()})
loadBodySettings();initOverview()
if(single)checked.add(0)
if(query.get('state')==='confirmed'){selected=1;checked.add(1);actions.push({lab:1,d:-2})}
if(!['home','records','review','todo'].includes(page))page='home'
render()
if(query.get('panel')==='quick')quick()
if(query.get('state')==='calendar')openCalendar(false)

if(query.get('state')==='activity'){
 expanded=true;render();$('.feed').scrollIntoView({block:'center'})
}
