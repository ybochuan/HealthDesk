// Standalone synthetic review data. Nothing is persisted.
const $=s=>document.querySelector(s), shell=$('#shell'), modal=$('#modal')
let en=false,dark=false,who=0,day=10,month=12,week=[0,0,0],category=0,source=0,query='',desc=true
const t=(cn,us)=>en?us:cn
const icon=n=>`<svg class="i" aria-hidden="true"><use href="#${n}"/></svg>`
const btn=(n,title,action,cls='box square')=>`<button class="${cls}" aria-label="${title}" title="${title}" data-do="${action}">${icon(n)}</button>`
const dot=c=>`<i class="dot" style="--c:${c}"></i>`
const names=()=>[t('林知夏','Xia Lin'),t('陈远','Yuan Chen')]
const colors=['#fb64b6','#9ae600','#00bcff'], sleepColors=['#c27aff','#fb64b6','#3392ff']
const types=()=>[t('全部类型','All types'),t('血压','Blood pressure'),t('体重','Weight'),t('运动','Exercise'),t('睡眠','Sleep'),t('体检报告','Reports'),t('用药','Medication')]
const sources=()=>[t('全部来源','All sources'),t('手动记录','Manual'),t('设备导入','Device'),t('报告导入','Report')]
const units=['','mmHg','kg','km','min','','']
const people=[0,1].map(i=>({done:new Set(),rows:[
 [20,1,1,i?'119/77':'116/72','08:30'],[20,2,1,i?'71.2':'54.8','08:10'],[20,4,2,i?'445':'470','07:15'],
 [10,3,2,i?'4.1':'5.2','17:32'],[17,5,3,'PDF','10:20'],[16,6,1,'✓','08:00'],[15,1,1,i?'121/75':'114/74','07:41']
]}))
function render(){
 document.documentElement.lang=en?'en':'zh-CN'
 document.body.classList.toggle('dark',dark)
 const name=names()[who]
 const nav=menuItems()
 shell.innerHTML=sprite+`<div class="veil" data-do="menu"></div><aside>
 <button class="brand" data-do="home"><img class="mini" src="brand-heart.svg" alt="HealthDesk"><img class="wide" src="brand-lockup${dark?'-dark':''}.svg" alt="HealthDesk"></button>
 <div class="row account"><button class="person" data-do="people" aria-label="${name}"><span>${name}</span>${icon('ChevronsUpDown')}</button>${btn('PanelLeft',t('切换侧栏','Toggle sidebar'),'menu','square')}</div>
 <button class="search" aria-label="${t('快速搜索','Search')}" data-do="search">${icon('Search')}<span>${t('快速搜索','Quick search')}</span><kbd>Ctrl K</kbd></button>
 <nav>${nav.map(([n,l,a],i)=>`<button title="${l}" aria-label="${l}" data-do="${a}" class="${(i===page||(i===0&&page<0))?'active':''}">${icon(n)}<span>${l}</span></button>`).join('')}</nav>
 <div class="push"></div>${auxiliary()}
 <button data-do="theme" title="${t('切换主题','Theme')}">${icon(dark?'Sun':'Moon')}<span>${dark?t('浅色模式','Light mode'):t('深色模式','Dark mode')}</span></button>
 <button data-do="lang" title="中文 / English">${icon('Languages')}<span>${t('English','简体中文')}</span></button>
 <button class="foot" data-do="people" aria-label="HealthDesk"><img width="24" src="brand-heart.svg" alt=""><span>${t('家庭档案','Family profiles')}<br><small>${t('交互原型 · 合成数据','Prototype · Sample data')}</small></span></button>
 </aside><main>
 <header><div class="row">${btn('Menu',t('菜单','Menu'),'menu','mobile box square')}<h1>${t('健康总览','Overview')}</h1></div>
 <div class="tools"><button class="box square" data-do="alerts" aria-label="${t('通知','Notifications')}">${icon('Bell')}<em id="count"></em></button>
 <button class="box" data-do="filter" aria-label="${t('筛选','Filter')}">${icon('SlidersHorizontal')}<span>${t('筛选','Filter')}</span></button>
 <button class="primary" data-do="add" aria-label="${t('新增记录','Add record')}">${icon('Plus')}<span>${t('新增记录','Add record')}</span></button></div></header>
 <div class="grid">${['profile','steps','sleep','calendar','activity','alerts'].map(id=>`<article id="${id}"></article>`).join('')}</div>
 <section class="records" id="records"></section></main>`
 const data=[['Cake',t('出生日期','Birth date'),who?'1989-04-08':'1995-07-28'],['CircleUserRound',t('性别','Sex'),dimensions[who].male?t('男','Male'):t('女','Female')],['Droplet',t('血型','Blood type'),who?'O Rh+':'A Rh+'],['Ruler',t('身高','Height'),dimensions[who].height+' cm']]
 $('#profile').innerHTML=`<button class="identity" data-do="people" title="${t('切换成员','Switch profile')}"><h2>${name}</h2>${icon('ChevronsUpDown')}</button><div class="fields">${data.map(([n,l,v])=>field(icon(n)+l,v)).join('')}</div>`
 steps();sleep();calendar();activity();alerts();records();mountPage()
}
function field(label,value){return `<div class="row between field"><span class="row">${label}</span>${value}</div>`}
function period(i){
 const d=20-week[i]*7
 return `<div class="period"><button data-do="prev${i}" aria-label="${t('上一期','Previous')}" ${(i===3?month===10:week[i]===2)?'disabled':''}>${icon('ChevronLeft')}</button>${i===3?t(month+'月',['Oct','Nov','Dec'][month-10]):'12/'+(d-6)+' – 12/'+d}<button data-do="next${i}" aria-label="${t('下一期','Next')}" ${(i===3?month===12:!week[i])?'disabled':''}>${icon('ChevronRight')}</button></div>`
}
const metric=(title,num,unit='')=>`<h3>${title}</h3><div class="metric">${num}<small>${unit}</small></div>`
const head=(i,...args)=>`<div class="head"><div>${metric(...args)}</div>${period(i)}</div>`
function daily(m,d){
 const seed=d+who*5+m*3
 if(m===12&&d===10)return who?[699,74,4.1]:[816,101,5.2]
 return [220+seed*157%740,15+seed*41%101,(seed*37%85+6)/10]
}
function steps(){
 const vals=[6200,2400,2100,6900,7800,5800,3600].map((v,i)=>v+(week[0]||who?((i+3)*(week[0]+who)*713%4000)-1600:0))
 const total=vals.reduce((a,b)=>a+b,0).toLocaleString('en-US')
 const labels=en?'Mon Tue Wed Thu Fri Sat Sun'.split(' '):[...'一二三四五六日'].map(x=>'周'+x)
 $('#steps').innerHTML=head(0,t('步数','Steps'),total,t('总步数','total'))+`<div class="bars">${vals.map((v,i)=>`<button class="bar" aria-label="${labels[i]} ${v}"><span class="track"><span class="fill" style="height:${v/Math.max(...vals)*89}%"></span></span><small>${labels[i]}</small></button>`).join('')}</div>`
 const show=i=>$('#steps .head div').innerHTML=i<0?metric(t('步数','Steps'),total,t('总步数','total')):metric(labels[i],vals[i].toLocaleString('en-US'),t('步','steps'))
 document.querySelectorAll('.bar').forEach((b,i)=>{
 b.onmouseenter=b.onfocus=()=>show(i)
 b.onmouseleave=b.onblur=()=>show(-1)
 b.onclick=()=>{month=12;day=14-week[0]*7+i;calendar();activity();show(i)}
 })
}
const duration=m=>Math.floor(m/60)+'h '+m%60+'m'
function arc(r,w,c,p,offset=0){
 return `<circle cx="100" cy="100" r="${r}" stroke="${c}" stroke-width="${w}" fill="none" ${p==null?'opacity=".13"':`class="progress" pathLength="100" stroke-dasharray="100 100" stroke-dashoffset="${100-p}" stroke-linecap="round" transform="rotate(${offset*3.6-90} 100 100)"`}/>`
}
function sleep(){
 const m=470-week[1]*24-who*25, parts=[m-205,115,90],labels=[t('浅睡','Light'),t('深睡','Deep'),t('快速眼动','REM')]
 let start=0
 const segments=parts.map((n,i)=>{let a=arc(85,28,sleepColors[i],n/m*100-7,start+3.5);start+=n/m*100;return a}).join('')
 $('#sleep').innerHTML=head(1,t('睡眠时长','Sleep'),duration(m))+`<div class="donut"><svg width="104" viewBox="0 0 200 200">${arc(85,28,'#aaa')}${segments}</svg><strong>${m}<small> min</small></strong></div><div class="legend">${parts.map((v,i)=>field(dot(sleepColors[i])+labels[i],duration(v))).join('')}</div>`
}
const goals=[1000,150,8]
function rings(values,size){
 return `<svg viewBox="0 0 200 200" width="${size}" height="${size}" aria-hidden="true">${colors.map((c,i)=>arc(89-i*26,19,c)+arc(89-i*26,19,c,values[i]/goals[i]*100)).join('')}</svg>`
}
function calendar(){
 const n=month===11?30:31,limit=month===12?20:n
 const km=Array.from({length:limit},(_,i)=>daily(month,i+1)[2]).reduce((a,b)=>a+b,0)
 $('#calendar').innerHTML=head(3,t('运动日历','Activity calendar'),km.toFixed(1),t('公里','km'))+`<div class="scroll" id="dates"><h2>${t(month+'月',['October','November','December'][month-10])}</h2><div class="days">${Array.from({length:n},(_,i)=>`<button class="day ${i+1===day?'chosen':''}" aria-pressed="${i+1===day}" data-do="day${i+1}" ${i>=limit?'disabled':''}>${i+1}${rings(i>=limit?[0,0,0]:daily(month,i+1),26)}</button>`).join('')}</div></div>`
 const el=$('#dates'),chosen=$('.chosen')
 el.scrollTop=day<=14?0:Math.max(0,chosen.getBoundingClientRect().bottom-el.getBoundingClientRect().bottom+35)
}
function activity(){
 const values=daily(month,day),labels=[t('消耗','Energy'),t('锻炼','Exercise'),t('跑步','Running')]
 const title=t(`2026年${month}月${day}日的活动`,`Activity · ${month}/${day}/2026`)
 const stats=[values[0]+' kcal',duration(values[1]),values[2]+' km']
 if(!$('.rings'))$('#activity').innerHTML=`<h3></h3><div class="stats"></div><button class="rings" data-do="goals" aria-label="${t('查看活动目标','View goals')}">${rings(values,186)}</button>`
 $('#activity h3').textContent=title
 $('.stats').innerHTML=labels.map((l,i)=>`<div class="stat"><span class="row">${dot(colors[i])}${l}</span>${stats[i]}</div>`).join('')
 document.querySelectorAll('.rings .progress').forEach((e,i)=>e.setAttribute('stroke-dashoffset',100-values[i]/goals[i]*100))
}
function reminders(){return [
 ['HeartPulse','#f10040',t('血压记录','Blood pressure'),t('今天 08:30 的测量已保存，可在日常记录中回看。','Your 08:30 reading is ready to review.')],
 ['Pill','#ffb800',t('用药提醒','Medication reminder'),t('按已设置的计划核对晚间用药记录。','Review your scheduled evening log.')],
 ['FileText','#2b7fff',t('体检报告','Health report'),t('年度体检报告已导入，等待核对原文。','Check the imported annual report.')],
 ['Moon','#b477ff',t('作息提醒','Bedtime'),t('你设置的休息时间为 22:30。','Your bedtime is set for 22:30.')],
 ['CalendarDays','#00b89c',t('复查日程','Follow-up'),t('周五上午有一项复查日程。','Review your Friday appointment.')]
]}
function alerts(){
 const done=people[who].done,items=reminders().slice(0,5-week[2])
 const pending=items.filter((_,i)=>!done.has(week[2]*10+i)).length
 $('#count').textContent=5-[...done].filter(x=>x<10).length
 $('#alerts').innerHTML=head(2,t('重要提醒','Reminders'),pending,t('待查看','unread'))+`<div class="scroll">${items.map(([n,c,l,s],i)=>`<button class="notice" data-do="note${i}"><div class="row between"><div class="badge" style="--c:${done.has(week[2]*10+i)?'#999':c}">${icon(done.has(week[2]*10+i)?'Check':n)}</div><time>12/${20-week[2]*7-i}</time></div>${l}<small>${week[2]&&i===0?t('本日的测量记录可回看。','Review this day’s readings.'):s}</small></button>`).join('')}</div>`
}




