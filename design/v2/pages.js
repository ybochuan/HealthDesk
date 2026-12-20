// All dates belong to the same fictional review session.
let page=0,metricId=0,periodDays=30,zone=2,trash=false,calDay=20,calFilter=0,scene=0,selection=0
const state=people.map(()=>({links:[3,1,0,2,4],visible:[true,true,true,true,true],voids:new Set(),confirmed:false,plan:['23:00','07:00'],extra:{},summary:[true,true,true,true],backup:false,follow:false,closed:false,dose:false}))
const user=()=>state[who]
const palette=['#2b7fff','#fb4778','#00bda4','#ff9b24','#a36bfb']
const titles=()=>[t('健康总览','Overview'),t('健康记录','Records'),t('体检档案','Reports'),t('健康日历','Calendar'),t('睡眠','Sleep'),t('作息','Routine'),t('病程与症状','Illness & symptoms'),t('就诊记录','Visits'),t('用药与反应','Medication & reactions'),t('运动','Exercise'),t('就诊摘要','Visit summary'),t('加密备份','Backup'),t('偏好设置','Preferences'),t('通知中心','Notifications')]
const glyph=['House','ClipboardList','Files','CalendarDays','Moon','Clock','Activity','Stethoscope','Pill','Dumbbell','FileText','DatabaseBackup','Settings','Bell']
const menuItems=()=>titles().slice(0,11).map((l,i)=>[glyph[i],l,'go'+i])
const auxiliary=()=>[11,12].map(i=>`<button data-do="go${i}" class="${page===i?'active':''}" title="${titles()[i]}">${icon(glyph[i])}<span>${titles()[i]}</span></button>`).join('')
const button=(a,l,n='',cls='box')=>`<button data-do="${a}" class="${cls}">${n?icon(n):''}${l}</button>`
const segment=(op,labels,index)=>`<div class="segment">${labels.map((l,i)=>`<button data-do="${op+i}" aria-pressed="${index===i}">${l}</button>`).join('')}</div>`
const card=(title,content,tools='',cls='')=>`<section class="panel ${cls}"><div class="row between"><h2>${title}</h2>${tools}</div>${content}</section>`
const item=(a,n,title,sub='',c=0,on=false)=>`<button class="lineitem" data-do="${a}" aria-pressed="${on}"><span class="badge" style="--c:${palette[c%5]}">${icon(n)}</span><span class="copy">${title}<small>${sub}</small></span>${icon('ChevronRight')}</button>`
const link=(i,sub='')=>item('go'+i,glyph[i],titles()[i],sub,i)
const surface=content=>`<div class="surface">${content}</div>`
const empty=()=>surface(t('暂无记录','No entries'))
const removed=i=>user().voids.has(people[who].rows[i])!==(page===1&&trash)
const archiveButton=i=>page===1?button('archive'+i,trash?t('恢复','Restore'):t('作废','Void'),'','outlineText'):''
const metrics=()=>[t('血压','Blood pressure'),t('心率','Heart rate'),t('血糖','Glucose'),t('体温','Temperature'),t('体重','Weight')]
const regionNames=()=>[t('头部','Head'),t('胸部','Chest'),t('上臂','Upper arm'),t('指尖','Fingertip'),t('全身','Whole body')]
const uom=['mmHg','bpm','mmol/L','°C','kg']
function resetView(){metricId=0;zone=2;scene=selection=calFilter=0;calDay=20;trash=false;periodDays=30}
function go(i){
 page=i;selection=0;trash=false;category=source=0;query=''
 if(i===-1){const z=user().links.indexOf(metricId);if(z>=0)zone=z;metricId=user().links[zone];scene=0}
 render();scrollTo(0,0)
}
function mountPage(){
 const title=titles()[Math.max(page,0)]
 $('h1').textContent=title
 if(page<=0)$('header').children[0].insertAdjacentHTML('afterend',segment('tab',[t('趋势总览','Trends'),t('人体总览','Body map'),t('活动概览','Activity')],-page))
 $('.tools button[data-do=filter]').hidden=![1,-2].includes(page)
 if(page===-2)return
 $('.grid').hidden=true
 $('#records').hidden=page!==1
 $('main').insertAdjacentHTML('afterbegin','')
 $('header').insertAdjacentHTML('afterend','<div id="workspace"></div>')
 paint()
}
function paint(){
 const root=$('#workspace')
 if(!root)return
 const pieces=[]
 function use(id,cls=''){pieces.push([id,cls]);return '<div data-slot="'+id+'"></div>'}
 let html=''
 if(page<=0)html=overview()
 if(page===1){
 html=card(t('记录管理','Manage records'),segment('archiveMode',[t('有效记录','Active'),t('已作废','Voided')+' · '+user().voids.size],+trash),button('import',t('批量导入','Import'),'Files'),'full')
 $('#records').classList.add('under');records()
 }
 if(page===2)html=reportsPage()
 if(page===3)html=calendarPage()
 if(page===4)html=use('sleep')+sleepPage()
 if(page===5)html=routinePage()
 if(page>=6&&page<=8)html=timelineCard()+journalPage()
 if(page===9)html=use('steps')+use('calendar')+use('activity')+exercisePage()
 if(page===10)html=summaryPage()
 if(page===11)html=backupPage()
 if(page===12)html=settingsPage()
 if(page===13)html=use('alerts','span2 inbox')+agenda()
 for(const [id] of pieces)$('.grid').append($('#'+id))
 root.innerHTML='<div class="panes view'+page+'">'+html+'</div>'
 if(page===-1)drawBody()
 for(const [id,cls] of pieces){const node=$('#'+id);node.className=cls;$('#workspace [data-slot="'+id+'"]').replaceWith(node)}
}
function refreshAgenda(){if(page===13||page===0||page===-1)paint()}
function stamp(age){
 const d=new Date(Date.UTC(2026,11,20-age))
 return (d.getUTCMonth()+1)+'/'+d.getUTCDate()
}
function series(k,days,filter=0){
 const rows=[]
 for(let age=days-1;age>=0;age--){
 if([8,19,37,52,74].includes(age))continue
 const kind=k===0?1:k===4?2:0
 const found=people[who].rows.filter(r=>r[1]===kind&&r[0]===20-age)
 if(found.length){
 for(const r of found)if(!user().voids.has(r))rows.push({age,v:r[3].split('/').map(Number),time:r[4],source:r[2]})
 continue
 }
 const z=Math.sin(age*1.37+who)*.53+Math.sin(age*.48+k)*.56+Math.cos(age*3)*.23
 const v=[[Math.round(116+who*4+z*8),Math.round(72+who*3+z*5+Math.cos(age)*2)],[Math.round(71+z*9)],[+(5.2+z*.65).toFixed(1)],[+(36.5+z*.32).toFixed(1)],[+(54.8+who*16.4+z*.8).toFixed(1)]][k]
 rows.push({age,v,time:age%3===1?'19:30':'07:45',source:k===1?2:1})
 }
 return rows.sort((a,b)=>b.age-a.age||a.time.localeCompare(b.time)).filter(r=>!filter||(r.time<'12:00'?1:2)===filter)
}
const reading=r=>r?r.v.join(' / '):'—'
function plot(k,rows,days,mini=false){
 if(!rows.length)return empty()
 const values=rows.flatMap(r=>r.v),spread=Math.max(...values)-Math.min(...values)||1
 const lo=Math.min(...values)-spread*.2,hi=Math.max(...values)+spread*.2
 const x=r=>(days-1-r.age)*100/(days-1),y=v=>(hi-v)*100/(hi-lo)
 let lines='',dots='',labels=''
 if(!mini){
 for(let i=0;i<5;i++){
 lines+=`<path d="M0 ${i*25}H100" stroke="currentColor" opacity=".11" stroke-dasharray="3 4" vector-effect="non-scaling-stroke"/>`
 labels+=`<span class="axis" style="right:102%;top:calc(${25*i}% - 8px)">${(hi-(hi-lo)*i/4).toFixed(k<2?0:1)}</span>`
 }
 for(let i=0;i<=4;i++)labels+=`<span class="axis" style="left:${i*25}%;top:calc(100% + 8px);transform:translateX(-50%)">${stamp(Math.round((days-1)*(1-i/4)))}</span>`
 }
 rows[0].v.forEach((_,j)=>{
 const c=j?'#00c8b4':palette[k]
 let path=''
 rows.forEach((r,i)=>{
 const prev=rows[i-1],v=r.v[j]
 path+=(prev&&prev.age-r.age===1?'L':'M')+x(r)+' '+y(v)+' '
 if(!mini)dots+=`<button class="point" style="left:${x(r)}%;top:${y(v)}%;--c:${c}" data-do="point${i}" aria-label="${stamp(r.age)} ${r.time} · ${reading(r)} ${uom[k]}"></button>`
 })
 lines+=`<path class="chartline" d="${path}" pathLength="100" stroke="${c}" stroke-width="${mini?2:2.5}" stroke-linecap="round" stroke-linejoin="round" vector-effect="non-scaling-stroke" fill="none"/>`
 })
 const svg=`<svg viewBox="0 0 100 100" preserveAspectRatio="none">${lines}</svg>`
 return mini?svg:`<div class="chart">${svg+labels+dots}</div>`
}
function readout(r){
 return `<div class="bigval">${reading(r)}<small>${uom[metricId]}</small></div><small>${r?'2026/'+stamp(r.age)+'　'+r.time+' · '+sources()[r.source]:t('暂无读数','No readings')}</small>`
}
function trend(){
 const rows=series(metricId,periodDays,scene)
 return card(metrics()[metricId],surface(`<div class="row between"><div id="readout">${readout(rows.at(-1))}</div>${segment('scene',[t('全天','All'),t('上午','AM'),t('下午','PM')],scene)}</div>${plot(metricId,rows,periodDays)}<div class="row between"><div class="legendrow"><span>${dot(palette[metricId])}${metricId?metrics()[metricId]:t('收缩压','Systolic')}</span>${metricId?'':'<span>'+dot('#00c8b4')+t('舒张压','Diastolic')+'</span>'}</div><small>${rows.length+t(' 次测量',' readings')}</small></div>`),segment('range',[7,30,90].map(n=>n+t(' 天','d')),[7,30,90].indexOf(periodDays)),page===0?'span2':'')
}
function agenda(){
 return card(t('今日安排','Today'),[item('task','Pill',t('晚间用药提醒','Evening reminder'),user().dose?t('已处理','Handled'):'20:00',1),item('follow','CalendarDays',t('复查计划','Follow-up'),user().follow?t('已完成','Completed'):'12/24 · 09:00',3),link(5,'22:30 · '+t('睡前提醒','Bedtime')),link(2,user().confirmed?t('已核对','Reviewed'):t('1 项待核对','1 pending'))].join(''),button('go3',t('日历','Calendar'),'CalendarDays'))
}
function overview(){
 const m=metrics()
 const tiles=m.map((l,i)=>{
 if(!user().visible[i])return ''
 const rows=series(i,7)
 return `<button class="tile" data-do="metric${i}" aria-pressed="${metricId===i}"><div class="row">${dot(palette[i])}${l}</div><strong>${reading(rows.at(-1))}</strong><small>${uom[i]}</small>${plot(i,rows,7,true)}</button>`
 }).join('')
 const map=page===-1?bodyPanel():'' 
 const top=page===0?trend()+agenda()+card(t('常用指标','Metrics'),'<div class="tilegrid">'+tiles+'</div>',button('custom',t('自定义','Customize'),'SlidersHorizontal'),'full'):
 map+'<div class="stack span2">'+bodyStats()+trend()+card(regionNames()[zone]+' · '+m[metricId],item('original','FileText',t('查看原始记录','Original reading'),reading(series(metricId,periodDays,scene).at(-1))+' '+uom[metricId]),button('tab0',t('打开趋势','Open trend'),'Activity'))+'</div>'
 return top+card(t('最近动态','Recent activity'),link(1,t('日常测量','Daily readings'))+link(7,t('全科门诊','General practice'))+link(6,t('症状时间线','Symptom timeline')))+card(t('近七天','Past week'),link(4,'7 / 7')+link(9,'3 '+t('次运动','sessions'))+link(8,t('用药与提醒','Medication log')))+card(t('检验与复查','Labs & follow-up'),link(2,user().confirmed?'5.1 mmol/L':t('待核对 · 1','1 pending'))+link(10,t('整理就诊资料','Prepare summary'))+link(3,'12/24 · 09:00'))
}
function reportsPage(){
 const ok=user().confirmed,l=t('空腹血糖','Fasting glucose')
 return card(t('报告列表','Reports'),item('select0','FileText',t('年度健康体检','Annual checkup'),'2026/12/17 · PDF',0,!selection)+item('select1','FileText',t('门诊检验单','Lab results'),'2026/09/05 · PDF',2,!!selection),button('import',t('导入','Import'),'Plus'))+
 card(t('报告原文 · 模拟','Sample document'),surface(`<div class="previewpage"><small>HD · 2026 / ${selection?'0905':'1217'}</small><h2>${t('健康检查报告','Health check')}</h2><p>${names()[who]} · ${t('检验科','Laboratory')}</p><h3>${t('生化检查','Chemistry')}</h3><p>${l}　${selection?'5.3':'5.1'} mmol/L</p><p>${t('标本','Specimen')}　${t('静脉血','Venous blood')}</p></div>`), '', 'span2')+
 card(t('候选核对','Review'),field(l,(selection?'5.3':'5.1')+' mmol/L')+field(t('来源','Source'),'PDF · 1')+(selection||ok?surface(t('已确认','Confirmed')):button('confirmLab',t('核对并确认','Confirm value'),'Check','primary')))+
 card(t('已确认检验趋势','Confirmed results'),surface(`<h3>${l} · mmol/L</h3><div style="height:106px;position:relative;margin:12px"><svg width="100%" height="100%" viewBox="0 0 100 100" preserveAspectRatio="none">${ok?'<path d="M12 30 L88 65" stroke="#2b7fff" stroke-width="2" vector-effect="non-scaling-stroke"/>':''}</svg><button style="position:absolute;top:30%;left:12%;transform:translate(-50%,-50%)" class="box" data-do="select1">09/05 · 5.3</button>${ok?'<button style="position:absolute;top:65%;left:88%;transform:translate(-50%,-50%)" class="box" data-do="select0">12/17 · 5.1</button>':''}</div>`),'','span2')
}
function events(d){
 const dayRows=people[who].rows.flatMap((r,i)=>r[0]===d&&!user().voids.has(r)?[[r[4],types()[r[1]]+' · '+r[3]+' '+units[r[1]],'view'+i,1]]:[])
 for(const p of [6,7,8,9])journalData(p).forEach(([date,name],j)=>{if(d===date&&p!==9)dayRows.push([p===6?'15:00':p===7?'10:30':'08:00',name,'event'+(p*100+j),p===7?3:1]);if(d===date&&d===20&&p===9)dayRows.push(['17:00',name,'event'+(p*100+j),2])})
 if(d<=20)dayRows.push(['07:00',titles()[4],'go4',2])
 if([10,15,18].includes(d))dayRows.push(['17:32',titles()[9],'sportDay'+d,2])
 if(d===24)dayRows.push(['09:00',t('复查计划','Follow-up')+(user().follow?' ✓':''),'follow',3])

 if(d===20)dayRows.push(['20:00',t('晚间提醒','Evening reminder')+(user().dose?' ✓':''),'task',3])
 return dayRows.sort().filter(r=>!calFilter||calFilter===r[3])
}
function calendarPage(){
 const cells=Array.from({length:31},(_,i)=>`<button class="calday" data-do="date${i+1}" aria-pressed="${i+1===calDay}">${i+1}<span>${events(i+1).slice(0,4).map(r=>dot(palette[r[3]])).join('')}</span></button>`).join('')
 return card(t('2026 年 12 月','December 2026'),'<div class="monthgrid">'+(en?'Mon Tue Wed Thu Fri Sat Sun'.split(' '):[...'一二三四五六日']).map(x=>'<small>'+x+'</small>').join('')+'<div></div>'+cells+'</div>',segment('calendarFilter',[t('全部','All'),t('记录','Logs'),t('生活','Life'),t('日程','Plans')],calFilter),'span2')+card('12 / '+calDay,events(calDay).map(([h,l,a,c])=>item(a,'Clock',l,h,c)).join('')||empty(),button('date20',t('今天','Today')))+card(t('复查安排','Follow-up'),item('follow','CalendarDays',t('门诊复查','Check-up'),user().follow?t('已完成','Completed'):'12/24 · 09:00',3))
}
const nightMinutes=i=>470-25*who-[0,23,-7,62,14,-4,35][i]
function sleepPage(){
 const list=Array.from({length:7},(_,i)=>item('select'+i,'Moon','12/'+(20-i)+' · '+duration(nightMinutes(i)),t('设备导入','Device'),4,i===selection)).join('')
 const m=nightMinutes(selection),d=20-selection,start=1440+435-m
 return card(t('最近七晚','Last seven nights'),'<div class="miniList">'+list+'</div>',button('import',t('导入睡眠','Import'),'Plus'))+
 card('12/'+d+' · '+t('睡眠详情','Night details'),surface('<div class="bigval">'+duration(m)+'</div><div class="row" style="margin:18px 0;gap:3px">'+[m-205,115,90].map((n,i)=>`<div style="height:26px;border-radius:6px;flex:${n};background:${sleepColors[i]}"></div>`).join('')+'</div>')+field(t('入睡','Asleep'),String(Math.floor(start/60)%24).padStart(2,'0')+':'+String(start%60).padStart(2,'0'))+field(t('醒来','Awake'),'07:15')+link(5,t('对照作息计划','Compare schedule')))+card(t('来源管理','Sources'),item('switchSource0','Moon',t('设备记录','Device'),user().manual?t('设为主记录','Use as primary'):t('主记录','Primary'),4,!user().manual)+item('switchSource1','Clock',t('手动记录','Manual'),user().manual?t('主记录','Primary'):t('设为主记录','Use as primary'),0,user().manual))
}
function routinePage(){
 const [bed,wake]=user().plan
 const mins=s=>+s.slice(0,2)*60+ +s.slice(3)
 const bars=Array.from({length:7},(_,i)=>{
 const m=nightMinutes(6-i),delta=((435-m-mins(bed)+2160)%1440)-720
 const match=Math.abs(delta)<=30&&Math.abs(435-mins(wake))<=30
 return `<button class="lineitem" data-do="night${6-i}"><small>12/${14+i}</small><span style="flex:1;background:var(--track);height:18px;border-radius:8px"><div style="height:100%;width:${m/7}%;margin-left:${(570-m)/7}%;background:${match?'#00c9ae':'#c27aff'};border-radius:8px"></div></span>${duration(m)}</button>`
 }).join('')
 return card(t('作息计划','Schedule'),field(t('入睡','Bedtime'),bed)+field(t('起床','Wake'),wake)+field(t('允许偏差','Tolerance'),'± 30 min')+link(4,t('查看睡眠','Review sleep')),button('plan',t('设置计划','Edit'),'Pencil'))+card(t('七天作息规律','Seven nights'),bars,'<small>'+t('青色 · 计划内　紫色 · 计划外','Teal · in window　Purple · outside')+'</small>','span2')
}
function journalData(p){
 const base={
 6:[[18,t('门诊随访','Follow-up'),t('已关联本次就诊','Linked visit')],[16,t('咽部不适','Sore throat'),t('个人自述 · 下午出现','Self-reported · afternoon')],[15,t('轻微咳嗽','Mild cough'),t('个人自述 · 开始记录','Self-reported · onset')]],
 7:[[18,t('全科门诊','General practice'),t('市立医院 · 复诊','City Hospital · follow-up')],[16,t('呼吸科门诊','Respiratory clinic'),t('社区医院 · 初诊','Community Clinic · first visit')]],
 8:[[19,t('反应记录','Reaction'),t('个人观察 · 困倦','Observation · drowsiness')],[16,t('实际用药','Dose taken'),t('演示药品 A · 1 片','Sample A · 1 tablet')]],
 9:[18,15,10].map(d=>[d,t('户外跑步','Outdoor run'),daily(12,d)[2]+' km · '+daily(12,d)[1]+' min'])
 }
 return [...(user().extra[p]||[]),...base[p]]
}
function journalPage(){
 const list=journalData(page),[date,name,sub]=list[selection]
 const actionName=page===6?t('记录症状','Log symptom'):page===7?t('新增就诊','Add visit'):page===8?t('记录用药','Log dose'):t('新增运动','Log exercise')
 const detail=surface('<small>2026 / 12 / '+date+'</small><h2 style="margin:10px 0">'+name+'</h2><p>'+sub+'</p>')+field(t('档案','Member'),names()[who])+field(t('来源','Source'),page===9&&date!==20?'TCX':t('手动记录','Manual'))
 const tools=page===6?button('finish',user().closed?t('重新开启','Reopen'):t('结束病程','Close episode')):page===7?button('follow',uFollowText()):page===8?button('reaction',t('记录反应','Log reaction')):button('import',t('导入 TCX','Import TCX'))
 return card(titles()[page],list.map(([d,l,s],i)=>item('select'+i,glyph[page],l,'12/'+d+' · '+s,page,selection===i)).join(''),button('newLog',actionName,'Plus'))+
 card(page===6?(user().closed?t('已结束','Closed'):t('进行中','Ongoing')):t('记录详情','Details'),detail+button('eventDay',t('在日历中查看','View day'),'CalendarDays'),tools)+
 card(t('相关资料','Related'),page===9?link(3)+link(5):[6,7,8,2,10].filter(p=>p!==page).map(p=>link(p)).join(''))
}
function exercisePage(){return journalPage()}
function summaryPage(){
 const blocks=[1,7,8,2],u=user()
 return card(t('摘要范围','Include'),blocks.map((p,i)=>`<label class="surface"><input type="checkbox" data-section="${i}" ${u.summary[i]?'checked':''}>${titles()[p]}</label>`).join('')+button('preview',t('预览摘要','Preview'),'FileText','primary'))+
 card(t('就诊摘要','Visit summary'),surface(`<div class="previewpage"><small>HealthDesk · 2026 / 12</small><h2>${names()[who]}</h2>${blocks.map((p,i)=>!u.summary[i]?'':'<h3>'+titles()[p]+'</h3><p>'+(i===0?metrics()[0]+' · '+reading(series(0,30).at(-1))+' mmHg':i===3?(u.confirmed?'12/17 · 5.1 mmol/L':'09/05 · 5.3 mmol/L'):journalData(p).map(([d,l,s])=>'12/'+d+'　'+l+' · '+s).join('<br>'))+'</p>').join('')}</div>`),'','span2')
}
function backupPage(){
 return card(t('备份范围','Contents'),field(t('当前成员','Profile'),names()[who])+field(t('记录','Entries'),people[who].rows.length)+field(t('体检档案','Reports'),2))+
 card(t('加密备份演示','Simulated backup'),surface(t('仅演示流程，不读取文件、不生成备份。','Simulation only. No files are read or written.'))+button('backup',t('模拟创建','Simulate backup'),'DatabaseBackup','primary'))+
 card(t('恢复演示','Restore preview'),user().backup?item('restore','Files','HealthDesk · 2026/12/20',t('模拟恢复到新档案','Simulate restore into new profile')):empty())
}
function settingsPage(){
 return card(t('外观与语言','Appearance'),button('theme',dark?t('切换浅色','Light mode'):t('切换深色','Dark mode'),'Sun')+button('lang',t('English','简体中文'),'Languages'))+
 card(t('总览偏好','Overview'),button('custom',t('常用指标','Metrics'),'SlidersHorizontal')+button('mapping',t('人体关联','Body links'),'Activity'))+
 card(t('家庭档案','Family'),item('people','Users',names()[who],t('切换成员','Switch profile'))+link(11))
}
function readPoint(i){
 const rows=series(metricId,periodDays,scene),r=rows[i]||rows.at(-1)
 if(!r)return popup(metrics()[metricId],empty())
 popup(metrics()[metricId],readout(r)+field(t('来源','Source'),sources()[r.source])+rows.filter(x=>x.age===r.age&&x!==r).map(x=>field(x.time,reading(x)+' '+uom[metricId])).join(''))
}
function preferences(map){
 const u=user()
 popup(map?t('部位关联','Region links'):t('常用指标','Metrics'),(map?regionNames().map((l,i)=>'<label>'+l+select('link'+i,metrics(),u.links[i])+'</label>'):metrics().map((l,i)=>`<label class="row"><input type="checkbox" style="width:18px" ${u.visible[i]?'checked':''}>${l}</label>`)).join('')+button(map?'saveLinks':'saveTiles',t('保存','Save'),'Check','primary'))
}
function logDialog(reaction){
 const values=page===6?[t('咽部不适','Sore throat'),t('咳嗽','Cough')]:page===7?[t('全科门诊','General practice'),t('呼吸科门诊','Respiratory clinic')]:page===8?(reaction?[t('困倦','Drowsy'),t('头晕','Dizzy')]:[t('演示药品 A · 1 片','Sample A · 1 tablet'),t('演示药品 B · 1 片','Sample B · 1 tablet')]):[t('户外跑步','Outdoor run'),t('步行','Walking')]
 const notes=page===6?[t('轻微','Mild'),t('明显','Noticeable')]:page===7?[t('初诊','First visit'),t('复诊','Follow-up')]:page===8?['08:00','20:00']:['30 min · 3 km','45 min · 4 km']
 popup(titles()[page],'<small>'+t('合成演示 · 12 月 20 日','Sample · Dec 20')+'</small>'+select('logValue',values,0)+select('logNote',notes,0)+button(reaction?'saveReaction':'saveLog',t('保存记录','Save'),'Check','primary'))
}
function pageAction(op,i,a){
 const u=user()
 switch(op){
 case 'go':go(i);break
 case 'tab':go(-i);break
 case 'metric':metricId=i;scene=0;paint();break
 case 'bodyMetric':metricId=i;scene=0;if(u.links.includes(i))zone=u.links.indexOf(i);else{go(0);break}paint();break
 case 'annotate':measuring=i===0;paint();break
 case 'sizes':editDimensions();break
 case 'rotate':turnTo(i);break
 case 'zone':zone=i;metricId=u.links[i];scene=0;paint();break
 case 'range':periodDays=[7,30,90][i];paint();break
 case 'scene':scene=i;paint();break
 case 'point':readPoint(i);break
 case 'original':readPoint();break
 case 'custom':preferences(false);break
 case 'mapping':preferences(true);break
 case 'saveLinks':u.links=regionNames().map((_,j)=>+$('#link'+j).value);if(page===-1)metricId=u.links[zone];paint();break
 case 'saveTiles':u.visible=Array.from(modal.querySelectorAll('input'),e=>e.checked);if(!u.visible.some(Boolean))u.visible[0]=true;if(page===0&&!u.visible[metricId])metricId=u.visible.indexOf(true);paint();break
 case 'archiveMode':trash=!!i;paint();break
 case 'archive':popup(trash?t('恢复记录','Restore record'):t('作废记录','Void record'),'<p>'+people[who].rows[i][3]+'</p>'+button('changeRow'+i,t('确认','Confirm'),'Check','primary'));break
 case 'changeRow':u.voids[trash?'delete':'add'](people[who].rows[i]);paint();break
 case 'confirmLab':popup(t('核对原文','Verify result'),field(t('空腹血糖','Fasting glucose'),'5.1 mmol/L')+button('verified',t('确认加入趋势','Add to trend'),'Check','primary'));break
 case 'verified':u.confirmed=true;paint();break
 case 'select':selection=i;paint();break
 case 'calendarFilter':calFilter=i;paint();break
 case 'date':calDay=i;paint();break
 case 'event':go(Math.floor(i/100));selection=i%100;paint();break
 case 'eventDay':calDay=journalData(page)[selection][0];calFilter=0;go(3);break
 case 'sportDay':month=12;day=i;go(9);break
 case 'night':go(4);selection=i;paint();break
 case 'switchSource':u.manual=!!i;paint();break
 case 'plan':popup(t('设置计划','Set schedule'),'<form id="plan">'+u.plan.map((v,j)=>`<label>${j?t('起床','Wake'):t('入睡','Bedtime')}<input required type="time" value="${v}"></label>`).join('')+'<button class="primary">'+t('保存','Save')+'</button></form>')
 $('#plan').onsubmit=e=>{e.preventDefault();u.plan=Array.from($('#plan').elements).slice(0,2).map(el=>el.value);modal.close();paint()};break
 case 'finish':u.closed=!u.closed;paint();break
 case 'task':case 'follow':{
 const k=op==='task'?'dose':'follow'
 popup(k==='dose'?t('晚间提醒','Evening reminder'):t('复查安排','Follow-up'),field(t('时间','Time'),k==='dose'?'12/20 20:00':'12/24 09:00')+button(k==='dose'?'toggleDose':'toggleFollow',u[k]?t('撤销完成','Undo'):t('标记完成','Complete'),'Check','primary'));break}
 case 'toggleDose':u.dose=!u.dose;paint();break
 case 'toggleFollow':u.follow=!u.follow;paint();break
 case 'newLog':case 'reaction':logDialog(op==='reaction');break
 case 'saveLog':case 'saveReaction':{
 const text=id=>$(id).selectedOptions[0].textContent
 ;(u.extra[page]??=[]).unshift([20,(op==='saveReaction'?t('反应 · ','Reaction · '):'')+text('#logValue'),text('#logNote')])
 selection=0;if(page===6)u.closed=false;paint();break}
 case 'preview':popup(t('摘要预览','Preview'),$('.previewpage').outerHTML);break
 case 'backup':u.backup=true;paint();break
 case 'restore':popup(t('模拟恢复','Restore simulation'),surface(t('演示校验通过。恢复目标为新档案，原档案不变。未写入文件。','Sample verified. Target is a new profile. Nothing written.')));break
 case 'import':popup(t('模拟导入预览','Sample import'),field(t('来源','Source'),['','CSV','PDF','','CSV','','','','','TCX'][page])+field(t('待核对','Pending'),1)+surface(t('演示样本，不读取本机文件。','Sample preview only. No files are read.'))+button('close',t('返回','Back')));break
 default:return false
 }
 return true
}
document.addEventListener('change',e=>{if(e.target.hasAttribute('data-section')){user().summary[e.target.dataset.section]=e.target.checked;paint()}})
for(const event of ['mouseover','focusin','mouseout','focusout']){
 document.addEventListener(event,e=>{
 const el=e.target.closest('.point')
 if(!el||!$('#readout'))return
 const rows=series(metricId,periodDays,scene)
 $('#readout').innerHTML=readout(event.endsWith('out')?rows.at(-1):rows[+el.dataset.do.slice(5)])
 })
}


function timelineCard(){
 const rows=journalData(page)
 const title=page===6?t('病程时间线','Episode timeline'):page===7?t('就诊时间线','Visit timeline'):t('用药与观察','Doses & observations')
 const stages=rows.map(([d,l,s],i)=>`<button class="stage" data-do="select${i}" aria-pressed="${i===selection}"><small>12 / ${d}</small><i style="--c:${palette[(i+page)%5]}"></i><span>${l}</span><small>${s}</small></button>`).join('')
 return card(title,'<div class="timeline">'+stages+'</div>',page===8?button('task',t('晚间提醒','Evening reminder'),'Bell'):button('go3',t('健康日历','Calendar'),'CalendarDays'),'full')
}

function uFollowText(){return user().follow?t('复查已完成','Completed'):t('复查安排','Follow-up')}


