import {build} from 'vite'
import vue from '@vitejs/plugin-vue'
import {execFileSync} from 'node:child_process'
import {mkdirSync,writeFileSync} from 'node:fs'
import {resolve} from 'node:path'

const out=resolve('../../.p0/hk2')
mkdirSync(out,{recursive:true})
const library=JSON.parse(execFileSync('python',['-B','hk2/project.py'],{encoding:'utf8'}))
const result=await build({
  configFile:false,publicDir:false,plugins:[vue()],
  define:{'process.env.NODE_ENV':'"production"',__LIBRARY__:JSON.stringify(library)},
  build:{write:false,target:'es2022',lib:{entry:resolve('hk2/main.ts'),name:'HK2',formats:['iife']}}
})
for(const file of result.flatMap(r=>r.output)){
  writeFileSync(resolve(out,file.type==='chunk'?'app.js':'app.css'),file.type==='chunk'?file.code:file.source)
}
writeFileSync(resolve(out,'index.html'),`<!doctype html><html lang="zh"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'self'; script-src 'self'; img-src data:; base-uri 'none'; form-action 'none'">
<title>HealthDesk · HK2</title><link rel="stylesheet" href="app.css"></head>
<body><div id="app"></div><script src="app.js"></script></body></html>`)
console.log('HK1 SHA256',library.hash)
