import copy from './settings-center-messages.ts'

export const settingsSections = [{"id":"general","labelKey":"settingsCenterSection_general","group":"application"},{"id":"appearance","labelKey":"settingsCenterSection_appearance","group":"application"},{"id":"family","labelKey":"settingsCenterSection_family","group":"account"},{"id":"privacy","labelKey":"settingsCenterSection_privacy","group":"account"},{"id":"notifications","labelKey":"settingsCenterSection_notifications","group":"account"},{"id":"data","labelKey":"settingsCenterSection_data","group":"data"},{"id":"devices","labelKey":"settingsCenterSection_devices","group":"data"},{"id":"reference","labelKey":"settingsCenterSection_reference","group":"data"},{"id":"update","labelKey":"settingsCenterSection_update","group":"support"},{"id":"about","labelKey":"settingsCenterSection_about","group":"support"}] as const
const p4Sections = [{"id":"weather","labelKey":"settingsCenterSection_weather","group":"application"},{"id":"ai","labelKey":"settingsCenterSection_ai","group":"account"}] as const
export type SettingsSection = typeof settingsSections[number] | typeof p4Sections[number]
export type SettingSectionId = SettingsSection['id']
export function availableSettingsSections(c:SettingCapability):readonly SettingsSection[]{return c.signedIn && c.p4SettingsCandidate===true ? [...settingsSections.slice(0,5),...p4Sections,...settingsSections.slice(5)] : settingsSections}
export type SettingScope = 'local'|'account'|'member'|'private'
export type SettingDelivery = 'connected'|'policy'|'candidate'|'deferred'|'draft'
type SettingStatus = 'existing'|'existing-rework'|'new'|'policy'|'candidate'|'reserved'
export type SettingCapability = {signedIn:boolean,familyReady:boolean,privateEntry:boolean,r3Candidate:boolean,programUpdates:boolean,referenceConfigured:boolean,p4SettingsCandidate?:boolean,referenceRollbackAvailable?:boolean}
export type SettingDescriptor = Readonly<{id:string,section:SettingSectionId,scope:SettingScope,status:SettingStatus,deliveryState:SettingDelivery,control:string,labelKey:string,aliases:readonly string[],gate:string}>

