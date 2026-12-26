# W-S2 统一天气服务切换与旧配置闭锁 · 云端整合候选

日期：2026-12-26。分支 `feat/weather-shared-service-s2-integration-20261226`。**独立开发候选；云端真实合成验证不是实际供应商、Windows、本体编译或发布批准。** 用户批准云端并行、不占本机 HealthDesk 收尾。未修改 main、日用安装、真实档案、真实 Key、供应商账号或费用；未发起远端完整 CI。下述运行均使用合成并隔离环境。

## 1. 可重现来源、合体和保全

- 父 S1 `5db3d8099ab38c18af92b6d8117c7b66d3d7ca88`；无冲突 octopus 合入独立旧配置/SQLite/合成清理 `8454bd66e055015d46077fcd7cbb48aa68d4ecc1`（14文件）及闭锁设置/工作台 `9ffb91d520daca33af56146f697a0718191c7a9e`（10文件）。24原始 blob 与独立提交逐项核对，三父远端 staging `56a96e9f5b12984504a39d13373f5785e67defe5` / tree `b3f84fd4663b213d4d092e0244892a3a64090e30`。
- 正常合入已通过 QA 专项的当时 main `7eb372d2be82e39308937abdeaf8615653e16032`。仅根与 P4 PROGRESS 存在两侧追加冲突，完整保留；AGENTS/Desk 自动合并，Desk 相对 main 仅换两个天气组件 import；78 个其余 main 改动文件核实原 blob。已有 Q1–Q8 浏览器与 CI 文件未变动，未覆盖主线修补。远端合体 staging `cc42012c10c7a7a2db92fd7b0afb06506d4f0560` / tree `637f4a9c42508d38a6ebebea6877e6754cd72e5d`。
- 原生实质性切换已 checkpoint `ef322da4d708d01ba880a5573f8877339b28bbcb` / tree `13d487aac0eb3f14260b53078d115485013f84c7`，44 个 blob 与本地 `100b87b` 完全一致；随后跨边 air=false 适配器修复 `2bfcf30ba2b61dfbb132d6af9e9e77802f3d3ab7` / tree `b06fc4cb9178ffb7f613c9934f2acadcdbfcf1ad`，4 blob 与本地 `4b2e8da` 一致。本报告仅追加文档/台账；各原独立分支未更改。先行 staging 用于断线保全，明确未获整体验收。
- 冻结 wire SHA256 `7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94` 与 Git blob `edcce21ce4844953efb5e1108cd4169f70804cc9`，实际复查字节未变。

## 2. 切换实现与边界

