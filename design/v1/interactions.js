// Motion is local. Transitions only run after an explicit change.
const quiet=matchMedia('(prefers-reduced-motion: reduce)')
const easing=[.2,.72,.25,1]
function tween(node,frames,ms=190){
 if(!node||quiet.matches)return
 return Motion.animate(node,frames,{duration:ms/1000,ease:easing})
}
function revealPlot(){
 tween($('#plot svg'),{clipPath:['inset(0 100% 0 0)','inset(0 0% 0 0)'],opacity:[.55,1]},215)
 tween($('.reading'),{opacity:[.5,1]},155)
}
function segmentChange(a){
 const button=$(`[data-a="${a}"]`)
 const old=button?.parentNode.querySelector('.on')?.getBoundingClientRect()
 render(a)
 const next=$(`[data-a="${a}"]`)
 if(next&&old&&!quiet.matches){
  const box=next.getBoundingClientRect()
  next.classList.add('moving')
  const thumb=next.appendChild(document.createElement('i'))
  thumb.className='thumb'
  tween(thumb,{transform:[`translateX(${old.x-box.x}px) scaleX(${old.width/box.width})`,'translateX(0px) scaleX(1)']},175)
 }
 revealPlot()
}
function enterView(){
 tween($('main>section,main>.review,main>.stack,main>.tasks'),{opacity:[.42,1],transform:['translateY(6px)','translateY(0px)']},205)
}
function showActivity(){
 const block=$('.feed')
 if(!block)return
 tween(block.querySelector('.event'),{opacity:[.25,1],transform:['translateY(-5px)','translateY(0)']})
}
let expanded=false
const actions=[]
function entries(){
 const data=actions.filter(e=>e.d<=offset)
 if(single&&offset>=-2)data.push({lab:0,d:-2})
 if(!single){
  for(let d=offset;d>=-89&&data.length<9;d--){
   if(d===-2)data.push({report:true,d})
   for(const i of [1,0,3,5,2]){
    const r=record(i,d)
    if(r&&!r.manual)data.push(r)
   }
  }
 }
 return data
}
function activity(){
 const events=entries()
 const rows=events.slice(0,expanded?events.length:3).map((event,k)=>{
  const {i,d,manual,lab,report}=event
  const test=lab!=null
  const mark=test?'file-check-2':report?'file-up':marks[i]
  const accent=test||report?'main':tones[i]
  const name=test?t('已核对 · ','Reviewed · ')+labs()[lab][0]:report?t('已导入年度体检','Exam imported'):names()[i]+(manual?t(' · 手动记录',' · Manual'):'')
  const value=test?labs()[lab].slice(1).join(' '):report?t('血脂四项','Lipid panel'):event.v.map(number).join(' / ')+' '+units[i]
  const time=event.time||''
  return btn('event:'+k,'',`<span class="event-icon" style="--accent:var(--${accent})">${svg(mark,17)}</span><span class="event-name">${name}</span><strong>${value}</strong><time>${short(d)} ${time}</time>${svg('chevron-right',15)}`,'event')
 }).join('')
 const more=events.length>3?btn('more','',(expanded?t('收起','Less'):t('展开','More'))+svg(expanded?'chevron-up':'chevron-down',15),'link',`aria-expanded="${expanded}"`):''
 const feed=`<section class="card feed"><div class="spread"><h3>${t('最近动态','Recent activity')}</h3>${more}</div>${rows||`<p class="small">${t('截至所选日期暂无记录','No entries through this date')}</p>`}</section>`
 return `<div class="lower ${single?'solo':''}">${feed}${tasks()}</div>`
}
function showEvent(index){
 const e=entries()[index]
 if(e.lab!=null||e.report){
  selected=e.lab??0;tab='source';go('review');highlight()
 }else detail(e)
}

