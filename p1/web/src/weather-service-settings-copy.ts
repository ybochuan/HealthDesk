import type {WeatherPreviewStatus,WeatherSettingsCity,WeatherSettingsRefresh} from './weather-service-settings'
import type {WeatherProvider} from './p4-weather-providers'
export type WeatherServiceLang='zh'|'en'
export const providerLabels:Record<WeatherProvider,Record<WeatherServiceLang,string>>={
 qweather:{zh:'和风天气',en:'QWeather'},'visual-crossing':{zh:'Visual Crossing',en:'Visual Crossing'},
 'met-norway':{zh:'MET Norway',en:'MET Norway'},weatherapi:{zh:'WeatherAPI',en:'WeatherAPI'},
 'open-meteo':{zh:'Open-Meteo',en:'Open-Meteo'}
}
export const cityLabels:Record<WeatherSettingsCity,Record<WeatherServiceLang,string>>={shenzhen:{zh:'深圳',en:'Shenzhen'},beijing:{zh:'北京',en:'Beijing'}}
export const refreshLabels:Record<WeatherSettingsRefresh,Record<WeatherServiceLang,string>>={
 manual:{zh:'仅手动',en:'Manual only'},m30:{zh:'每 30 分钟',en:'Every 30 minutes'},m60:{zh:'每 60 分钟',en:'Every 60 minutes'},m120:{zh:'每 120 分钟',en:'Every 120 minutes'}
}
const statusZh:Record<WeatherPreviewStatus,[string,string]>={
 invalid:['状态不可用','合成状态格式不正确。所有操作已关闭。'],
 unsaved:['偏好未保存','保存新偏好后再查看服务状态。旧来源数据不会冒充新来源。'],
 paused:['联网总暂停','全局暂停优先；不会请求任何供应商。'],
 disabled:['天气已关闭','仍可选择本机偏好，不建立网络连接。'],
 'no-city':['未选择城市','先选择公共城市；不会自动使用上一个城市。'],
 'not-connected':['服务尚未接通','偏好已保存；实际服务与用途授权仍未建立。'],
 'awaiting-license':['等待许可核准','本来源或产品尚未具备已核准的服务能力。'],
 offline:['服务离线','实时天气未知。可查看带时间的旧样例或手动记录。'],
 'quota-exhausted':['全应用额度用尽','停止上游请求，不切换来源，不自动付费。'],
 'rate-limited':['请求受限','等候后可由用户再次明确操作，不自动重试。'],
 'circuit-open':['服务暂时停止','服务异常，冷却后由用户明确重试，不自动回退。'],
 'source-unavailable':['供应商暂不可用','当前来源未交付可用结果，不使用其他来源冒充。'],
 'permission-revoked':['服务授权已失效','取消旧结果，后续实际请求须重新获得有效许可。'],
 available:['样例响应可用','仅为合成状态，不代表实际连接成功或任意授权。']
}
const statusEn:Record<WeatherPreviewStatus,[string,string]>={
 invalid:['Status unavailable','The synthetic state is invalid. All actions are blocked.'],
 unsaved:['Unsaved preferences','Save preferences before checking the service. Previous source data will not be reused.'],
 paused:['Network paused','The global pause takes precedence. No provider requests.'],
 disabled:['Weather disabled','Local preferences may be edited without connecting.'],
 'no-city':['No city selected','Choose a public city; the previous city will not be used automatically.'],
 'not-connected':['Service not connected','The preference is saved; live service and purpose authorization are not established.'],
 'awaiting-license':['Licence review pending','The selected source or product has not been approved for service.'],
 offline:['Service offline','Live weather is unknown. Timed sample history or manual notes remain possible.'],
 'quota-exhausted':['Application-wide quota exhausted','No upstream requests, provider switching or automatic charges.'],
 'rate-limited':['Request limited','Wait before another explicit check; no automatic retry.'],
 'circuit-open':['Service temporarily paused','After cooldown, try explicitly; no automatic fallback.'],
 'source-unavailable':['Provider unavailable','No usable response from this source; another source will not substitute for it.'],
 'permission-revoked':['Service authorization expired or revoked','Discard old results. Future live requests require valid authorization again.'],
 available:['Sample response available','Synthetic state only; not a successful live connection or authorization.']
}
export const weatherStatusCopy={zh:statusZh,en:statusEn}
export const weatherSettingsCopy={
 zh:{
  heading:'应用级天气服务',preview:'合成预览 · 未联网',summary:'统一应用服务，无需个人供应商凭据。以下偏好与操作仅供合成演示。',
  preferences:'本机偏好',enabled:'启用天气偏好',provider:'首选来源',city:'公共城市',noCity:'未选择',favorites:'收藏城市',refresh:'刷新偏好',preferencesHint:'保存只改变本机偏好。本预览不自动刷新、定位或发送通知。',
  autoLocate:'自动定位偏好',alerts:'预警提示偏好',save:'模拟保存偏好',discard:'放弃修改',
  service:'服务状态',check:'模拟检查状态',checkNotice:'模拟检查：{status}。未联网、未授予权限。',
  changedNotice:'已提交合成操作；没有更改真实配置。',
  purpose:'请求用途',purposeText:'公共城市天气 → HealthDesk 气象服务。实际请求须另外明确确认城市、产品和接收方。',
  quota:'共享额度',quotaText:'全应用共享额度；未知或用尽即停止，不自动付费、重试或切换供应商。',
  checkedAt:'样例状态时间',retryAt:'最早可尝试（样例）',noCheck:'尚无样例状态时间',
  receipt:'公共运行缓存 · 样例',sampleOnly:'合成样例 · 非实时',expired:'已过期 · 当前天气未知',source:'来源与城市',sourceAt:'来源时点',received:'获取时间',expires:'有效至',attribution:'来源署名',licence:'许可修订（样例）',
  noReceipt:'当前选择没有可展示的样例缓存；不会回退到其他来源。',
  migration:'数据与迁移',cache:'公共天气缓存',cacheYes:'存在样例运行缓存',cacheNo:'没有样例运行缓存',clearCache:'模拟清理缓存',
  legacy:'旧天气配置',legacyYes:'识别到旧天气配置（无需填写凭据）',legacyUnknown:'旧配置身份不确定；禁止清理',legacyNone:'无已识别的旧天气配置',clearLegacy:'模拟清理旧配置',
  preserve:'只处理公共运行缓存或已识别的旧天气配置；不影响成员历史、健康档案、家庭备份、医学参考或 AI 配置。',
  confirmCache:'清理公共天气缓存（合成）',confirmCacheText:'仅移除当前预览的公共天气缓存，不删除成员历史、备份或健康记录。',
  confirmLegacy:'清理已识别的旧天气配置（合成）',confirmLegacyText:'仅模拟清理已识别的旧天气配置。不得删除未知系统凭据、迁移个人凭据或影响 AI；真实清理需原生确认。',
  confirm:'确认模拟清理',cancel:'取消'
 },en:{
  heading:'Application weather service',preview:'Synthetic preview · No network',summary:'One application-level service; no personal provider credentials. Preferences and actions here are synthetic only.',
  preferences:'Device preferences',enabled:'Enable weather preference',provider:'Preferred source',city:'Public city',noCity:'Not selected',favorites:'Favourite cities',refresh:'Refresh preference',preferencesHint:'Saving changes only the local preference. This preview never refreshes automatically, locates devices or sends alerts.',
  autoLocate:'Automatic location preference',alerts:'Alert preference',save:'Simulate saving preferences',discard:'Discard changes',
  service:'Service status',check:'Simulate status check',checkNotice:'Simulated check: {status}. No network or authorization granted.',
  changedNotice:'Synthetic action submitted; no real settings were changed.',
  purpose:'Request purpose',purposeText:'Public city weather → HealthDesk weather service. A live request needs separate confirmation of city, product and recipient.',
  quota:'Shared quota',quotaText:'Application-wide quota; stop when unknown or exhausted. No automatic charges, retries or provider switching.',
  checkedAt:'Sample status time',retryAt:'Earliest retry (sample)',noCheck:'No sample status time',
  receipt:'Public operational cache · sample',sampleOnly:'Synthetic sample · not live',expired:'Expired · current weather unknown',source:'Source and city',sourceAt:'Source time',received:'Received at',expires:'Valid until',attribution:'Source attribution',licence:'Licence revision (sample)',
  noReceipt:'No sample cache for this selection. Another provider will not be substituted.',
  migration:'Data and migration',cache:'Public weather cache',cacheYes:'Sample operational cache present',cacheNo:'No sample operational cache',clearCache:'Simulate cache cleanup',
  legacy:'Legacy weather settings',legacyYes:'Recognized legacy weather configuration (no credentials needed)',legacyUnknown:'Legacy target uncertain; cleanup blocked',legacyNone:'No recognized legacy configuration',clearLegacy:'Simulate legacy cleanup',
  preserve:'Only public operational cache or recognized legacy weather settings. Member history, health archives, family backups, medical references and AI remain untouched.',
  confirmCache:'Clear public weather cache (synthetic)',confirmCacheText:'Only remove the public sample cache in this preview, not member history, backups or health records.',
  confirmLegacy:'Clear recognized legacy weather settings (synthetic)',confirmLegacyText:'Simulate removal of recognized weather settings only. Never delete unknown system credentials, migrate personal credentials or affect AI. Real cleanup requires native confirmation.',
  confirm:'Confirm simulated cleanup',cancel:'Cancel'
 }
} as const
