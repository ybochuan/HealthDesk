const assert = require('node:assert/strict')
const { readFileSync } = require('node:fs')
const { test } = require('node:test')
const base = require('./core/tauri.conf.json')
const candidate = require('./core/tauri.updater-candidate.conf.json')

test('only the candidate identity can build the signed x64 NSIS updater', () => {
  assert.equal(base.bundle.active, false)
  assert.notEqual(base.identifier, candidate.identifier)
  assert.notEqual(base.productName, candidate.productName)
  assert.deepEqual(
    [candidate.identifier, candidate.mainBinaryName],
    ['dev.healthdesk.updatercandidate', 'HealthDesk-Updater-Candidate'],
  )
  assert.equal(candidate.bundle.active, true)
  assert.deepEqual(candidate.bundle.targets, ['nsis'])
  assert.equal(candidate.bundle.createUpdaterArtifacts, true)
  assert.deepEqual(candidate.bundle.windows.webviewInstallMode, { type: 'offlineInstaller' })
  assert.equal(candidate.bundle.windows.nsis.installMode, 'currentUser')
  assert.equal(candidate.bundle.windows.allowDowngrades, false)
  assert.deepEqual(candidate.plugins.updater, { requireSignedVersion: true, windows: { installMode: 'passive' } })
})

test('the opt-in entry point neither runs the installer nor contains a signing credential', () => {
  const script = readFileSync(`${__dirname}/package-updater-candidate.ps1`, 'utf8')
  assert.match(script, /x86_64-pc-windows-msvc/)
  assert.match(script, /app-updater/)
  assert.match(script, /HEALTHDESK_APP_UPDATE_ENDPOINT/)
  assert.match(script, /HEALTHDESK_APP_UPDATE_PUBLIC_KEY/)
  assert.match(script, /TAURI_SIGNING_PRIVATE_KEY/)
  assert.doesNotMatch(script, /Start-Process|-----BEGIN .*PRIVATE KEY-----|Invoke-WebRequest/)
})

test('the provisional dependency lock does not replace the daily manifest or lock', () => {
  const script = readFileSync(`${__dirname}/package-updater-candidate.ps1`, 'utf8')
  assert.match(script, /updater-candidate-deps\.toml/)
  assert.match(script, /Cargo\.updater-candidate\.lock/)
  assert.match(script, /--no-bundle -- --locked/)
  const dailyManifest = readFileSync(`${__dirname}/core/Cargo.toml`, 'utf8')
  assert.doesNotMatch(dailyManifest, /^tauri-plugin-updater\s*=/m)
})

test('the local manifest uses the same endpoint origin and embeds the generated signature', () => {
  const script = readFileSync(`${__dirname}/package-updater-candidate.ps1`, 'utf8')
  assert.match(script, /\[Uri\]::new\(\$uri, \[Uri\]::EscapeDataString\(\$installer\.Name\)\)/)
  assert.match(script, /'windows-x86_64' = @\{ url = \$installerUrl; signature = \$signatureText \}/)
  assert.match(script, /Join-Path \$output 'latest\.json'/)
})

test('default native build has no updater plugin or update installation path', () => {
  const manifest = readFileSync(`${__dirname}/core/Cargo.toml`, 'utf8')
  const main = readFileSync(`${__dirname}/core/src/main.rs`, 'utf8')
  const module = readFileSync(`${__dirname}/core/src/app_update.rs`, 'utf8')
  assert.match(manifest, /^app-updater = \[\]/m)
  assert.doesNotMatch(manifest, /^default\s*=.*app-updater/m)
  assert.doesNotMatch(manifest, /^tauri-plugin-updater\s*=/m)
  // GAP-01 isolated smoke runs must never load the updater plugin: the
  // cfg-gated registration is additionally guarded by isolated.is_none().
  assert.match(main, /#\[cfg\(all\(windows, feature = "app-updater"\)\)\]\s*let builder = if isolated\.is_none\(\)\{builder\.plugin\(tauri_plugin_updater::Builder::new\(\)\.build\(\)\)\}else\{builder\};/)
  assert.match(main, /app_update::validate_identity\(app.handle\(\)\)\?;[\s\S]*?RootLease::acquire/)
  assert.match(module, /#\[cfg\(not\(all\(windows, feature = "app-updater"\)\)\)\]\s*mod disabled/)
  assert.match(module, /Info \{ enabled: false,[^}]+last_attempt: None/)
  assert.match(module, /app_update_install\(\) -> healthdesk::CommandResult<\(\)> \{\s*healthdesk::command_result\("app_update_install", Err\(DISABLED\)\)/)
  assert.equal(base.plugins?.updater, undefined)
})

test('candidate staging retains the current main window capabilities without direct updater permissions', () => {
  const script = readFileSync(`${__dirname}/package-updater-candidate.ps1`, 'utf8')
  const capability = require('./core/capabilities/main-chrome.json')
  assert.match(script, /foreach \(\$item in [^\n]*'capabilities'/)
  assert.deepEqual(capability.windows, ['main'])
  assert.equal(capability.permissions.some(p => p.startsWith('updater:')),false)
})

test('NSIS receives only relative paths to the staged x64 runtime DLLs', () => {
  const script = readFileSync(`${__dirname}/package-updater-candidate.ps1`, 'utf8')
  assert.match(script, /\$runtimeDir = Join-Path \$core 'bundle-runtime'/)
  assert.match(script, /Copy-Item -LiteralPath \$directML -Destination \$runtimeDir/)
  assert.match(script, /Copy-Item -LiteralPath \(Join-Path \$crt\.FullName \$dll\) -Destination \$runtimeDir/)
  assert.match(script, /\$resources\["bundle-runtime\/\$dll"\] = \$dll/)
  assert.doesNotMatch(script, /\$resources\[\(Join-Path \$crt\.FullName/)
})
