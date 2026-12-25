<script setup lang="ts">
import {computed,onBeforeUnmount,onMounted,ref,watch} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {useI18n} from 'vue-i18n'
import {useP4Panel} from './p4-panel-state'
import {hostReceipt,keyReceipt,readWeatherCredential,validWeatherHost,validWeatherKey,type WeatherCredentialProvider,type WeatherCredentialProfile} from './p4-weather-credentials'
const props=defineProps<{token:string,provider:WeatherCredentialProvider,readGeneration:()=>number,disabled?:boolean}>()
const emit=defineEmits<{lock:[],publishing:[value:boolean]}>()
const {locale,t}=useI18n(),{busy,error,saved,needsRead,fresh,run,clearNotice}=useP4Panel(props,emit)
const w=computed(()=>locale.value==='zh'?{
 title:'天气服务凭据',candidate:'仅本机账户配置候选，尚未接通天气服务。保存 Host 或 Key 不会调用供应商、测试连通性或产生天气请求。',
 store:'API Key 由 Windows 凭据存储管理；输入提交后立即清除，不显示已保存的值。来源选择不复制或迁移 Key。',host:'专属 API Host',hostHint:'从和风天气控制台复制专属主机名，仅填写小写 DNS 主机，不含 https://、路径或端口。',fixed:'固定 Host',bound:'已保存 Host',none:'未配置',hostSave:'保存 Host',version:'主机配置版本',keyVersion:'凭据版本',key:'API Key',keyNone:'未绑定凭据',keyBound:'凭据已绑定（未验证）',cleanup:'凭据回收尚未确认，先重试撤销/清理。',needsRevoke:'凭据状态不一致，需要撤销。',revokeFirst:'更换 Host 前须撤销旧凭据并确认回收。',bind:'绑定 Key',replace:'替换 Key',revoke:'撤销本机 Key',retry:'重试撤销/清理',confirm:'确认移除本机绑定？供应商账户及其 API Key 本身不受影响。',confirmRevoke:'确认撤销',saved:'本机配置回执已确认，尚未验证供应商。',keyInvalid:'Key 只接受 1–128 个 ASCII 字母或数字，不含空格、标点或控制字符；输入已清除，请重新填写。'
}:{
 title:'Weather service credentials',candidate:'Local account configuration candidate only. Weather services are not connected. Saving a host or key does not call the provider, test connectivity or fetch weather.',
 store:'Keys use Windows Credential Manager. Input clears on submission; saved values are never displayed. Switching sources does not copy or migrate keys.',host:'Assigned API host',hostHint:'Use the bare lower-case hostname from the QWeather console; no scheme, path or port.',fixed:'Fixed host',bound:'Saved host',none:'Not configured',hostSave:'Save host',version:'Host configuration revision',keyVersion:'Credential revision',key:'API key',keyNone:'No credential bound',keyBound:'Credential bound (unverified)',cleanup:'Credential cleanup not confirmed. Retry revoke/cleanup first.',needsRevoke:'Credential state inconsistent; revoke it first.',revokeFirst:'Revoke the old credential and confirm cleanup before changing host.',bind:'Bind key',replace:'Replace key',revoke:'Revoke local key',retry:'Retry revoke/cleanup',confirm:'Remove this local binding? The provider account and its API key itself are not affected.',confirmRevoke:'Confirm revoke',saved:'Local configuration receipt confirmed. Provider not verified.',keyInvalid:'Use 1–128 ASCII letters or digits without spacing, punctuation or control characters. Input was cleared; enter the key again.'
})
const provider=props.provider,profile=ref<WeatherCredentialProfile|null>(null),draft=ref(''),keyInput=ref<HTMLInputElement>(),confirm=ref(false),invalidKey=ref(false)
const guarded=computed(()=>!!profile.value&&(profile.value.hasKey||profile.value.cleanupPending||profile.value.needsRevoke))
const dirty=computed(()=>!!profile.value&&(profile.value.revision===0||draft.value!==(profile.value.host??'')))
const inactive=computed(()=>busy.value||needsRead.value||props.disabled===true)
function clearSecret(){if(keyInput.value)keyInput.value.value=''}
function clearDraftKey(){clearSecret();confirm.value=false;invalidKey.value=false;clearNotice()}
function accept(v:WeatherCredentialProfile|null){clearSecret();confirm.value=false;invalidKey.value=false;profile.value=v;draft.value=v?.host??''}
function load(){
 clearSecret();confirm.value=false;invalidKey.value=false
 void run(false,async n=>{
  const v=await readWeatherCredential(provider,()=>invoke('p4_weather_credentials_available'),()=>invoke('p4_weather_credential',{token:props.token,provider}))
  if(fresh(n))accept(v)
 })
}
function saveHost(){
 const before=profile.value,host=draft.value
 clearDraftKey()
 if(!before||inactive.value||guarded.value||!dirty.value||!validWeatherHost(provider,host))return
 void run(true,async n=>{
  const raw=await invoke('p4_save_weather_credential_host',{token:props.token,provider,expectedRevision:before.revision,host})
  if(fresh(n))accept(hostReceipt(raw,before,host))
 })
}
function changeKey(revoke:boolean){
 const before=profile.value
 // Never v-model or persist a secret. Extract only for the one IPC; clear even on rejection.
 const input=keyInput.value,key=revoke?'':input?.value??''
 clearSecret();confirm.value=false;invalidKey.value=false
 if(!before||before.revision===0||inactive.value||dirty.value||revoke&&!guarded.value||!revoke&&(before.cleanupPending||before.needsRevoke))return
 if(!revoke&&!validWeatherKey(key)){invalidKey.value=true;return}
 const args={token:props.token,provider,expectedRevision:before.revision,expectedKeyRevision:before.keyRevision}
 void run(true,async n=>{
  const raw=revoke?await invoke('p4_revoke_weather_credential_key',args):await invoke('p4_save_weather_credential_key',{...args,key})
  if(fresh(n))accept(keyReceipt(raw,before,!revoke))
 })
}
watch(()=>[props.disabled,props.token,props.provider,props.readGeneration()] as const,()=>{clearSecret();confirm.value=false;invalidKey.value=false},{flush:'sync'})
onMounted(load)
onBeforeUnmount(clearSecret)
</script>
<template>
 <section v-if="profile||error" class="weather-credentials" data-test="weather-credentials" :aria-label="w.title">
  <h4>{{w.title}}</h4><p>{{w.candidate}} {{w.store}}</p>
  <template v-if="profile">
   <dl class="receipt">
    <div><dt>{{w.bound}}</dt><dd data-test="weather-credential-host">{{profile.revision===0?w.none:profile.host}}</dd></div>
    <div><dt>{{w.version}}</dt><dd>{{profile.revision}}</dd></div>
    <div><dt>{{w.keyVersion}}</dt><dd>{{profile.keyRevision}}</dd></div>
   </dl>
   <p data-test="weather-key-status" :data-state="profile.cleanupPending?'cleanupPending':profile.needsRevoke?'needsRevoke':profile.hasKey?'bound':'empty'">{{profile.cleanupPending?w.cleanup:profile.needsRevoke?w.needsRevoke:profile.hasKey?w.keyBound:w.keyNone}}</p>
   <form @submit.prevent="saveHost">
    <label v-if="provider==='qweather'">{{w.host}}<input v-model="draft" data-test="weather-host-input" type="text" autocomplete="off" autocapitalize="off" spellcheck="false" maxlength="253" :disabled="inactive||guarded" @input="clearDraftKey"></label>
    <div v-else>{{w.fixed}}: <b>api.weatherapi.com</b></div>
    <p v-if="provider==='qweather'">{{w.hostHint}}</p>
    <p v-if="guarded">{{w.revokeFirst}}</p>
    <div class="p4-actions">
     <button type="submit" class="sc-action" data-test="weather-host-save" :disabled="inactive||guarded||!dirty||!validWeatherHost(provider,draft)">{{w.hostSave}}</button>
     <button v-if="dirty&&profile.revision>0&&!guarded" class="sc-action" type="button" :disabled="inactive" @click="draft=profile.host??'';clearDraftKey()">{{t('p4Discard')}}</button>
    </div>
   </form>
   <form v-if="profile.revision>0&&!dirty&&!needsRead&&!profile.cleanupPending&&!profile.needsRevoke&&!confirm" @submit.prevent="changeKey(false)">
    <!-- One overflow character is deliberate: do not truncate an invalid pasted key into a valid 128-character one. -->
    <label>{{w.key}}<input ref="keyInput" data-test="weather-key-input" type="password" autocomplete="new-password" autocapitalize="off" spellcheck="false" maxlength="129" :disabled="inactive" @input="invalidKey=false" required></label>
    <button class="sc-action" type="submit" data-test="weather-key-save" :disabled="inactive">{{profile.hasKey?w.replace:w.bind}}</button>
   </form>
   <p v-if="invalidKey" role="alert">{{w.keyInvalid}}</p>
   <div v-if="guarded&&!confirm" class="p4-actions"><button type="button" class="sc-action" data-test="weather-key-revoke" :disabled="inactive" @click="clearSecret();confirm=true">{{profile.cleanupPending?w.retry:w.revoke}}</button></div>
   <div v-if="confirm" class="revoke-confirm">
    <p>{{w.confirm}}</p>
    <button type="button" class="sc-action" data-test="weather-key-confirm-revoke" :disabled="inactive" @click="changeKey(true)">{{w.confirmRevoke}}</button>
    <button type="button" class="sc-action" :disabled="inactive" @click="confirm=false">{{t('p4Cancel')}}</button>
   </div>
   <p v-if="saved" role="status" data-test="weather-credential-saved">{{profile.cleanupPending?w.cleanup:w.saved}}</p>
   <p v-if="busy" role="status">{{t('p4Busy')}}</p>
  </template>
  <p v-if="error" role="alert">{{t(error)}} {{t('p4Reconcile')}}</p>
  <button v-if="needsRead" type="button" class="sc-action" data-test="weather-credential-reload" :disabled="busy||disabled" @click="load">{{t('reload')}}</button>
 </section>
</template>
<style scoped>
.weather-credentials,.weather-credentials form,.receipt,.revoke-confirm{display:grid;min-width:0;gap:8px;align-content:start;overflow-wrap:anywhere}
.weather-credentials{border:1px solid var(--edge);border-radius:10px;background:var(--card);padding:12px}
h4,p,dl,dd{margin:0}
p,dt{color:var(--muted);line-height:1.5}
.receipt{grid-template-columns:repeat(auto-fit,minmax(min(100%,8rem),1fr))}
.receipt>div{background:var(--sub);padding:8px;border-radius:8px}
dt{font-size:.82em}
dd{font-variant-numeric:tabular-nums}
label{display:grid;gap:6px}
input{width:100%;min-width:0;max-width:100%}
button{width:fit-content;max-width:100%;white-space:normal}
</style>
