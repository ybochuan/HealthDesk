# E2 实际 Windows 多供应商验收手册（未执行物理验收）

基线：6d26ac795a9d12e6f7874c8358be57000a089196（原生 578 / 前端 361 / Chromium 36 组；合成证据不等于实机）。隔离 Windows 运行、真实供应商及 OS 事件必须分别取得证据。不能因为 CI 成功或已注册账号就填写实际通过。

## 一、固定安全规则

1. 只用全新的隔离 debug 候选和随机 32 位 TEST_ID、`HEALTHDESK_COMMERCIAL_WEATHER_CANDIDATE=1`，手动显示需 `HEALTHDESK_COMMERCIAL_WEATHER_INTERACTIVE=1`。原生日用根隔离门禁不可绕过；不安装、不替换现有程序、不开真实健康档案。定位候选独立 opt-in：同一随机 TEST_ID 之外还需 `HEALTHDESK_LOCATION_CANDIDATE=1`（若手动显示则 `HEALTHDESK_LOCATION_INTERACTIVE=1`）；组合构建需要两组启动门，不用商用许可替代 OS 定位。仓库不含真实个人数据。
2. 先验证仓库版本、完整 Win11 构建、候选启动可见性；使用本机新建合成家庭账号、成员（例如“测试成员甲”），真实供应商项目 Host/Key 只由用户在隔离 UI 的正常凭据配置输入，不出现在命令行、环境变量、剪贴板脚本、截图、录屏、输出、Git、CI 或日志。Key 元数据“已绑定”不等于连接验证。
3. 真实查询前人工复核两供应商项目后台启用产品、当前免费/试用状态、余额和可能收费条件；不使用高级试用扩大产品、不选付费或充值。用户必须逐次看见接收方、公开城市代表点、供应商可能看到 IP 和认证、单次计量/费用、取消不撤回已发送。若任一费用不清楚，停在本机合成和无网步骤。
4. 此工具不执行真实 HTTP、不记录真实返回原文或 API Key；任何必要记录只保留离散结果、程序版本/摘要、产品类别、公开城市、前后本机额度和供应商后台可确认的汇总状态，以及证据类别。禁止把截图当唯一证据或把账单延迟当成功证据。

## 二、实机登记表（初始全部待验）

|编号|前置与操作|必须看到的结果|当前状态|
|---|---|---|---|
|WX-01|干净隔离构建，先不设 candidate flag/TEST_ID 启动|拒绝启动，无日用数据访问；正式 Release 无业务候选入口|待验|
|WX-02|新随机隔离根、合成账号登录、确认候选产品能力|仅编译允许两源五产品，未配置 Key 不发网络、不产生扣量|待验|
|WX-03|设置授权项目 Host/Key（不显示内容），重启，核对元数据|Windows Credential Manager 读取正常，不向前端/备份返回 Key，切人/切账号边界正确|待验|
|WX-04|开启本机额度一次并核对只读状态，再准备而不确认|只初始化原生切片，本地预算未扣，供应商后台无请求（有延迟则未知）|待验|
|WX-05|和风当前天气：只在手动核对免费资格并明确同意后发一次|来源署名/有效/接收时刻真实，预算 +1；不重复确认或自动切源，后台按真实计量核对|待验|
|WX-06|和风逐时、逐日、空气，每产品独立逐次确认（上次请求结束）|实返覆盖、空气量表、缺测和无来源时刻准确；各最多一条请求、各预算 +1|待验|
|WX-07|WeatherAPI 切源、明确只三日产品，令牌只在 native TLS 到目标主机后读/使用|不越试用范围，仅实际1–3日，旧 current 不伪造，结果带署名，预算与后台核对|待验|
|WX-08|断网和明确取消，不允许重复发|未送达或未知送达与已成功分开；已预扣不退款，无重试与自动 fallback|待验|
|WX-09|配置变化/切成员/系统锁屏/休眠过程发生在准备时及运行中|旧票、旧结果均失效；唤醒不等于账户解锁；有已送达费用保留，不宣称撤回|待验|
|WX-10|撤销隔离凭据后尝试旧票/重启|OS 调用撤销完成、旧票无效、没有 Key 泄露、不修改真实日用安装凭据|待验|
|WX-11|供给商后台额度/账单，按时核对并记录实际结果|本机预扣仅本安装保守上限，后台计划和计费不能以本机计数替代；延迟/含其他请求时记未知|待验|
|WX-12|Windows 定位单独许可，OS 禁用/拒绝/取消、手动回退、仅公开城市提案|不得自动保存/发送坐标；保存城市另行确认，切人、超时和锁定不接受迟到提案|待验|

## 三、验收后才可继续的正式边界

