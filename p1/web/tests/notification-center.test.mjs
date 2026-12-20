import assert from 'node:assert/strict'
import test from 'node:test'
import {fileURLToPath} from 'node:url'
import {createServer} from 'vite'
import {createSSRApp,h} from 'vue'
import {renderToString} from 'vue/server-renderer'
import {createI18n} from 'vue-i18n'

test('only rejected banners show a warning in the inbox, in both locales',async()=>{
 const root=fileURLToPath(new URL('..',import.meta.url))
 const server=await createServer({root,server:{middlewareMode:true,hmr:false},optimizeDeps:{noDiscovery:true,include:[]},appType:'custom'})
 try{
  const [{default:Center},{messages}]=await Promise.all([
   server.ssrLoadModule('/src/NotificationCenter.vue'),server.ssrLoadModule('/src/messages.ts'),
  ])
  const at=Date.now()
  for(const locale of ['zh','en']){
   const app=createSSRApp({render:()=>h(Center,{
    agenda:[],agendaError:false,items:[
     {key:'failed',kind:'follow',at,bannerFailed:true},
     {key:'normal',kind:'wake',at,bannerFailed:false},
    ],token:'synthetic',bannerOpen:0,privateMode:false,
   })})
   app.use(createI18n({legacy:false,locale,messages}))
   const html=await renderToString(app)
   assert.equal(html.match(/data-test="banner-failed"/g)?.length,1)
   assert.ok(html.includes(locale==='zh'?'Windows 未接受横幅通知':'Windows did not accept the banner'))
  }
 }finally{await server.close()}
})
