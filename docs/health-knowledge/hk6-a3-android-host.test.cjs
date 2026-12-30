/*
HK6-A3 Android 匿名本地入口与生命周期 — 仅宿主合成候选，非 Android APK/原生实现。
冻结父 a678be9fefdff0080a318252cf82dfbcdbc636b0；A1 blob 98f9f545da36e4d358bf7768156607b75e38f3d7。
真实源静态读回：
 mobile/hk3/.../ReaderActivity.kt 612beab09b5c16da7e5e1f44cc9ca23de23cfe34
 mobile/hk3/.../Catalog.kt c88b4120db9f0a0aa58b0558c060eba28da85bf4
 mobile/hk3/src/main/AndroidManifest.xml e588370ad26157d2417f4b4dd5103bc7ff59d8aa
 mobile/android/.../MainActivity.kt 7ce3eb2690a9f91780f0a38ccfcdb8dad8ad767f
 mobile/android/.../MemberGate.kt 9d0b71bd8bbb5b74486df4b4368c09cd5464a96f
 m6Lab ManualMeasurements.kt 5f1eedeede582542181cb83500ae7be32d8928a3
 m6Lab ManualSleep.kt 795207fa5500a7ad776886a3e9179544b742316e
 m6Lab Motion.kt 21de9cb367ab05aed7e9953da150aceedb660c4f
 未改上述任何文件/manifest/Gradle/权限/成员门禁/API/生产注册。

Android 接线设计（下一步，未实现）：
 1. HK3 现有 ReaderActivity 为独立预览 launcher 且 exported=true；现有 Catalog.loadBook
    从已编译 asset 校验 SHA、schema2、appID 后写临时 cache SQLite，finally 删除；
    sections 仅 pending/synthetic，sources distribution=blocked，ReaderActivity 另有测试
    SharedPreferences receipt 及旧查询。不能把它作为已审批公共知识读取服务或跨 App Intent。
    复用其 Library 的 Material3 列表/详情布局、600dp 与 fontScale 阈值、双语/深浅色、
    IME/BackHandler、安全窗口和内存 remember 模式；分离新的匿名公开只读投影。
    新导航为普通 App 内同一 Activity 内部 Compose 页面，非 Activity intent、deeplink、
    ActivityResult、外部 URI 或公开路由；默认 OFF 无新生产路由，测试注入封闭 fixture。
    HK3 独立预览 APK 保持原状；不给它传成员业务。未来批准包 loader 必须单独审计。
 2. 公共入口候选：普通 App 锁定/首页/设置只显示独立公共入口（未来经批准后）。
    点击只产生 info 或已知 detail，公共路径不读取 MemberGate、MemberStore / Room。
    主动公共搜索仍由 A1 后续实现本地输入/静态术语/96字符/512字节校验；此 A3 不提供
    search，因此不能以业务原文查词，也不声称完成全部 A1 UI。
    Reader 只输出合成 ID 标识或计数，不包含旧 HK3 正文，不调用 V1/更新/网络。
 3. 当前普通业务的已保存详情按静态按钮：Metric.bp/pulse/glucose/temp；体重明确 weight；
    Motion.Sport 的 walk/run/cycle/swim/strength 给 activity-minutes 通用教育，
    other 拒绝；Sleep 手工 span 不是净睡眠；daily_steps 只能已证实为日粒度入口。
    睡眠/步数/运动均是合成待落地，不可声称普通产品该按钮已经存在；不发送运动样本或
    报告/OCR/个人字段。报告、私密、扩展域一律关闭，日常 glucose 不是 fasting-glucose。
 4. 普通页面本地资格只在当前有效 MemberGate 详情/确认页面，由 UI 自己控制。
    MainActivity 已有 gate.pause/leave/focus/top/destroy、ON_RESUME、配置与折叠姿态变化；
    Kotlin 后续须让实际 gate 的 lock/logout/切成员/revoke 与页面离开等回调先清理
    Reader pending/result/回跳引用，再渲染。前台恢复不能恢复之前的资格；回跳仅临时
    原位闭包，资格不符回匿名公共首页，不存成员/页面ID，不用 rememberSaveable/VM/SavedState。
    当前代码模拟布尔资格和独立 pack/view generation，真实租约/Compose 线程串行、
    生命周期并发与快照证明仍待原生测试。外部 intent 不是本候选入口；主线未新注册。
 5. 权限与数据：不新增危险权限/网络/日志/遥测/磁盘查询历史；不读取健康库、成员凭据、
    业务数值或真实资料。测试模型不持久化、不启 Android platform API；请求严格对象字段，
    只用 info/detail。pack 仅合成 approved-test，不接受真实 approved/pending/synthetic，
    不能构成发布/医学/权利签核。旧 HK3 cache/receipt 不在本模型调用链，不宣称已消除。
 6. 真实 native 下一批：先复用 HK3 UI 纯投影组件并隔离候选 source set；JNI/Gradle
    默认注册 diff 零；API36 4K/16K + 折叠/分屏/200%字体/IME/中英深浅色；模拟 lock/
    member ABA/后台/重建/配置/晚到、包同版本 ABA/损坏/撤回；验证非导出本地路径、
    无健康库快照差异与出站，已确认详情点击和真实返回焦点，默认候选不可达。
    未批准包、真实报告/私密内容和真实健康数据不得使用。独立包与桌面仅语义合同对齐。

执行证据：云端 java runtime 存在，无 javac、jshell、kotlinc、Gradle、Android SDK。
只读环境以 Node stdin 执行此合成代码；运行 node docs/health-knowledge/hk6-a3-android-host.test.cjs
第一轮 RED stub 10/12 断言失败 exit1，GREEN 12/12 exit0；
第二轮 RED 稀疏/额外/访问器 pack list 1/13 失败 exit1，GREEN 13/13 exit0。
父 A1 相同 blob stdin 14/14 exit0；未检出全 repo、未重跑历史 Android 套件或远端 CI。
原生/Kotlin/设备/4K/16K/Compose/Room/SQLCipher/真实无网络/权限/DB/升级验收 = 0。
此文件是 decoded plain objects 的宿主模型，不是原始 JSON parser 或安全信任边界，
不证实任意 JS Proxy、真实批准签名、字节级清除、并发 IPC 或 Android 运行时。
*/
'use strict';