// Reviewed, static projection of docs/settings-registry.json. The registry is descriptive;
// native authority remains the source of truth. No tokens, payloads or dynamic data live here.
const descriptors:readonly SettingDescriptor[] = [
  {"id":"general.language","section":"general","scope":"local","status":"existing","control":"select","labelKey":"settingsCenterRow_general_language","aliases":["语言","中文","英文","language","locale"],"gate":"none","deliveryState":"connected"},
  {"id":"general.startPage","section":"general","scope":"local","status":"new","control":"select","labelKey":"settingsCenterRow_general_startPage","aliases":["启动","首页","start","landing"],"gate":"none","deliveryState":"connected"},
  {"id":"general.restoreWindow","section":"general","scope":"local","status":"new","control":"switch","labelKey":"settingsCenterRow_general_restoreWindow","aliases":["窗口","尺寸","window","bounds"],"gate":"none","deliveryState":"connected"},
  {"id":"general.autoStart","section":"general","scope":"local","status":"new","control":"switch","labelKey":"settingsCenterRow_general_autoStart","aliases":["开机","自启动","autostart"],"gate":"explicit","deliveryState":"deferred"},
  {"id":"general.closeBehavior","section":"general","scope":"local","status":"new","control":"select","labelKey":"settingsCenterRow_general_closeBehavior","aliases":["关闭","托盘","tray","close"],"gate":"explicit","deliveryState":"connected"},
  {"id":"appearance.theme","section":"appearance","scope":"local","status":"existing","control":"cards","labelKey":"settingsCenterRow_appearance_theme","aliases":["主题","浅色","深色","theme","dark","light"],"gate":"none","deliveryState":"connected"},
  {"id":"appearance.density","section":"appearance","scope":"local","status":"new","control":"select","labelKey":"settingsCenterRow_appearance_density","aliases":["密度","紧凑","density"],"gate":"none","deliveryState":"connected"},
  {"id":"appearance.textScale","section":"appearance","scope":"local","status":"new","control":"select","labelKey":"settingsCenterRow_appearance_textScale","aliases":["字体","字号","缩放","font","scale"],"gate":"none","deliveryState":"connected"},
  {"id":"appearance.reducedMotion","section":"appearance","scope":"local","status":"new","control":"select","labelKey":"settingsCenterRow_appearance_reducedMotion","aliases":["动效","动画","motion"],"gate":"none","deliveryState":"connected"},
  {"id":"appearance.memberView","section":"appearance","scope":"member","status":"existing-rework","control":"select","labelKey":"settingsCenterRow_appearance_memberView","aliases":["趋势","人体","活动","overview"],"gate":"member","deliveryState":"connected"},
  {"id":"appearance.memberCards","section":"appearance","scope":"member","status":"existing-rework","control":"action","labelKey":"settingsCenterRow_appearance_memberCards","aliases":["卡片","指标","card"],"gate":"member","deliveryState":"connected"},
  {"id":"appearance.bodyVisible","section":"appearance","scope":"member","status":"existing","control":"switch","labelKey":"settingsCenterRow_appearance_bodyVisible","aliases":["人体","身体","body"],"gate":"member","deliveryState":"connected"},
  {"id":"appearance.navOrder","section":"appearance","scope":"member","status":"new","control":"action","labelKey":"settingsCenterRow_appearance_navOrder","aliases":["导航","排序","navigation"],"gate":"member","deliveryState":"connected"},
  {"id":"family.accountInfo","section":"family","scope":"account","status":"existing","control":"status","labelKey":"settingsCenterRow_family_accountInfo","aliases":["账户","账号","account"],"gate":"family-menu","deliveryState":"connected"},
  {"id":"family.password","section":"family","scope":"account","status":"existing","control":"action","labelKey":"settingsCenterRow_family_password","aliases":["密码","口令","password"],"gate":"family-menu+current-password","deliveryState":"connected"},
  {"id":"family.members","section":"family","scope":"account","status":"existing","control":"action","labelKey":"settingsCenterRow_family_members","aliases":["成员","家庭","member"],"gate":"family-menu","deliveryState":"connected"},
  {"id":"family.cabinet","section":"family","scope":"account","status":"existing","control":"action","labelKey":"settingsCenterRow_family_cabinet","aliases":["共享","药箱","cabinet"],"gate":"family-menu","deliveryState":"connected"},
  {"id":"privacy.autoLock","section":"privacy","scope":"local","status":"policy","control":"status","labelKey":"settingsCenterRow_privacy_autoLock","aliases":["自动锁定","超时","lock","idle"],"gate":"none","deliveryState":"policy"},
  {"id":"privacy.osLock","section":"privacy","scope":"local","status":"policy","control":"status","labelKey":"settingsCenterRow_privacy_osLock","aliases":["锁屏","休眠","sleep","lock"],"gate":"none","deliveryState":"policy"},
  {"id":"privacy.privatePolicy","section":"privacy","scope":"private","status":"policy","control":"status","labelKey":"settingsCenterRow_privacy_privatePolicy","aliases":["私密","权限","private"],"gate":"none","deliveryState":"policy"},
  {"id":"privacy.privateCredentials","section":"privacy","scope":"private","status":"candidate","control":"action","labelKey":"settingsCenterRow_privacy_privateCredentials","aliases":["独立凭据","恢复码","credential"],"gate":"separate-grant","deliveryState":"candidate"},
  {"id":"privacy.networkOverview","section":"privacy","scope":"local","status":"new","control":"status","labelKey":"settingsCenterRow_privacy_networkOverview","aliases":["联网","隐私","network"],"gate":"none","deliveryState":"policy"},
  {"id":"notifications.master","section":"notifications","scope":"member","status":"existing","control":"switch","labelKey":"settingsCenterRow_notifications_master","aliases":["提醒","通知","reminder"],"gate":"member","deliveryState":"connected"},
  {"id":"notifications.inAppOnly","section":"notifications","scope":"member","status":"existing","control":"switch","labelKey":"settingsCenterRow_notifications_inAppOnly","aliases":["横幅","隐私","banner"],"gate":"member","deliveryState":"connected"},
  {"id":"notifications.follow","section":"notifications","scope":"member","status":"existing","control":"switch","labelKey":"settingsCenterRow_notifications_follow","aliases":["复查","follow"],"gate":"member","deliveryState":"connected"},
  {"id":"notifications.followTime","section":"notifications","scope":"member","status":"existing","control":"time","labelKey":"settingsCenterRow_notifications_followTime","aliases":["时间","clock"],"gate":"member","deliveryState":"connected"},
  {"id":"notifications.routine","section":"notifications","scope":"member","status":"existing","control":"switch","labelKey":"settingsCenterRow_notifications_routine","aliases":["作息","routine"],"gate":"member","deliveryState":"connected"},
  {"id":"notifications.routineMode","section":"notifications","scope":"member","status":"existing","control":"select","labelKey":"settingsCenterRow_notifications_routineMode","aliases":["起床","就寝","sleep"],"gate":"member","deliveryState":"connected"},
  {"id":"notifications.doseRules","section":"notifications","scope":"member","status":"existing","control":"action","labelKey":"settingsCenterRow_notifications_doseRules","aliases":["用药","服药","dose"],"gate":"member","deliveryState":"connected"},
  {"id":"notifications.preview","section":"notifications","scope":"member","status":"existing","control":"action","labelKey":"settingsCenterRow_notifications_preview","aliases":["试发","通知","test"],"gate":"explicit","deliveryState":"connected"},
  {"id":"notifications.retry","section":"notifications","scope":"member","status":"existing","control":"action","labelKey":"settingsCenterRow_notifications_retry","aliases":["重试","调度","sync"],"gate":"member","deliveryState":"connected"},
  {"id":"data.memberBackup","section":"data","scope":"member","status":"existing","control":"action","labelKey":"settingsCenterRow_data_memberBackup","aliases":["备份","backup"],"gate":"member+backup-password","deliveryState":"connected"},
  {"id":"data.memberExport","section":"data","scope":"member","status":"existing","control":"action","labelKey":"settingsCenterRow_data_memberExport","aliases":["导出","export"],"gate":"member+confirm","deliveryState":"connected"},
  {"id":"data.familyBackup","section":"data","scope":"account","status":"existing","control":"action","labelKey":"settingsCenterRow_data_familyBackup","aliases":["家庭备份","恢复","family backup"],"gate":"family-menu+backup-password","deliveryState":"connected"},
  {"id":"data.cabinetBackup","section":"data","scope":"account","status":"existing","control":"action","labelKey":"settingsCenterRow_data_cabinetBackup","aliases":["药箱","cabinet backup"],"gate":"family-menu+backup-password","deliveryState":"connected"},
  {"id":"data.recovery","section":"data","scope":"account","status":"existing","control":"action","labelKey":"settingsCenterRow_data_recovery","aliases":["恢复","副本","restore"],"gate":"family-menu+backup-password","deliveryState":"connected"},
  {"id":"data.storage","section":"data","scope":"account","status":"new","control":"status","labelKey":"settingsCenterRow_data_storage","aliases":["存储","空间","storage"],"gate":"family-menu","deliveryState":"connected"},
  {"id":"data.lastBackup","section":"data","scope":"member","status":"new","control":"status","labelKey":"settingsCenterRow_data_lastBackup","aliases":["备份时间","last backup"],"gate":"member","deliveryState":"connected"},
  {"id":"data.verifyBackup","section":"data","scope":"account","status":"new","control":"action","labelKey":"settingsCenterRow_data_verifyBackup","aliases":["完整性","verify"],"gate":"family-menu+backup-password","deliveryState":"connected"},
  {"id":"data.clearCache","section":"data","scope":"local","status":"new","control":"action","labelKey":"settingsCenterRow_data_clearCache","aliases":["缓存","cache"],"gate":"explicit","deliveryState":"deferred"},
  {"id":"devices.offlineImport","section":"devices","scope":"account","status":"existing","control":"action","labelKey":"settingsCenterRow_devices_offlineImport","aliases":["导入","hdi","import"],"gate":"family-menu","deliveryState":"connected"},
  {"id":"devices.receipts","section":"devices","scope":"member","status":"existing","control":"action","labelKey":"settingsCenterRow_devices_receipts","aliases":["来源","收据","receipt"],"gate":"member","deliveryState":"connected"},
  {"id":"devices.bindings","section":"devices","scope":"account","status":"candidate","control":"action","labelKey":"settingsCenterRow_devices_bindings","aliases":["手机","设备","绑定","device"],"gate":"family-menu","deliveryState":"candidate"},
  {"id":"devices.ocrStatus","section":"devices","scope":"local","status":"new","control":"status","labelKey":"settingsCenterRow_devices_ocrStatus","aliases":["ocr","识别","模型"],"gate":"none","deliveryState":"connected"},
  {"id":"devices.ocrAccel","section":"devices","scope":"local","status":"reserved","control":"select","labelKey":"settingsCenterRow_devices_ocrAccel","aliases":["CPU","GPU","加速","acceleration"],"gate":"explicit","deliveryState":"deferred"},
  {"id":"devices.ocrTest","section":"devices","scope":"local","status":"new","control":"action","labelKey":"settingsCenterRow_devices_ocrTest","aliases":["识别","自检","OCR"],"gate":"explicit","deliveryState":"connected"},
  {"id":"reference.browse","section":"reference","scope":"local","status":"existing","control":"action","labelKey":"settingsCenterRow_reference_browse","aliases":["医学参考","资料","reference"],"gate":"none","deliveryState":"connected"},
  {"id":"reference.status","section":"reference","scope":"local","status":"existing","control":"status","labelKey":"settingsCenterRow_reference_status","aliases":["参考库","版本","reference version"],"gate":"none","deliveryState":"connected"},
  {"id":"reference.check","section":"reference","scope":"local","status":"existing","control":"action","labelKey":"settingsCenterRow_reference_check","aliases":["参考更新","reference update"],"gate":"explicit","deliveryState":"connected"},
  {"id":"reference.install","section":"reference","scope":"local","status":"existing","control":"action","labelKey":"settingsCenterRow_reference_install","aliases":["安装资料","reference install"],"gate":"explicit","deliveryState":"connected"},
  {"id":"reference.rollback","section":"reference","scope":"local","status":"existing","control":"action","labelKey":"settingsCenterRow_reference_rollback","aliases":["回滚","rollback"],"gate":"explicit","deliveryState":"connected"},
  {"id":"update.version","section":"update","scope":"local","status":"existing","control":"status","labelKey":"settingsCenterRow_update_version","aliases":["程序","版本","version"],"gate":"none","deliveryState":"connected"},
  {"id":"update.check","section":"update","scope":"local","status":"candidate","control":"action","labelKey":"settingsCenterRow_update_check","aliases":["更新","检查","update","check"],"gate":"signed-out+explicit","deliveryState":"candidate"},
  {"id":"update.download","section":"update","scope":"local","status":"candidate","control":"action","labelKey":"settingsCenterRow_update_download","aliases":["下载更新","download"],"gate":"signed-out+explicit","deliveryState":"candidate"},
  {"id":"update.install","section":"update","scope":"local","status":"candidate","control":"action","labelKey":"settingsCenterRow_update_install","aliases":["升级","安装","重启","install"],"gate":"signed-out+confirm","deliveryState":"candidate"},
  {"id":"update.lastAttempt","section":"update","scope":"local","status":"existing","control":"status","labelKey":"settingsCenterRow_update_lastAttempt","aliases":["更新结果","失败","history"],"gate":"none","deliveryState":"connected"},
  {"id":"update.channel","section":"update","scope":"local","status":"reserved","control":"status","labelKey":"settingsCenterRow_update_channel","aliases":["渠道","频率","channel"],"gate":"none","deliveryState":"connected"},
  {"id":"about.identity","section":"about","scope":"local","status":"new","control":"status","labelKey":"settingsCenterRow_about_identity","aliases":["关于","版本","build"],"gate":"none","deliveryState":"connected"},
  {"id":"about.project","section":"about","scope":"local","status":"new","control":"action","labelKey":"settingsCenterRow_about_project","aliases":["GitHub","主页","project"],"gate":"explicit","deliveryState":"connected"},
  {"id":"about.privacy","section":"about","scope":"local","status":"reserved","control":"action","labelKey":"settingsCenterRow_about_privacy","aliases":["隐私声明","privacy"],"gate":"none","deliveryState":"draft"},
  {"id":"about.terms","section":"about","scope":"local","status":"reserved","control":"action","labelKey":"settingsCenterRow_about_terms","aliases":["协议","license"],"gate":"none","deliveryState":"draft"},
  {"id":"about.medical","section":"about","scope":"local","status":"reserved","control":"action","labelKey":"settingsCenterRow_about_medical","aliases":["医疗声明","disclaimer"],"gate":"none","deliveryState":"draft"},
  {"id":"about.notices","section":"about","scope":"local","status":"new","control":"action","labelKey":"settingsCenterRow_about_notices","aliases":["第三方","开源","license"],"gate":"none","deliveryState":"draft"},
  {"id":"about.selfTest","section":"about","scope":"local","status":"new","control":"action","labelKey":"settingsCenterRow_about_selfTest","aliases":["自检","WebView2","diagnostics"],"gate":"explicit","deliveryState":"connected"},
  {"id":"about.errors","section":"about","scope":"local","status":"new","control":"action","labelKey":"settingsCenterRow_about_errors","aliases":["错误码","error"],"gate":"none","deliveryState":"connected"},
  {"id":"about.diagnostics","section":"about","scope":"local","status":"new","control":"action","labelKey":"settingsCenterRow_about_diagnostics","aliases":["日志","诊断","diagnostic"],"gate":"explicit-confirm","deliveryState":"connected"}
]

