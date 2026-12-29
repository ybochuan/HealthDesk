import {createApp,ref,h} from 'vue'
import type {Library} from './catalog.ts'
import Reader from './Reader.vue'
declare const __LIBRARY__:Library

// Standalone fixture host only. The production entry never imports this module.
const revoked=ref(false), generation=ref(0)
window.addEventListener('hk-withdraw',()=>{revoked.value=true})
let fail=false
function failRead(){const current=fail;fail=false;return current}
window.addEventListener('hk-fail-next',()=>{fail=true})
window.addEventListener('hk-reset',()=>{fail=false;generation.value++})
createApp({render:()=>h(Reader,{library:__LIBRARY__,failRead,revoked:revoked.value,key:generation.value})}).mount('#app')
