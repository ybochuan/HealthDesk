import 'tdesign-vue-next/es/style/index.css'
import {createApp} from 'vue'
import {createI18n} from 'vue-i18n'
import App from './App.vue'
import {messages} from './messages'
import './base.css'
import './app.css'
import './v2.css'
const i18n=createI18n({legacy:false,locale:localStorage.getItem('lang')==='en'?'en':'zh',fallbackLocale:'zh',messages})
createApp(App).use(i18n).mount('#root')