// Month selection is shared by the overview and the entry drawer.
// Relative days use the synthetic clock and UTC to avoid local midnight shifts.
let picker=null
const utcDate=d=>new Date(today+d*day)
const relative=(y,m,d)=>(Date.UTC(y,m,d)-today)/day
function monthAt(d,step=0){
 const date=utcDate(d)
 return relative(date.getUTCFullYear(),date.getUTCMonth()+step,1)
}
function calMove(step,keepDay=false){
 const first=monthAt(picker.cursor,step)
 const last=monthAt(first,1)-1
 if(first>0||last< -89)return
 const d=keepDay?Math.min(first+utcDate(picker.cursor).getUTCDate()-1,last):first
 setCursor(d)
}
function setCursor(d){
 const old=monthAt(picker.cursor)
 picker.cursor=Math.max(-89,Math.min(0,d))
 const delta=monthAt(picker.cursor)-old
 if(delta)paintCalendar(Math.sign(delta))
 else{
  const cal=picker.node
  cal.querySelector('[tabindex="0"].day')?.setAttribute('tabindex','-1')
  const button=cal.querySelector(`[data-a="day:${picker.cursor}"]`)
  button.tabIndex=0;button.focus({preventScroll:true})
 }
}
function paintCalendar(dir=0){
 const {node,dayValue,cursor}=picker,first=monthAt(cursor),after=monthAt(cursor,1)
 const start=first-(utcDate(first).getUTCDay()+6)%7
 const week=t(['一','二','三','四','五','六','日'],['Mo','Tu','We','Th','Fr','Sa','Su'])
 const arrow=(dir,disabled)=>btn('month:'+dir,dir<0?'chevron-left':'chevron-right','','ico',`aria-label="${dir<0?t('上个月','Previous month'):t('下个月','Next month')}" ${disabled?'disabled':''}`)
 const cells=Array.from({length:42},(_,k)=>{
  const d=start+k
  const outside=d<first||d>=after,locked=d< -89||d>0
  const sampled=d===-2,recorded=!locked&&record(picker.metric,d)
  const tag=sampled?t('体检采样','Lab sample'):recorded?t('有读数','Reading'):''
  const css=['day',outside?'other':'',d===0?'now':'',sampled?'sample':recorded?'measured':''].join(' ')
  return btn('day:'+d,'',String(utcDate(d).getUTCDate()),css,`tabindex="${d===cursor?0:-1}" aria-label="${stamp(d)} ${tag}" aria-pressed="${d===dayValue}" ${d===0?'aria-current="date"':''} ${locked?'disabled':''}`)
 }).join('')
 node.innerHTML=`<div class="spread month">${arrow(-1,first<=-89)}<b aria-live="polite">${fmt(first,{year:'numeric',month:'long'})}</b>${arrow(1,after>0)}</div>
 <div class="weeks">${week.map(w=>'<span>'+w+'</span>').join('')}</div>
 <div class="days">${cells}</div>
 <div class="spread key"><span class="row"><i></i>${names()[picker.metric]}<i></i>${t('采样','Sample')}</span>${btn('day:0','',t('今天','Today'),'link')}</div>`
 positionCalendar()
 node.querySelector('.day[tabindex="0"]').focus({preventScroll:true})
 if(dir)tween(node.querySelector('.days'),{opacity:[.4,1],transform:[`translateX(${dir*13}px)`,'translateX(0px)']},180)
}
function positionCalendar(){
 if(!picker)return
 const {trigger,node}=picker,rect=trigger.getBoundingClientRect(),h=node.offsetHeight
 const x=Math.max(8,Math.min(rect.left,innerWidth-node.offsetWidth-12))
 const y=rect.bottom+8+h<innerHeight?rect.bottom+8:rect.top>h+12?rect.top-h-8:Math.max(8,(innerHeight-h)/2)
 node.style.left=x+'px';node.style.top=y+'px'
}
function closeCalendar(restore=true){
 if(!picker)return
 const {node,trigger}=picker
 picker=null;trigger.setAttribute('aria-expanded','false')
 node.remove()
 if(restore)trigger.focus({preventScroll:true})
}
function openCalendar(entry){
 if(picker){closeCalendar();return}
 const trigger=$(entry?'#day':'[data-a="date"]')
 const dayValue=entry?Number(trigger.value):offset
 const node=document.createElement('div')
 node.id='month-picker';node.popover='manual'
 node.setAttribute('role','dialog')
 node.setAttribute('aria-label',entry?t('测量日期','Measurement date'):t('查看截至日期','View through'))
 picker={node,trigger,entry,dayValue,cursor:dayValue,metric:entry?+$('#type').value:chosen}
 trigger.setAttribute('aria-expanded','true')
 ;(entry?dlg:document.body).appendChild(node)
 node.showPopover()
 paintCalendar()
 tween(node,{opacity:[0,1],transform:['translateY(-6px) scale(.98)','translateY(0px) scale(1)']},215)
}
function chooseDay(d){
 if(!picker||d< -89||d>0)return
 const {entry,trigger}=picker
 closeCalendar()
 if(entry){
  trigger.value=d;trigger.querySelector('span').textContent=stamp(d)
  tween(trigger,{backgroundColor:[css('tint'),css('card')]},180)
 }else{
  offset=d;expanded=false;render('date');revealPlot();showActivity()
 }
}
document.addEventListener('pointerdown',e=>{
 if(picker&&!picker.node.contains(e.target)&&!picker.trigger.contains(e.target))closeCalendar(false)
},true)
document.addEventListener('keydown',e=>{
 if(!picker)return
 const d=picker.cursor
 const steps={ArrowLeft:-1,ArrowRight:1,ArrowUp:-7,ArrowDown:7}
 if(e.key==='Escape'){closeCalendar()}
 else if(e.key==='Tab'){closeCalendar();return}
 else if(e.key in steps)setCursor(d+steps[e.key])
 else if(e.key==='PageUp'||e.key==='PageDown')calMove(e.key==='PageUp'?-1:1,true)
 else if(e.key==='Home')setCursor(monthAt(d))
 else if(e.key==='End')setCursor(monthAt(d,1)-1)
 else return
 e.preventDefault();e.stopImmediatePropagation()
},true)
window.addEventListener('resize',positionCalendar)
document.addEventListener('scroll',e=>{
 if(picker&&(e.target===document||e.target===dlg))positionCalendar()
},true)