const {test}=require('node:test');
const assert=require('node:assert/strict');
const ids=['bp','fasting-glucose','hba1c','ldl-c','total-cholesterol','hdl-c','non-hdl-c','triglycerides','alt','ast','ggt','albumin-serum','bilirubin-total','creatinine-serum','egfr','uric-acid-serum','urine-acr','urine-protein-strip','urine-blood-strip','urine-sg','hemoglobin','wbc','platelets','rbc','hematocrit','sleep-duration','sleep-stages','activity-minutes','steps','pulse','weight','temp','glucose'];
const pack=(active=ids,status='approved-test',version='fixture-1')=>({active,status,version});
const detail=id=>({op:'detail',id});
const button=(domain,kind)=>({domain,kind});
const ready=(withBusiness=false)=>{const s=new AndroidReader();s.installFixture(pack());s.enableForFixture(true);s.foreground();if(withBusiness)s.businessGate(true);return s;};
test('default closed; premature anonymous entry and unapproved resource fail closed',()=>{
  const s=new AndroidReader();
  assert.equal(s.openPublic({op:'info'},true),null);
  s.foreground();s.enableForFixture(true);
  for(const status of ['pending','synthetic','draft','revoked','missing','incompatible','approved']){
    s.installFixture(pack(ids,status));
    assert.equal(s.openPublic({op:'info'},true),null);
  }
  s.installFixture(pack());
  const t=s.openPublic({op:'info'},true);assert.ok(t);assert.ok(t);assert.deepEqual(t.request,{op:'info'});
});
test('anonymous public info and each 33 stable IDs independent of business gate',()=>{
  const s=ready();
  for(const id of ids){
    const t=s.openPublic(detail(id),true);
    assert.ok(t);assert.deepEqual(t.request,detail(id));assert.equal(s.deliver(t),true);
    assert.deepEqual(s.result,{id,synthetic:true});assert.equal(s.back(),false);
  }
});
test('only the local explicit public action is eligible; invalid input clears old view',()=>{
  const s=ready();
  let t=s.openPublic(detail('bp'),true);assert.equal(s.deliver(t),true);
  const inputs=[null,[],{op:'info',id:'bp'},detail('BP'),detail('unknown'),detail('draft-article'),{op:'search',query:'SYNTHETIC'},Object.create({op:'info'}),{op:'detail',id:'bp',value:'SYNTHETIC'}];
  for(const input of inputs){
    assert.equal(s.openPublic(input,true),null);
    assert.equal(s.result,null);
  }
  assert.equal(s.openPublic(detail('bp'),false),null);
  assert.equal(s.openPublic(detail('bp'),1),null);
});
test('strict object with no getters, symbols or hidden extras',()=>{
  const s=ready();
  const attempts=[Object.defineProperty(detail('bp'),'hidden',{value:'SYNTHETIC'}),{...detail('bp'),[Symbol('hidden')]:'SYNTHETIC'},Object.defineProperty({op:'detail'},'id',{get(){throw Error('getter called');},enumerable:true})];
  for(const a of attempts)assert.equal(s.openPublic(a,true),null);
});
test('fixed eligible business map; gate only local eligibility not transport',()=>{
  const s=ready(true);
  for(const k of ['bp','pulse','weight','temp','glucose']){
    const t=s.openBusiness(button('measurement',k),true);
    assert.ok(t);assert.deepEqual(t.request,detail(k));assert.equal(s.deliver(t),true);assert.equal(s.back(),true);assert.equal(s.back(),false);
  }
  for(const k of ['walk','run','cycle','swim','strength']){
    const t=s.openBusiness(button('activity',k),true);
    assert.ok(t);assert.deepEqual(t.request,detail('activity-minutes'));assert.equal(s.deliver(t),true);assert.equal(s.back(),true);
  }
  for(const [d,k,id] of [['sleep','span','sleep-duration'],['steps','daily_steps','steps']]){
    const t=s.openBusiness(button(d,k),true);assert.ok(t);assert.deepEqual(t.request,detail(id));
  }
});
test('unsupported reports/private/ordinary domains, ambiguous kind, extra fields are all unavailable',()=>{
  const s=ready(true);
  for(const [d,k] of [['report','bp'],['private','bp'],['cycle','bp'],['oral','bp'],['meal','bp'],['medication','bp'],['encounter','bp'],['activity','other'],['activity','training_steps'],['sleep','stages'],['steps','training_steps'],['measurement','fasting-glucose'],['measurement','GLUCOSE']])
    assert.equal(s.openBusiness(button(d,k),true),null);
  for(const name of ['memberId','value','unit','token','record','range','flag','raw','date','returnPath','query']){
    assert.equal(s.openBusiness({...button('measurement','bp'),[name]:'SYNTHETIC_PRIVATE'},true),null);
  }
  assert.equal(s.openBusiness(button('measurement',{kind:'bp'}),true),null);
  assert.equal(s.openBusiness(button('measurement','bp'),false),null);
});
test('business requires live local gate; an anonymous public click does not require it',()=>{
  const s=ready();
  assert.equal(s.openBusiness(button('measurement','bp'),true),null);
  const t=s.openPublic(detail('bp'),true);assert.equal(s.deliver(t),true);assert.equal(s.back(),false);
});
test('live gate changes, member ABA, lock ABA revoke the qualified back and pending',()=>{
  const s=ready(true);
  for(const ev of ['lock','member-switch','logout','revocation']){
    let t=s.openBusiness(button('measurement','bp'),true);
    s.invalidate(ev);s.businessGate(true);
    assert.equal(s.deliver(t),false);assert.equal(s.result,null);assert.equal(s.back(),false);
    t=s.openBusiness(button('measurement','weight'),true);assert.equal(s.deliver(t),true);
    s.invalidate(ev);s.businessGate(true);assert.equal(s.back(),false);assert.equal(s.result,null);
  }
});
test('background, close, process recreation, config/locale and fold clear view and late result',()=>{
  for(const event of ['pause','stop','close','recreate','locale','fold','split']){
    const s=ready(true);const t=s.openBusiness(button('measurement','bp'),true);assert.ok(t);
    s.invalidate(event);assert.equal(s.result,null);assert.equal(s.deliver(t),false);assert.equal(s.back(),false);
    if(['pause','stop','close','recreate'].includes(event))assert.equal(s.openPublic(detail('bp'),true),null);
    s.foreground();assert.equal(s.deliver(t),false);assert.equal(s.back(),false);
  }
});
test('pack ABA, removed ID, invalid fixture metadata clear pending, result and return',()=>{
  const s=ready(true);
  let t=s.openBusiness(button('measurement','bp'),true);
  s.installFixture(pack(ids,'approved-test','fixture-2'));s.installFixture(pack());
  assert.equal(s.deliver(t),false);
  t=s.openBusiness(button('measurement','bp'),true);assert.equal(s.deliver(t),true);
  s.installFixture(pack(['weight']));assert.equal(s.result,null);assert.equal(s.back(),false);
  assert.equal(s.openPublic(detail('bp'),true),null);
  for(const bad of [pack(['unknown']),pack(['bp','bp']),pack(ids,'approved-test',''),{...pack(),memberId:'SYNTHETIC'},null]){
    s.installFixture(bad);assert.equal(s.openPublic({op:'info'},true),null);
  }
});
test('last request wins; tampered and replayed tickets cannot deliver or inherit return',()=>{
  const s=ready(true);
  const a=s.openBusiness(button('measurement','bp'),true), b=s.openPublic(detail('weight'),true);
  assert.ok(a);assert.ok(b);assert.deepEqual(Object.keys(a),['request']);assert.deepEqual(a.request,detail('bp'));
  assert.equal(s.deliver({...b}),false);assert.equal(s.deliver(a),false);
  assert.equal(s.deliver(b),true);assert.equal(s.deliver(b),false);
  assert.deepEqual(s.result,{id:'weight',synthetic:true});assert.equal(s.back(),false);
});
test('OFF transition and failed navigation clear preexisting public view',()=>{
  const s=ready(true);let t=s.openBusiness(button('measurement','bp'),true);assert.equal(s.deliver(t),true);
  s.enableForFixture(false);assert.equal(s.result,null);assert.equal(s.back(),false);assert.equal(s.openPublic(detail('bp'),true),null);
  s.enableForFixture(true);t=s.openPublic(detail('bp'),true);assert.equal(s.deliver(t),true);
  assert.equal(s.openBusiness(button('report','bp'),true),null);assert.equal(s.result,null);
});

