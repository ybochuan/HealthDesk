import {defineConfig} from "vite"
import vue from "@vitejs/plugin-vue"
import {cpSync} from 'node:fs'
export default defineConfig({plugins:[vue(),{
 name:'offline-pdf-resources',apply:'build',
 closeBundle(){
  for(const dir of ['cmaps','standard_fonts'])cpSync('node_modules/pdfjs-dist/'+dir,'dist/'+dir,{recursive:true})
 }
}],define:{__VUE_I18N_LEGACY_API__:false,__INTLIFY_PROD_DEVTOOLS__:false},build:{target:'es2022'}})
