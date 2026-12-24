import {ref,onBeforeUnmount} from 'vue'
import {presentError} from './errors'
// The host keys the panel by token and purpose. Never show old receipts after a lock,
// member transition, unmount, selection change or superseding request.
export function useP4Panel(props:{token:string,readGeneration:()=>number},emit:{(e:'lock'):void;(e:'publishing',v:boolean):void}){
 const token=props.token,gen=props.readGeneration(),busy=ref(false),error=ref(''),saved=ref(false),needsRead=ref(false)
 let alive=true,task=0
 const fresh=(n:number)=>alive&&props.token===token&&gen===props.readGeneration()&&task===n
 async function run(write:boolean,action:(n:number)=>Promise<void>){
  if(!fresh(task)||busy.value||write&&needsRead.value)return
  const n=++task;busy.value=true;error.value='';saved.value=false
  if(write)emit('publishing',true)
  try{await action(n);if(fresh(n)){needsRead.value=false;saved.value=write}}
  catch(e){if(fresh(n)){const info=presentError(e);needsRead.value=true;error.value=info.messageKey;if(info.ui==='lock')emit('lock')}}
  finally{if(fresh(n)){busy.value=false;if(write)emit('publishing',false)}}
 }
 function clearNotice(){error.value='';saved.value=false}
 onBeforeUnmount(()=>{alive=false;task++;if(busy.value)emit('publishing',false)})
 return {busy,error,saved,needsRead,fresh,run,clearNotice}
}
