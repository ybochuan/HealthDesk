// Fixed informational directory. The native registry, not this local copy, is authority
// for the persisted choice, availability and CAS revision. No URLs are sent to native.
export const providerIds=['qweather','visual-crossing','met-norway','weatherapi','open-meteo'] as const
export type WeatherProvider=typeof providerIds[number]
type Language={zh:string,en:string}
type ProviderDetail={id:WeatherProvider,name:string,commercial:Language,quota:Language,products:Language,credentials:Language,docs:string,terms:string,pricing:string}
export const providerDirectory:readonly ProviderDetail[]=[
 {id:'qweather',name:'QWeather · 和风天气',commercial:{zh:'按开发者许可协议可商用，须满足署名、数据使用和计费条款。',en:'Commercial use subject to developer licence, attribution, data restrictions and billing terms.'},quota:{zh:'基础天气等同组按自然月合计，首 50,000 次免费，超额按量计费。',en:'Core weather-related group: first 50,000 monthly requests free, then metered.'},products:{zh:'天气、分钟降水、空气质量、官方预警（按地区）。',en:'Weather, minutely precipitation, air quality and official alerts by region.'},credentials:{zh:'专属 API Host + 项目鉴权；凭据接入尚未开放。',en:'Assigned API host and project credentials; credential integration not available.'},docs:'https://dev.qweather.com/docs/start/',terms:'https://www.qweather.com/terms/developers-eula',pricing:'https://dev.qweather.com/docs/finance/pricing/'},
 {id:'visual-crossing',name:'Visual Crossing',commercial:{zh:'免费方案可用于商业项目；受使用许可及整应用配额限制，不可用多个用户 Key 叠加免费额度。',en:'Free plan permits commercial projects under licence and application-wide usage rules; do not pool individual keys.'},quota:{zh:'免费每日 1,000 个天气 records；请求和 records 计费不完全相同。',en:'1,000 weather records/day free; record accounting is not the same as request count.'},products:{zh:'现况、15 天预报、历史天气；产品及留存按许可。',en:'Current conditions, 15-day forecast and history, subject to plan and retention terms.'},credentials:{zh:'项目 API Key；凭据接入尚未开放。',en:'Project API key; credential integration not available.'},docs:'https://www.visualcrossing.com/weather-api/',terms:'https://www.visualcrossing.com/resources/documentation/what-can-i-do-with-the-visual-crossing-weather-free-plan/',pricing:'https://www.visualcrossing.com/resources/documentation/visual-crossing-weather-free-plan-free-weather-data-for-analysts-and-api-developers/'},
 {id:'met-norway',name:'MET Norway',commercial:{zh:'开放数据支持商用；需遵守署名、应用身份及服务使用条款。',en:'Open data permits commercial use subject to attribution, app identification and service terms.'},quota:{zh:'整个应用合计低于 20 次/秒；遵循 Expires 与条件请求要求。',en:'Under 20 requests/second across the application; obey Expires and conditional request requirements.'},products:{zh:'全球约 9 日预报；不等同当地监测站或国内官方预警。',en:'Global ~9-day forecast; not a local station or Chinese official warning source.'},credentials:{zh:'标识应用身份及联系信息，无通用 API Key；此接入尚未开放。',en:'Identified client and contact information instead of a generic key; integration not available.'},docs:'https://api.met.no/weatherapi/locationforecast/2.0/documentation',terms:'https://api.met.no/doc/TermsOfService',pricing:'https://api.met.no/doc/FAQ'},
 {id:'weatherapi',name:'WeatherAPI.com',commercial:{zh:'免费方案允许商用；单个 Key/订阅用于一个应用或服务，须按条款署名。',en:'Free plan permits commercial use; one application/service per key/subscription and attribution required.'},quota:{zh:'免费每月 100,000 次，10 请求/秒/账户；预报仅 3 天，空气质量及预警受限。',en:'100,000 calls/month free, 10 req/s per account; 3-day forecast and limited air/alerts.'},products:{zh:'天气、历史、空气质量、预警等，按方案与地区提供。',en:'Weather, history, air quality and alerts; subject to plan and region.'},credentials:{zh:'项目 API Key；凭据接入尚未开放。',en:'Project API key; credential integration not available.'},docs:'https://www.weatherapi.com/docs/',terms:'https://www.weatherapi.com/terms',pricing:'https://www.weatherapi.com/pricing'},
 {id:'open-meteo',name:'Open-Meteo',commercial:{zh:'免费托管接口限非商用；商业使用须订阅或核对自建许可。',en:'Free hosted endpoint is noncommercial; commercial use needs a subscription or separately reviewed self-hosting.'},quota:{zh:'免费接口：每天 10,000 次；另有小时与分钟限额。',en:'Free endpoint: 10,000 calls/day; hourly and minute limits also apply.'},products:{zh:'预报、空气质量、历史气象（各产品覆盖不同）。',en:'Forecast, air quality and weather history; coverage varies.'},credentials:{zh:'个人免费接口无需密钥。',en:'No key for the personal free endpoint.'},docs:'https://open-meteo.com/en/docs',terms:'https://open-meteo.com/en/terms',pricing:'https://open-meteo.com/en/pricing'}
] as const
type Status='personalDebugCandidate'|'notConnected'
type ProviderView={id:WeatherProvider,status:Status,forecastRuntimeAvailable:boolean,airRuntimeAvailable:boolean}
export type ProviderBook={revision:number,provider:WeatherProvider,providers:ProviderView[]}
const expectedMeta:Record<WeatherProvider,[string,string]>={
 'open-meteo':['paidOrSelfHosted','nonePersonal'],qweather:['conditional','keyAndHost'],
 'visual-crossing':['conditional','projectKey'],'met-norway':['conditional','identifiedClient'],weatherapi:['conditional','projectKey']
}
const record=(v:unknown):v is Record<string,unknown>=>typeof v==='object'&&v!==null&&!Array.isArray(v)
const exact=(v:Record<string,unknown>,keys:string)=>Object.keys(v).length===keys.split(' ').length&&keys.split(' ').every(k=>Object.hasOwn(v,k))
export const isProvider=(v:unknown):v is WeatherProvider=>typeof v==='string'&&(providerIds as readonly string[]).includes(v)
const safeMetadata=(v:unknown)=>{if(typeof v!=='string'||v.length>300)return false;try{const u=new URL(v);return u.protocol==='https:'&&!u.username&&!u.password}catch{return false}}
function fail():never{throw 'app.unexpected'}
export function parseProviderBook(raw:unknown):ProviderBook{
 if(!record(raw)||!exact(raw,'revision provider providers')||typeof raw.revision!=='number'||!Number.isSafeInteger(raw.revision)||raw.revision<0||!isProvider(raw.provider)||!Array.isArray(raw.providers)||raw.providers.length!==providerIds.length)return fail()
 const rows:ProviderView[]=raw.providers.map((v:unknown)=>{
   if(!record(v)||!exact(v,'id name status commercialUse credentials forecastRuntimeAvailable airRuntimeAvailable docsUrl termsUrl')||!isProvider(v.id)||typeof v.name!=='string'||!v.name||v.name.length>80||!safeMetadata(v.docsUrl)||!safeMetadata(v.termsUrl)||typeof v.forecastRuntimeAvailable!=='boolean'||typeof v.airRuntimeAvailable!=='boolean')return fail()
   const [commercial,credentials]=expectedMeta[v.id]
   const available=v.forecastRuntimeAvailable||v.airRuntimeAvailable
   if(v.commercialUse!==commercial||v.credentials!==credentials||(v.id!=='open-meteo'&&available)||v.status!==(available?'personalDebugCandidate':'notConnected'))return fail()
   // Native URLs/names are never displayed, routed or sent over IPC. Only fixed reviewed directory labels are rendered.
   return {id:v.id,status:v.status as Status,forecastRuntimeAvailable:v.forecastRuntimeAvailable,airRuntimeAvailable:v.airRuntimeAvailable}
 })
 if(new Set(rows.map(x=>x.id)).size!==providerIds.length)return fail()
 return {revision:raw.revision,provider:raw.provider,providers:providerIds.map(id=>rows.find(x=>x.id===id)!)}
}
export function providerReceipt(raw:unknown,prior:number,requested:WeatherProvider){
 const result=parseProviderBook(raw)
 if(result.revision!==prior+1||result.provider!==requested)return fail()
 return result
}
export function canUseOpenMeteo(book:ProviderBook|null,product:'forecast'|'air'){
 // Null is only assigned after an explicit native capability false (isolated legacy feature).
 return book===null||book.provider==='open-meteo'&&book.providers.some(p=>p.id===book.provider&&(product==='forecast'?p.forecastRuntimeAvailable:p.airRuntimeAvailable))
}
export async function readProviderBook(probe:()=>Promise<unknown>,read:()=>Promise<unknown>):Promise<ProviderBook|null>{
 const enabled=await probe()
 if(enabled===false)return null
 if(enabled!==true)return fail()
 return parseProviderBook(await read())
}
