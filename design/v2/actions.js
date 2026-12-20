const select=(id,items,value)=>`<select id="${id}" aria-label="${items[0]}">${items.map((s,i)=>`<option value="${i}" ${value===i?'selected':''}>${s}</option>`).join('')}</select>`
const filters=()=>select('kind',types(),category)+select('origin',sources(),source)
function records(){
 $('#records').innerHTML=`<div class="row between filters"><div><small>${t('最近记录','Recent records')}</small><div id="total"></div></div><div class="row">${filters()}<input type="search" placeholder="${t('搜索记录','Search records')}" id="q"></div></div><div class="tablewrap"><table></table></div>`
 $('#q').value=query
 $('#q').oninput=e=>{query=e.target.value;table()}
 $('#kind').onchange=e=>{category=+e.target.value;table()}
 $('#origin').onchange=e=>{source=+e.target.value;table()}
 table()
}
function table(){
 const rows=people[who].rows.map((r,i)=>[...r,i]).filter(r=>!removed(r.at(-1))).filter(([d,k,s,v,h])=>(!category||category===k)&&(!source||source===s)&&[types()[k],sources()[s],v,units[k],h,'12/'+d].join(' ').toLowerCase().includes(query.toLowerCase())).sort((a,b)=>(desc?1:-1)*(b[0]-a[0]||b[4].localeCompare(a[4])))
 $('#total').textContent=rows.length+t(' 条记录',' entries')
 $('table').innerHTML=`<thead><tr><th>${t('记录类型','Type')}</th><th>${t('数值','Value')}</th><th>${t('来源','Source')}</th><th><button data-do="sort">${t('记录时间','Date')}${icon(desc?'ArrowDown':'ArrowUp')}</button></th><th>${t('操作','Actions')}</th></tr></thead><tbody>${rows.map(([d,k,s,v,h,i])=>`<tr><td><div class="row">${icon(['','HeartPulse','Ruler','Activity','Moon','FileText','Pill'][k])}${types()[k]}</div></td><td>${v} ${units[k]}</td><td><span class="tag" style="--c:${['','var(--blue)','#029d87','#b260dc'][s]}">${sources()[s]}</span></td><td>2026-12-${d}　${h}</td><td><div class="row">${btn('FileText',t('查看','Details'),'view'+i)}${k<3&&!removed(i)?btn('Pencil',t('编辑','Edit'),'edit'+i):''}${archiveButton(i)}</div></td></tr>`).join('')||`<tr><td colspan="5">${t('没有匹配的记录','No matching records')}</td></tr>`}</tbody>`
}
function popup(title,html){
 modal.innerHTML=`<div class="row between"><h2>${title}</h2>${btn('X',t('关闭','Close'),'close','square')}</div><section>${html}</section>`
 modal.showModal()
}
function jump(id){
 const el=$('#'+id)
 el.scrollIntoView({block:id==='records'?'start':'center',behavior:matchMedia('(prefers-reduced-motion: reduce)').matches?'instant':'smooth'})
 if(!matchMedia('(prefers-reduced-motion: reduce)').matches)el.animate([{boxShadow:'0 0 0 2px #2b7fff'},{boxShadow:'0 0 0 2px transparent'}],{duration:1050})
}
function list(k=0,q='',s=0){if(page!==-2&&page!==1)go(1);category=k;query=q;source=s;records();jump('records')}
function entry(i){
 const rows=people[who].rows,old=rows[i],k=old?.[1]||1
 popup(old?t('编辑记录','Edit record'):t('新增记录','Add record'),`<small>${names()[who]} · ${t('原型演示，请仅使用模拟数值，刷新后重置。','Use sample values only. Reload to reset.')}</small><form>
 <label>${t('记录类型','Type')}<select id="measure" ${old?'disabled':''}><option value="1">${types()[1]} (mmHg)</option><option value="2" ${k===2?'selected':''}>${types()[2]} (kg)</option></select></label>
 <div id="values" class="row"></div><label>${t('时间','Time')}<input type="time" required id="time" value="${old?.[4]||'09:00'}"></label><button class="primary">${t('保存演示记录','Save sample')}</button></form>`)
 const inputs=()=>{const vals=old?.[3].split('/')||[]
 $('#values').innerHTML=(+$('#measure').value===1?[t('收缩压','Systolic'),t('舒张压','Diastolic')]:[types()[2]]).map((l,j)=>`<label>${l}<input type="number" required min="0.1" max="999" step="0.1" value="${vals[j]||''}"></label>`).join('')}
 inputs();$('#measure').onchange=inputs
 $('form').onsubmit=e=>{e.preventDefault()
 const row=[old?.[0]||20,+$('#measure').value,1,Array.from(document.querySelectorAll('#values input'),x=>String(Number(x.value))).join('/'),$('#time').value]
 if(old)rows[i]=row;else rows.unshift(row)
 modal.close();desc=true;trash=false;list()}
}
function action(a){
 const i=Number(a.match(/\d+$/)?.[0]),op=a.replace(/\d+$/,'')
 if(a!=='menu')document.body.classList.remove('open')
 if(modal.open)modal.close()
 if(pageAction(op,i,a))return
 switch(op){
 case 'menu':document.body.classList.toggle(innerWidth<1024?'open':'compact');break
 case 'theme':dark=!dark;render();break
 case 'lang':en=!en;render();break
 case 'home':go(0);break
 case 'people':popup(t('切换家庭成员','Family profiles'),names().map((n,j)=>`<button data-do="person${j}">${n}${j===who?icon('Check'):''}</button>`).join(''));break
 case 'person':resetView();angle=0;who=i;week=[0,0,0];month=12;day=10;query='';category=source=0;render();window.scrollTo(0,0);break
 case 'next':case 'prev':{
 const shift=op==='prev'?1:-1
 if(i===3){month-=shift;day=Math.min(day,month===12?20:30);calendar();activity()}
 else{week[i]+=shift;[steps,sleep,alerts][i]()}
 document.querySelectorAll('.period')[[0,1,3,2][i]].querySelector('[data-do='+op+i+']:not(:disabled)')?.focus({preventScroll:true})
 break}
 case 'day':day=i;$('.chosen').setAttribute('aria-pressed','false');$('.chosen').classList.remove('chosen')
 const current=$('[data-do="day'+day+'"]');current.classList.add('chosen');current.setAttribute('aria-pressed','true');activity();break
 case 'goals':popup(t('每日活动目标','Daily goals'),$('.stats').innerHTML+'<small>'+t('演示目标依次为 1,000 kcal、150 分钟、8 km。','Sample goals · 1,000 kcal / 150 min / 8 km')+'</small>');break
 case 'alerts':week[2]=0;go(13);break
 case 'calendar':jump('calendar');break
 case 'note':{const note=reminders()[i];people[who].done.add(week[2]*10+i)
 popup(note[2],'<p>'+document.querySelectorAll('.notice small')[i].textContent+'</p><button class="primary" data-do="close">'+t('已读','Done')+'</button>');alerts();refreshAgenda();break}
 case 'records':list();break
 case 'type':list(i);break
 case 'search':list();$('#q').focus({preventScroll:true});break
 case 'sort':desc=!desc;table();break
 case 'filter':popup(t('筛选最近记录','Filter records'),filters().replace('kind','f-kind').replace('origin','f-origin')+'<button class="primary" data-do="apply">'+t('应用筛选','Apply')+'</button>');break
 case 'apply':list(+$('#modal #f-kind').value,'',+$('#modal #f-origin').value);break
 case 'add':case 'edit':entry(i);break
 case 'view':{const [d,k,s,v,h]=people[who].rows[i]
 popup(types()[k],`<h2>${v} ${units[k]}</h2><p>${names()[who]} · 2026-12-${d} ${h}</p><small>${sources()[s]} · ${t('合成数据','Sample record')}</small>`);break}
 }
}
document.addEventListener('click',e=>{const el=e.target.closest('[data-do]');if(el&&!el.disabled)action(el.dataset.do)})
document.addEventListener('keydown',e=>{
 if(e.key==='Escape')document.body.classList.remove('open')
 if(e.ctrlKey&&e.key.toLowerCase()==='k'){e.preventDefault();action('search')}
})
render()



