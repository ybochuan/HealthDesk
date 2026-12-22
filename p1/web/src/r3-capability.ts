// A build capability, not a session grant or a claim about an attached phone.
// Older native shells may not register this IPC. Never infer it from storage.
export async function readR3Capability(call:(command:string)=>Promise<unknown>):Promise<boolean>{
 try { return await call('device_candidate_enabled')===true } catch { return false }
}