const p4Rows:readonly SettingDescriptor[]=[{"id":"weather.preferences","section":"weather","scope":"local","status":"candidate","deliveryState":"candidate","control":"editor","labelKey":"settingsCenterRow_weather_preferences","aliases":["天气","环境","城市","定位","预警","weather","city","location","alert"],"gate":"p4-config"},{"id":"ai.services","section":"ai","scope":"account","status":"candidate","deliveryState":"candidate","control":"editor","labelKey":"settingsCenterRow_ai_services","aliases":["模型","服务","密钥","model","API","key","AI","preset"],"gate":"p4-config"},{"id":"privacy.p4Pause","section":"privacy","scope":"local","status":"candidate","deliveryState":"candidate","control":"editor","labelKey":"settingsCenterRow_privacy_p4Pause","aliases":["联网","暂停","隐私","pause","network","P4"],"gate":"p4-config"}]
for(const row of [...descriptors,...p4Rows]){Object.freeze(row.aliases);Object.freeze(row)}
Object.freeze(descriptors)

function allowed(d:SettingDescriptor,c:SettingCapability):boolean{
 if(d.scope==='member'&&!c.signedIn)return false
 if(d.scope==='account'&&!c.signedIn&&!c.familyReady)return false
 if(d.scope==='private'&&!c.signedIn)return false
 if(d.id==='privacy.privateCredentials')return c.privateEntry
 if(d.id==='devices.bindings')return c.r3Candidate
 if(d.id==='update.check'||d.id==='update.download'||d.id==='update.install')return c.programUpdates
 if(d.id==='reference.check'||d.id==='reference.install')return c.referenceConfigured
 if(d.id==='reference.rollback')return c.referenceConfigured||c.referenceRollbackAvailable===true
 return true
}
export function visibleSettings(caps:SettingCapability):readonly SettingDescriptor[]{
 return (caps.signedIn && caps.p4SettingsCandidate===true ? [...descriptors,...p4Rows] : descriptors).filter(d=>allowed(d,caps))
}
export function normalizeSettingsQuery(query:string):string{
 return query.normalize('NFKC').trim().toLowerCase().replace(/\s+/gu,' ')
}
export function findSettings(query:string,locale:'zh'|'en',caps:SettingCapability):readonly SettingDescriptor[]{
 const text=normalizeSettingsQuery(query)
 if(!text)return []
 const terms=text.split(' ')
 return visibleSettings(caps).filter(d=>{
  const title=copy[d.labelKey]
  const section=copy['settingsCenterSection_'+d.section]
  const search=normalizeSettingsQuery([title?.[locale==='zh'?0:1],...(title??[]),...(section??[]),...d.aliases].join(' '))
  return terms.every(term=>search.includes(term))
 })
}
/** A presentation guard only. Actual invocation still requires native permission.
 * Separate grants are deliberately not represented as a UI boolean.
 */
export function canOpenExisting(item:SettingDescriptor|undefined,caps:SettingCapability):boolean{
 if(!item||!descriptors.includes(item)||!allowed(item,caps))return false
 if(item.status!=='existing'&&item.status!=='candidate')return false
 if(item.scope==='private'||item.control==='status')return false
 if(item.scope==='account'&&!caps.familyReady)return false
 if(item.gate.startsWith('signed-out')&&(caps.signedIn||caps.familyReady))return false
 return true
}