- 若任何一步未执行或证据不足，标 notRun/blocked/unknown；不填假 PASS，不启动日用或真实联网默认选项。CI 结果单独登记关联 SHA。
- 官方预警和历史属于独立权限与来源许可；实时天气结果不是官方预警或健康风险信号。真实预警必须保留实际覆盖/明确发布者/生命周期/署名，任何 unknown/partial 都显式，通知另验。历史保存需确定数据留存/备份权和可靠来源时间；不因为查询成功、临时缓存或免费商用就启用保存。
- 仅实际验证了产品及源之后，才可决定下一阶段；未验证的 MET Norway/Visual Crossing 路径不变，真实定位亦独立检验。没有用户要求不动 main，不替换日用。

## 四、独立定位候选的物理清单（WX-12）

- 仅独立 `p4-location-candidate` debug 版，先正常构建前端，再用 `cargo build --locked --manifest-path p1/core/Cargo.toml --features p4-location-candidate`。新随机 TEST_ID、独立定位两个环境开关，不使用供应商 Key；缺任何启动授权、路径重解析点及日用根重叠应拒绝。
- 合成账户，天气和定位默认关；保存偏好或打开设置不产生真实 OS 请求。暂停联网或关闭定位后阻断新提案，手动城市保持可选。取消/本地预览15秒过期不应请求系统；明确一次允许后才调用 WinRT。实际 OS 权限拒绝/关闭/不可用要安全回退，仍保持已保存首选城市。
- 仅经本人允许进行一次真实定位；Windows 可能使用其网络位置服务，HealthDesk 不把精确坐标外发厂商、不持久保存。授权阶段最多60秒、定位最多15秒、总90秒；取消不保证能关闭 OS 自身提示，但旧结果必须作废。仅在审定深圳、北京公共代表点附近2km 保守范围内才可能出现城市提案，不代表全市覆盖，覆盖外真实 fallback 合格；成功用例保持待验，不伪造位置。
- 提案只返回城市；采用仅填待保存草稿，另外点保存才执行原生 CAS（同城可不产生新版本），不得自动联动天气。用户分别实际操作系统权限拒绝、切成员、退出、关闭定位/暂停、Win+L、休眠/唤醒、关窗入托盘；旧提案清空且不复活。记录仅事件类型和是否保持原城市，禁止记录实际位置/坐标/轨迹，验证完按用户意愿恢复系统权限。

## 五、验收工具命令（PowerShell 7）

在独立、普通权限的 Windows x64 开发者命令行中，取候选分支完整历史、确保文件干净；下面的 `<精确40位提交SHA>` 是待测分支的锁定提交，不是随意填写的分支名。Plan 可在云端只读运行。Build/Launch/Record 都应分别执行，且都需要 Windows x64 普通用户。

```powershell
pwsh -NoProfile -File p1/validate-e2-commercial.ps1 -Mode Plan -ExpectedCommit <精确40位提交SHA>
pwsh -NoProfile -File p1/validate-e2-commercial.ps1 -Mode Build -ExpectedCommit <精确40位提交SHA> -ConfirmBuild
```

Build 仅建立随机专用隔离档案、构建 debug 二进制并输出安全的 stageId/receiptSha256，**不启动**；记录这两项机器生成的值。归档副本的 Tauri identifier 独立、程序和运行库哈希及配置哈希核对后，才能通过手动命令打开候选。原始仓库配置与日用安装不改。

```powershell
pwsh -NoProfile -File p1/validate-e2-commercial.ps1 -Mode Launch -ExpectedCommit <精确40位提交SHA> -StageId <32位StageId> -ExpectedReceiptHash <64位receiptSha256> -ConfirmInteractiveLaunch
```

这步只启动隔离窗口，不发请求。输出 runId 及 spawn receipt，待用户在窗口内按检查表真实观察。另开 PowerShell 执行单条人工登记（示例只展示语法，不能未经实际验证填 pass）：

```powershell
pwsh -NoProfile -File p1/validate-e2-commercial.ps1 -Mode Record -ExpectedCommit <精确40位提交SHA> -StageId <32位StageId> -ExpectedReceiptHash <64位receiptSha256> -RunId <32位RunId> -CheckId qweather-current -Outcome blocked -ConfirmManualObservation
```

仅枚举化人工结果及已登记的安全错误码；不收集 Key、Host、账号、截图、请求/响应原文或自报自由文本。不等于实际物理证据或防同权限本机恶意篡改的远程证明；保留 Build 输出摘要以防意外替换，真实供应商后台各自人工核对。工具不删除未知目录、不改日用、不自动付费或签条款。本机 Windows 仍离线，Build/Launch/Record 的真实 Windows 路径须实际验收，云端可运行的 Plan/合成 helper 不是 Windows 实机。

**Windows 专项诊断待核对：** WinRT 的异步 StatusChanged 当前把不可用与拒绝均安全地终止并阻止交付，但部分 NotAvailable 事件可能呈现“权限被拒”。物理验收应分别复现拒绝与服务不可用，若证实提示混淆，保留终止行为并采用独立单调原因（拒绝/不可用），不放宽许可。实际候选 WebView2 使用独立固定 profile，启动门、已验证固定路径及根锁须发生在 Tauri 自动窗口构建前；普通 Release 不受影响。
