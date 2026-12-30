import 'tdesign-vue-next/es/style/index.css'
import '/src/base.css'
import '/src/app.css'
import '/src/v2.css'
import Preview from '/src/TcxPreview.vue'
import {messages} from '/src/messages.ts'
import {createApp} from 'vue'
import {createI18n} from 'vue-i18n'
document.documentElement.className=location.hash.slice(1)
createApp(Preview,{events:[],records:[],member:'Synthetic',token:'fixture',refresh:async()=>true})
.use(createI18n({legacy:false,locale:location.search.slice(1),messages})).mount('#root')
