// CI-only preload, never built into HealthDesk. Observe the actual settings smoke
// without changing app arguments, policy, timeout, assertions, or test namespace.
'use strict'
const cp = require('node:child_process')
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')
const originalSpawn = cp.spawn
const expectedExe = path.resolve(process.argv[2] || '')
let observed = false
function emit(kind, value) {
  console.log('[HD S4 launch] ' + kind + ' ' + JSON.stringify(value))
}
function snapshot(pid, id, port, label) {
  const root = path.join(os.tmpdir(), 'healthdesk-e2e-' + id)
  emit(label, { root: fs.existsSync(root), accounts: fs.existsSync(path.join(root, 'accounts')), webviewProfile: fs.existsSync(root + '-wv') })
  // Restrict output to process metadata for this synthetic test. No full
  // command lines, environmental secrets, account files or network payloads.
  const command = [
    '$ErrorActionPreference="Stop"',
    '$appPid=' + pid,
    '$port=' + port,
    '$marker="' + id + '"',
    '$all=@(Get-CimInstance Win32_Process)',
    '$ids=@($appPid)',
    'for($i=0;$i -lt 8;$i++){ $next=@($all | Where-Object { $_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids } | ForEach-Object ProcessId); if(!$next.Count){break}; $ids+= $next }',
    '$related=@($all | Where-Object { $_.ProcessId -in $ids -or ($_.Name -eq "msedgewebview2.exe" -and $_.CommandLine -and $_.CommandLine.Contains($marker)) })',
    '$rows=@($related | ForEach-Object { $cmd=[string]$_.CommandLine; [pscustomobject]@{name=$_.Name; pid=$_.ProcessId; parent=$_.ParentProcessId; session=$_.SessionId; debugArg=$cmd.Contains("--remote-debugging-port"); requestedPort=$cmd.Contains("--remote-debugging-port=$port"); testProfile=$cmd.Contains($marker); runtimeVersion=if($_.Name -eq "msedgewebview2.exe" -and $_.ExecutablePath){ (Get-Item -LiteralPath $_.ExecutablePath).VersionInfo.ProductVersion }else{$null} } })',
    '$listeners=@(Get-NetTCPConnection -LocalPort $port -ErrorAction SilentlyContinue | Where-Object State -eq Listen | Select-Object LocalAddress,LocalPort,OwningProcess)',
    '[pscustomobject]@{runnerSession=(Get-Process -Id $PID).SessionId; processes=$rows; listeners=$listeners} | ConvertTo-Json -Depth 5 -Compress'
  ].join('; ')
  cp.execFile('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', command], {windowsHide:true, timeout:8000, maxBuffer:128*1024}, (err, stdout) => {
    if (err) emit(label + '-process-query', { code: String(err.code || 'failed') })
    else {
      try { emit(label + '-process-query', JSON.parse(stdout.trim())) }
      catch { emit(label + '-process-query', { invalidJson: true }) }
    }
  })
}
cp.spawn = function(file, args, options) {
  const child = originalSpawn.apply(this, arguments)
  const launchEnv = options && options.env
  const id = launchEnv && launchEnv.HEALTHDESK_TEST_ID
  const match = launchEnv && String(launchEnv.WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS || '').match(/--remote-debugging-port=(\d+)/)
  if (observed || typeof file !== 'string' || path.resolve(file) !== expectedExe || !/^[a-f0-9]{32}$/i.test(id || '') || !match) return child
  observed = true
  const port = Number(match[1])
  emit('spawn', {pid: child.pid || null, testNamespace: true, loopback: String(launchEnv.WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS).includes('--remote-debugging-address=127.0.0.1'), dataFolderMatches: String(launchEnv.WEBVIEW2_USER_DATA_FOLDER).endsWith(id + '-wv'), port})
  let stdoutBytes=0, stderrBytes=0
  child.stdout?.on('data', data=>{stdoutBytes+=data.length})
  child.stderr?.on('data', data=>{
    stderrBytes+=data.length
    // Only extract fixed error identifiers (no paths, credentials, values, or full text).
    const text=String(data)
    const codes=text.match(/\b(?:app|alert|session|storage|auth)\.[A-Za-z][A-Za-z0-9_]{1,80}\b/g)||[]
    if(codes.length)emit('native-error-codes',[...new Set(codes)].slice(0,10))
    emit('native-stderr',{bytes:data.length, panic:/panicked at|panic:/.test(text), webview:/webview2/i.test(text)})
  })
  child.on('error', err=>emit('spawn-error',{code:String(err.code||'unknown')}))
  child.on('exit', (code,signal)=>emit('exit',{code,signal,stdoutBytes,stderrBytes}))
  if(Number.isSafeInteger(child.pid)&&child.pid>0) {
    for(const [ms,label] of [[3000,'3s'],[13000,'13s'],[30000,'30s']]){
      const timer=setTimeout(()=>{if(child.exitCode===null)snapshot(child.pid,id,port,label)},ms)
      child.once('exit',()=>clearTimeout(timer));timer.unref()
    }
  }
  return child
}