test('pack projection must be dense plain ID list, no getter or extra fields, and copied before use',()=>{
  const s=ready();
  const invalid=[Array(1),Object.assign(['bp'],{extra:'SYNTHETIC'}),Object.defineProperty(['bp'],'0',{get(){throw Error('getter called');}})];
  for(const active of invalid){
    s.installFixture(pack(active));
    assert.equal(s.openPublic({op:'info'},true),null);
  }
  const active=['bp'];
  const p=pack(active);s.installFixture(p);active[0]='weight';p.version='mutated';
  assert.ok(s.openPublic(detail('bp'),true));
  assert.equal(s.openPublic(detail('weight'),true),null);
});

const permittedIds=new Set(ids);
function fields(input,keys){
  if(!input||Object.getPrototypeOf(input)!==Object.prototype)return null;
  const descriptors=Object.getOwnPropertyDescriptors(input);
  const own=Reflect.ownKeys(descriptors);
  if(own.length!==keys.length||!own.every(k=>keys.includes(k)))return null;
  if(!keys.every(k=>Object.hasOwn(descriptors[k],'value')&&descriptors[k].enumerable))return null;
  return Object.fromEntries(keys.map(k=>[k,descriptors[k].value]));
}
function publicRequest(input){
  const info=fields(input,['op']);
  if(info?.op==='info')return info;
  const detail=fields(input,['op','id']);
  return detail?.op==='detail'&&permittedIds.has(detail.id)?detail:null;
}
function businessRequest(input){
  const b=fields(input,['domain','kind']);
  if(!b)return null;
  const {domain,kind}=b;
  const id=domain==='measurement'&&['bp','pulse','weight','temp','glucose'].includes(kind)?kind:
    domain==='activity'&&['walk','run','cycle','swim','strength'].includes(kind)?'activity-minutes':
    domain==='sleep'&&kind==='span'?'sleep-duration':
    domain==='steps'&&kind==='daily_steps'?'steps':null;
  return id?{op:'detail',id}:null;
}
function checkedIds(a){
  if(!Array.isArray(a)||Object.getPrototypeOf(a)!==Array.prototype||a.length>permittedIds.size)return null;
  const ds=Object.getOwnPropertyDescriptors(a);
  if(Reflect.ownKeys(ds).length!==a.length+1)return null;
  const result=new Set();
  for(let i=0;i<a.length;i++){
    const d=ds[String(i)];
    if(!d||!Object.hasOwn(d,'value')||!d.enumerable||!permittedIds.has(d.value)||result.has(d.value))return null;
    result.add(d.value);
  }
  return result;
}
class AndroidReader {
  #enabled=false;#front=false;#gate=false;#pack=null;#packEpoch=0n;#viewEpoch=0n;#pending=null;#return=null;#result=null;
  get result(){return this.#result;}
  #clear(){this.#viewEpoch++;this.#pending=null;this.#return=null;this.#result=null;}
  enableForFixture(on){this.#enabled=on===true;this.#clear();}
  foreground(){this.#front=true;this.#gate=false;this.#clear();}
  businessGate(live){this.#gate=this.#front&&live===true;this.#clear();}
  // This method represents independently trusted synthetic pack evidence, not a loader.
  installFixture(input){
    this.#packEpoch++;this.#clear();this.#pack=null;
    const p=fields(input,['active','status','version']);
    if(!p||p.status!=='approved-test'||typeof p.version!=='string'||!p.version)return;
    const active=checkedIds(p.active);
    if(!active)return;
    this.#pack={version:p.version,active};
  }
  invalidate(event){
    // Unknown future event is fail-closed; no member identity is ever carried here.
    if(!['lock','member-switch','logout','revocation','locale','fold','split'].includes(event))this.#front=false;
    this.#gate=false;this.#clear();
  }
  #ready(){return this.#enabled&&this.#front&&this.#pack!==null;}
  #stamp(){return {pack:this.#packEpoch,view:this.#viewEpoch,version:this.#pack?.version};}
  #current(s){return s.pack===this.#packEpoch&&s.view===this.#viewEpoch&&s.version===this.#pack?.version;}
  #begin(request,back){
    this.#clear();
    if(!this.#ready()||!request||(back&&!this.#gate))return null;
    if(request.op==='detail'&&!this.#pack.active.has(request.id))return null;
    const ticket=Object.freeze({request:Object.freeze(request)});
    this.#pending={ticket,stamp:this.#stamp(),back};
    return ticket;
  }
  openPublic(input,localAction){return this.#begin(localAction===true?publicRequest(input):null,false);}
  openBusiness(input,localAction){return this.#begin(localAction===true?businessRequest(input):null,true);}
  deliver(ticket){
    const p=this.#pending;
    if(!p||p.ticket!==ticket||!this.#ready()||!this.#current(p.stamp)||(p.back&&!this.#gate))return false;
    this.#pending=null;
    const r=p.ticket.request;
    this.#result=Object.freeze(r.op==='detail'?{id:r.id,synthetic:true}:{indicatorCount:this.#pack.active.size,synthetic:true});
    this.#return=p.back?p.stamp:null;
    return true;
  }
  back(){
    const eligible=this.#ready()&&this.#gate&&this.#return!==null&&this.#current(this.#return);
    this.#clear();return eligible;
  }
}
