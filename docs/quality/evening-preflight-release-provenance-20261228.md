# 晚间验收减负：只读预检、合成测试证据、Release 制品门禁

基线 audit/gap01-batch2-release-gate-20261228@7654291ba08ddaad5b66c7e40f112675fcbba5aa。只在原审查候选支线增加辅助工具和 Release job 的校验，不改 05e、M6、D6 冻结提交、主线、业务代码、日用版、权限或设备；不主动触发 CI。

## 设计与任务

- 预检独立于各冻结分支；复用 Python 标准库及 Git 只读操作。固定候选 SHA、候选根、工作树状态、隐藏索引标记、必要文件、D6 锁摘要和磁盘；Android 仅确认 API36 x86_64 Google APIs 工具/镜像文件。不能把存在性当作可启动状态。与其做自动安装/全程脚本，不如保留人工设备确认与既有原生门禁，避免误配对、误清库与构建争用。
- 证据采集仅针对明确选定的合成测试日志和 APK。核查退出码、唯一成功测试数、失败标志以及构建前记下的两个 APK 摘要；不打印原始日志，不复制健康数据，不声称日志能证明测试类、签名或设备。
- Release 独立 job 保持现有合成 smoke、OCR、隔离 target 与运行时间。用 Cargo 的机器可读输出替代只打印 profile=release 的口径；验证精准 package/manifest、bin 目标、final executable、零 feature、opt-level=3、debug_assertions/test/overflow_checks=false、build-finished 成功；绑定实际 EXE、DirectML.dll 长度和SHA256、source commit/tree，在 smoke 前后复核。以 [Cargo 官方消息格式](https://doc.rust-lang.org/cargo/reference/external-tools.html#json-messages) 为依据。与不改现有 lane 或另建完整 CI 相比，这只加证据检查，不重新编译、不增加远端任务。本阶段不宣称实际 Windows Release 已通过。

## 1. 共用预检（先确认 Windows 自然在线且用户准备好）

先将候选审查分支的脚本放在独立审查检出；不在三个冻结检出内复制文件。PowerShell 示意（变量必须指向已核实的实际根，不能盲用旧路径）：

```powershell
# $auditRoot 已核实的审查分支检出
# $root05e / $rootM6 / $rootD6 对应冻结候选的独立根
$preflight = Join-Path $auditRoot 'p0/evening_preflight.py'
$evidence = Join-Path $auditRoot 'p0/evening_evidence.py'
python -B $preflight 05e --repo $root05e --sdk 'D:/Android/Sdk'
python -B $preflight m6 --repo $rootM6 --sdk 'D:/Android/Sdk'
python -B $preflight d6 --repo $rootD6
```

每次独立执行并保存 JSON 与退出码；任何 BLOCKED 必须暂停对应 lane；不自动 fetch、checkout、reset、stash、build、ADB 或安装。PREFLIGHT_OK 只表示上述只读前置检查通过。仍需检查 Windows/MSVC/JDK、Gradle strict 缓存、目标根/设备身份、APK 签名和原有专用合成夹具状态。D6 固定锁 `docs/quality/d6-updater-candidate-platform-trust.Cargo.lock` 摘要 `3572c90532f9b8ad23625f1f82f515c027ffc44447e47958af15a4c3dbb3f4d5`，至少 20 GiB；仍需按 D6 原文执行 ORT cache 实物校验与环境清理，不由脚本替代。

## 2. 合成 Android 证据采集

|顺序|精确冻结候选|命令与待验证组|
|---|---|---|
|1|05e b7f422619aef3fff37c2aed776514a12c32821ea|原文档严格离线 `-Pm5Hc=true`；原 RED sdkDeleteFirstAndKnownStepDeletesFenceLateReplay 1，随后 HcPlatformLedgerTest 当前7项，再按原方案其余权限、夹具与 APK 隔离|
|2|M6 24a7691d193658ea0c34919ad633127b9d7e7555|原文档严格离线 `-Pm6Lab=true`，M6CareNativeTest 3项，随后已冻结原 M6 回归/隔离；新 UI 未完成|
|3|D6 4f93ae7571f1ae2f76b684a51c7b81011d5f9366|独立构建时段，先按原文档核审源/工具/ORT/锁，之后测试签名0.1.2/0.1.3；来宾TLS操作需额外现场同意|

必读冻结文档：
- 05e: `docs/P5-M5-05e-云端续修候选.md`
- M6: `docs/P5-M6-06b-原生照护账本接续候选.md`
- D6: `docs/quality/d6-release-gates-review-20261228.md`
- [联合审查](d6-gap01-joint-audit-20261228.md)

确认合成 AVD/API36、安装包身份、签名、已授权独立测试位、日志落点后，记录真实构建 APK/test APK 的 Get-FileHash 值（不同包、不同摘要）。按原文档执行实际 instrumentation，独立保留完整原始日志与原退出码（不得用后续命令的退出码覆盖）。例如，对实际记录的 05e 原 RED 日志复核：

```powershell
# 所有路径、摘要、退出码取本次精确构件及命令真实输出
python -B $evidence 05e-original-red --log $log --apk $appApk --test-apk $testApk --apk-sha $appSha --test-sha $testSha --exit-code $instrumentExit
# 其余组用 05e-ledger-class / m6-care-native，同样分组采集
```

只匹配 `OK (N test[s])` 成功摘要且无失败标记、原退出码为 0、包摘要不变时返回 LOG_MATCHED；否则 BLOCKED。若日志摘要缺失、不完整、实际数量变化、包身份不一致，不调低断言，需人工核对本次源码与完整测试日志。工具并不证明设备上实际安装的是这两个 APK、不验证签名、测试类、真实权限或设备，不等同原生验收；保留 `adb` 的真实命令类名、设备证明、已安装包验证、原始日志、APK 摘要、精确源码 SHA 与核准的测试位身份。禁止将真实设备或其他应用日志交给本工具。

## 3. Release 门禁

`p1/release-provenance.cjs` 读实际 Cargo JSONL + metadata，核对精确目标和 profile/features，再计算 EXE/DLL SHA256。workflow 在真实链接前记录 HEAD/tree，检查 tracked core 未修改；隔离 startup 后复核 HEAD/tree、core 及同一制品 evidence。只在现有 Release job 内执行，不改其他 verify job。拒绝重复、缺失、错误 package/manifest/feature/profile、未完成构建、空文件、不一致的 EXE 路径、无 freshness 字段、smoke 后摘要变动。Cargo metadata 只确认包 ID 和配置，不能独立证明可运行身份，仍需要原有 OCR 和隔离启动实测；本工具不是签名验证器，也不声称对抗被攻陷的构建环境。

## 云端实际测试

- Node 14/14（原静态4项、新10项），Python 11/11（预检5项，证据6项）；YAML解析通过且原 verify job 结构与 Release target、timeout unchanged。测试为临时合成仓库/日志/APK/EXE 和 Cargo JSON，不是实际链接、原生测试、封包或真实更新。
- RED 曾实际复现缺失 freshness、同一 APK 冒作 app/test、source hash 记录晚于链接；修补后重新全量定向测试通过。
- 未运行 PowerShell Windows、Cargo Windows、Android/ADB、D6 或 GitHub Actions。未声明任何原生/真实设备通过。