| 层 | 当前候选实际源码约束 | 边界 |
| --- | --- | --- |
| 编译/启动 | `weather_access.rs`：真实 debug、带旧 feature、release 均固定 SharedService；无 renderer/env/文件/feature/IPC 回退。旧 Compatibility 仅 `cfg(test)` 每线程明确进入，嵌套 RAII 复位、不能传到别的线程；生产链接负控独立通过。 | 切换是新可执行文件、根租约、进程重启的部署动作，不是假装能直接撤掉已运行旧可执行文件；旧版本防降级、旧进程停机及同根独占待真实部署验收。新可执行文件无任何旧 grant/job 的持久化恢复入口。 |
| 旧命令/owner | main 的 forecast、air、commercial 产品发现为 false/空列表，prepare/start/credential 读取写撤/旧额度激活等先拒绝。旧 owner prepare/start/run/validate_delivery、旧 plan/endpoint/transport/actual gate/HTTP write/旧认证 seal 同时闭锁，不依赖 UI 入口隐藏。 | 既有取消、锁、剪枝、关闭动作保留，不能把关闭动作误变成授权。历史候选代码及测试保留仅合成证据，不能作为生产模式可配置回退。 |
| grant/dispatch/Key | `WeatherQuery`、`WeatherCredentialedQuery` 在真实 grants/校验/dispatch consume/key permit/结果 publish 均拒绝；天气 key 读、active slot、OS bridge、两个准确保留 service ID 的通用 read/status/save/revoke/recover/finish/drain 均闭锁。 | 普通 AI credential scope、AI 合法 grant 不被拦；不自动扫旧 Key/删除 GC，仍保留 metadata。测试 fake credential 存储、真实账户负控源码新增，但完整 Accounts/SQLCipher 本体需 Windows 复验。 |
| 设置与工作台 | 实际 Desk 替代旧 direct UI，读真实 native closed capabilities 及独立 read-only legacy status DTO；两个旧源元数据，无 Host/Key/实物声称、cleanupAvailable=false。保留城市/来源/收藏/刷新/定位及预警本地偏好、原不可自动定位/外联/授权。明确共享服务未连接。 | 旧 autoLocate 偏好不代表 Windows 位置能力。原 one-shot OS candidate 底层及历史隔离浏览器用例不删，未来独立可信 location capability + 实际 Windows 权限/无坐标外发验收才重接该入口；不隐式调用。 |
| 家庭与历史 | 不把旧凭据、许可、旧公共缓存复活为新 grant；S2 原合成旧配置迁移 10/10 仍过，真实 cleanup 保持关闭。W12 既有查看/环境历史路由/本地资料保留。 | 此批不实现范围化 W12 私人备份/跨账号源政策/新授予（W12 独立 S3）、实际 Windows WinCred 清理或权限确认；无自动清除、传输、重绑旧 Key。健康-only 核心备份及 AI 不因旧天气配置被覆盖。 |
| 真实服务 | 新 owner 实际 capabilities 仍 disabled、runtimeAvailable=false、actualAuthorization=false；无 HTTP、真实 broker deployment、服务身份或供应商费用。 | 25 产品正式允许0，WA36正式验收0；不能以旧 E2 候选或 W-S0/W-S1 合成成功冲开新门。 |

## 3. 实际 RED/GREEN 与合体 bug

1. **无原生整体模式闸门**：在 `cc42012` 精确合体基线，新 static 6 项实际 1/6、exit1；真实原生 grants/jobs 两个合理旧 grant 的负控实际 0/2、exit101（旧版本错误允许）。固定模式、原生各层闭锁后，独立 harness 32 单元 + 1 非 cfg(test) 集成真实通过。首次绿色尝试仅新测试误调用不存在的 job.deliver 导致编译 exit101，改用实际 begin_validation/publish 后未改产品再跑；原历史26项完整保留。新用例覆盖旧 grant/单发 dispatch、pending after_connect/key permit、迟到发布，两天气 credential service、真实配置模式的非 cfg(test) 链接、合法 AI/本地天气位置和提醒政策、线程隔离。旧历史 unit 需要合法旧路由时仅当前线程 fixture guard，不给主程序或生产 debug 一个回退开关。原 legacy/static/JS 合同初次 8/12（四断言需新增守卫）修为同时保留原注册/路由限制和新增闭锁，不删测试、不松权限。
2. **闭锁 capability 的合法 false 被旧适配器拒绝**：实际 native `airRuntimeAvailable=false` 在编译旧 air feature 后存在；新 settings/workbench 的 local-only DTO 旧代码仅接受 true 或缺字段，合法 false 导致城市控件无法读取。真实 unit RED 5/6 exit1（app.unexpected）；真实 Chromium RED exit1（默认正控先通过、设置页缺 p4-city，9000ms Timeout）。仅将 `readLocalWeatherDevice` optional air 字段合法类型设为 boolean，无论 true/false 均剔除且不生成能力，原独立旧 parser 不变，非法类型/未知字段/假的正向授权仍拒绝。实际定向 unit 6/6，最终设置和工作台同用 false DTO、历史 true 负控保留；不探测旧 live/air/location、不触旧 Key、无自动回退。
3. **生成错误码库存**：原 S1 1447 occurrences/135 files，合体实际 scanner RED 指出 1457/138；合体原 native S2 +8 occurrence、新闭锁空产品 2。按原 `--sync` 重建受审实际库存、固定断言与 check，104 code/26域，65旧码/481迁移/0残留不变，491非错误字面1457处138文件，18/18既有门禁。未扩大错误码 allowlist、忽略未知码或删除负例。

