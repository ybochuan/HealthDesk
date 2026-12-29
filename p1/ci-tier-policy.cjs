// This policy may defer work only on an unmergeable draft. Unknown inputs select every lane.
'use strict'
const fs=require('node:fs'),{execFileSync}=require('node:child_process')
const full=['web-contract','rust-default','candidate-isolated','candidate-p4','release-verify']
const allowed=new Map([['README.md','docs'],['README.en.md','docs'],['design/v2/style.css','design'],['design/v2/pages.css','design']])
const sha=/^[a-f0-9]{40}$/
function expected(tier){
 if(tier==='full') return [...full]
 if(tier==='docs') return []
 if(tier==='design') return ['web-contract']
 throw new Error('unknown CI tier')
}
function rawTier(buf){
 if(!Buffer.isBuffer(buf)||!buf.length||buf.length>32768||buf.at(-1)!==0)return 'full'
 // latin1 preserves every raw byte. Only exact ASCII names in allowed can match.
 const fields=buf.toString('latin1').slice(0,-1).split('\0')
 if(fields.length%2||fields.length>256)return 'full'
 let tier='docs'
 for(let i=0;i<fields.length;i+=2){
  if(!/^:100644 100644 [a-f0-9]{40} [a-f0-9]{40} M$/.test(fields[i]))return 'full'
  const lane=allowed.get(fields[i+1]);if(!lane)return 'full'
  if(lane==='design')tier=lane
 }
 return tier
}
function eventTier(kind,event,current,cwd){
 const pr=event?.pull_request,base=pr?.base?.sha,head=pr?.head?.sha
 if(kind!=='pull_request'||pr?.draft!==true||pr?.base?.ref!=='main'||
    !['opened','reopened','synchronize','converted_to_draft'].includes(event?.action)||
    ![base,head,current].every(x=>typeof x==='string'&&sha.test(x)))return 'full'
 const git=(...args)=>execFileSync('git',args,{cwd,maxBuffer:1<<20,stdio:['ignore','pipe','pipe']})
 try{
  const identity=git('rev-parse','HEAD').toString().trim()
  const parents=git('show','-s','--format=%P',current).toString().trim()
  if(identity!==current||parents!==base+' '+head)return 'full'
  const roots=git('merge-base','--all',base,head).toString().trim()
  if(!sha.test(roots))return 'full'
  const diff=(from,to)=>rawTier(git('diff','--raw','-z','--no-renames','--no-ext-diff','--no-textconv','--abbrev=40',from,to,'--'))
  const sides=[diff(roots,head),diff(base,current)]
  return sides.includes('full')?'full':sides.includes('design')?'design':'docs'
 }catch{return 'full'}
}
module.exports={rawTier,eventTier,expected}
if(require.main===module){
 let tier='full'
 try{tier=eventTier(process.env.GITHUB_EVENT_NAME,JSON.parse(fs.readFileSync(process.env.GITHUB_EVENT_PATH,'utf8')),process.env.GITHUB_SHA,process.cwd())}catch{}
 process.stdout.write(tier+'\n')
}