## 4. 实测结果

| 云端执行 | 证据 |
| --- | --- |
| Rust broker | 47/47（26+11+7+3），实际涉及真实临时 SQLite 与跨边 native wire；release check 0，明确 Rust 1.101.0 fmt check 0。 |
| 原生 wire contract | 23/23（同一 C 冻结文件 51 vectors），release check 0。 |
| Runtime + owner | 22/22、5/5 独立实际模块，release check 均0。 |
| S2 legacy fake SQL/SQLite harness | 10/10（非真实 WinCred 或 Accounts 本体），release check 0。 |
| S2 access cutover harness | 32+1 / 33，release check 0；37 个变动 Rust 源仅定向 rustfmt 解析成功（非全部代码类型检查或格式变更）。 |
| 静态源合同 | 21/21：cutover 6、legacy 4、owner 3、原 forecast/air/Key/商业实际 route 8。 |
| C validator | checker 21/21；validator exit0，51 wire / 59 policy / 25 产品 0正式开启，36 WA 22 synthetic-ready、14 not-run、0正式执行。 |
| Web | 合体首次 411/411 后新增跨边负例最终 412/412 exit0，Vue typecheck/Vite build exit0（23.30s，存在既有大 chunk warning）。Error-codes --check 与18/18 exit0。 |
| 实际 Chromium，最终设置/工作台/W12历史 | 7 + 3 +16 组 exit0（默认隐藏、启用配置、中英文深浅色窄窗、保留历史、旧 capability true/false、迟到结果、无旧调用/无外发）；非真实 Windows WebView2。 |
| QA及旧历史 fixtures | 13 个定向实际脚本各取得 exit0：最终产品树重跑 settings/workbench/history + Q4 interaction/record-routine、Q7 cold-chart、settings-support；首次树通过 Q1 visual 与 5 组隔离历史 fixture（location、credentials、providers、commercial-workbench/products）。第一轮 Q4 record/routine 在 dist 重建并行期间登录控件等待超时 exit1，稳定最终构建后两种布局完整复验 exit0；两次记录均保留。旧 fixture 编译旧组件不等于生产可达；未运行全部主线 Chromium 套件。 |
| 完整实际 core | `cargo check --locked --offline --manifest-path p1/core/Cargo.toml` 和 `cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib legacy_store` 均 exit101，isolated registry 缺 argon2、尚未进入完整本体编译；不能继承旧主线 exact Windows 测试结果。 |

可重现命令、退出码及关键合成输出见 [本批证据](evidence/s2-integration-20261226.txt)。测试未使用实际 Key、个人环境档案、供应商或健康资料，真实 W12 历史已存在不表示新 provider 获许可。所有局部 happy path 均不直接升级为 WA passed。

## 5. 剩余必须验收

- 真实 Windows 独立候选、完整 default/combined debug/Release Tauri compile & native SQLCipher/Accounts 测试；核旧模式真实 IPC 报错、旧 Key 元数据与拒绝后无 OS reads/writes/GC change、普通 AI、城市/收藏/备份与 W12、根租约/迁移旧进程退出/真实锁屏休眠等；签名/旧二进制降级阻断与 D6 独立，不更新日用。
- 实际旧 Key 清理仍关闭：经单用途 native 可信授权与确定目标、原有 DB/OS CAS/撤权/物理故障验证后才开放。保留此前合成精确删除/未知失败/不退款/不扫其他凭据的契约；不把 metadata 当真实 Key 状态。真实一次 Windows 定位建议通过独立受限 capability，禁止自动定位/向供应商泄露；W12=S3 另行实施。
- 正式天气 HTTP/网关与运行层：真实服务账户、TLS、部署鉴权、控制面停机与权威撤回、全应用硬配额/账本恢复、供应商具体产品与用途许可、付费/超限安全拒绝，均尚未开放。W12 源留存/授权范围、复核备份与导出边界另验。P5 手机端/日用安装/真实 CI 合并不在本轮。
