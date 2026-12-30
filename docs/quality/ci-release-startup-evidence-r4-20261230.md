# Release 隔离启动 R4：只读证据复核与下一次最小诊断（2026-12-30）

状态 **BLOCKED / 根因未证实 / Windows R4 实测 0**。父候选 0eb683f9e6e891c4117379426a683ff8ba1f0448；本分支仅文档，不合并、不触发远端CI、不改生产或原候选、不调用 Codex。保留主线82bbc8e和PR23原失败。

## 1. 最新原始证据

- [Windows run 52640166045](https://github.com/ybochuan/HealthDesk/actions/runs/52640166045)，[release-verify job162899880298](https://github.com/ybochuan/HealthDesk/actions/runs/52640166045/job/162899880298)。实际读取完整 job 日志（1,342,347字符）及jobs：Quick contracts & impact、Web contract、Rust default、candidate isolated、candidate P4 五路成功，Release 与聚合失败。runner 2.338.2，image windows-2025-vs2026。
- 2026-12-30T00:34:57Z lib676通过、0失败、6忽略；00:38:17Z bins57通过、0失败。00:43:49Z release真实链接成功；00:43:50Z DirectML 正规化、四个OCR内置资产与运行时 companion 验证、pre-provenance成功。actual sourceCommit ab2b4a5c0dd37f90f6c152262cb11e4251c9e9fd / sourceTree 1f5ed17cadf17b90e9f9b217a8a800ae334731d4；features[]，opt_level3、debug_assertions=false、test=false。EXE 80,144,896 bytes SHA256 6e822c4cb1ae696118e31e48e33a3dcad8012b3202470a79658e60e8d529de87，DirectML 18,527,776 bytes SHA256 9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1。
- 00:45:11Z: launchError=false, childExit=null, childSignal=null, token=missing, accounts=directory, profile=directory, stdoutBytes=0, stderrBytes=78, attempts=158, lastProbe=transport-error, elapsedMs=80005, stage=readiness-transport-error, stderr.kind=isolated-startup-notice。原负控已越过，正式 CDP/登录门、候选旗标/64未编入命令未执行，post provenance 后续步骤未执行；Node exit1。run artifacts API实际返回空数组，不能下载该精确Hosted EXE 或将另一个EXE声称相同。
- [既有隔离VM证据](2026-12-29-onsite-closeout.md)记录不同冻结树49cad3d0、EXE94a6b2c9…：先前缺四个CRT造成0xC0000135，后同EXE/app-local四个签名CRT复验真实登录窗口出现、token和profile/accounts正常，但158次/80.014秒 transport-error。该文档是二手归档而非本轮原始VM日志回放；它支持不同环境/EXE曾出现相同阶段，不能证明其机制相同。
- [Android run 52640166034](https://github.com/ybochuan/HealthDesk/actions/runs/52640166034)，job162899715423原始日志: ValueError: expected exact PR merge commit with base/head parents；plan/merge聚合失败，locked contract/build skipped。这不是本次Windows CDP根因，也不是Android运行时失败；不算通过。

## 2. 源码冻结及阶段边界

实际分别读取 PR23 head 01c47f13a2288062b22e2fcb3168c0b4af9a4aa0、实际 merge ab2b4a5c、父候选0eb683f，以下七项 blob完全一致（7/7），并非声称三个整树相同。

|文件|blob|
|---|---|
|p1/smoke.cjs|e87635026cce04f82d3647aecb8f873469899317|
|p1/core/src/session_runtime.rs|51b9f2570255c220dbc5f882a036e8d56dd2af4b|
|p1/core/src/main.rs|6618a018daeed364e5ace82601828db67105b5ea|
|p1/core/tauri.conf.json|901049da471c8c420edb865c5eb111a6389b20c1|
|.github/workflows/main-regression.yml|873643001c5ff1dc2536d13c02df56b2a29cd197|
|p1/core/Cargo.toml|bbb1985168c1ceeb64eca47a0b2e700caa0aacf3|
|p1/core/Cargo.lock|91277cf601e0b3e3492157a310604b8ac5ce92fc|

- session_runtime.rs 191–243：绝对路径、temp直接子目录、独立随机名称、非reparse、唯一合法token、一次性删除。main.rs 1880–98 root验证/lease/profile环境变量/固定stderr；R3 classifier精确匹配该声明。故最新日志确认不是拒绝token/启动前lease。
- main.rs 1941–49禁止自动建窗；1985–94验证非日用路径、显式构造固定隔离profile的窗口、build()? 完成后才能往下。1995–2016 autofill/password autosave禁用，失败退出；2055 Accounts::new_with_barrier 已发生创建或至少开始创建accounts目录。故目录出现说明程序通常越过窗口构造，不能单凭它证明账户对象初始化完成或回调正常；2059–2060 Shell安装/监听、2065–86 tray、2099–2111 prepare/show/医疗库/OCR状态注册均需要实际观测。
- tauri.conf.json 7 保持 devtools:false，visible:false；由 main.rs 2100在test_id=None显示隔离登录窗。Cargo.toml 49/55 Tauri 2 + custom-protocol/tray-icon、webview2-com=0.39.1。禁止改devtools/config/安全设置。窗口可见亦不是 CDP 和 IPC ready。
- smoke.cjs 4670–4703：先真实无token拒绝，再独立root一次性token；随机loopback端口先短暂占用后释放，环境中已指定现有 loopback 测试浏览器参数，删除继承 TEST_ID/外部profile；native重新固定profile。125–142的探针固定80s/160轮、单轮≤1s。返回HTTP非OK与exception已区分，但当前异常类别全部折叠为transport-error，无法区别无监听、连接中断、超时或其他本地传输错误。4704–4724只有CDP成功才进入登录页/5旗标/64编译排除/清理的正式断言。workflow 512–549 要求零feature release + link + OCR + pre/post同源同构件；不得改成窗口或启动notice即通过。
- R3 新增诊断测试已有记录，但未从此工作宣称Windows新实测。当前读不到WebView2实际进程树/Runtime版本/系统策略作用、端口监听归属、窗口可见性和setup末阶段；均须现场分类。端口短暂释放到child启动的间隔存在竞争窗口，是假设不是故障证据。

## 3. 下一次隔离 Windows 最小执行（无全CI）

1. 首选保留的既有隔离VM快照和原只读介质（归档ISO cf6d526b…、manifest5ef5fa54…）；在快照内确认无真实账号或日用档案、使用普通非管理员用户、网络隔离。复核介质与EXE、DirectML、四个官方签名app-local CRT、Node/Playwright和冻结源，保留旧日志。若未能取得精确Hosted构件，明确标记历史VM EXE，而不是假称新run同EXE。新构件确实必要时只走现有冻结的Release build/OCR/provenance步骤，不自动重跑完整CI；离线ORT依赖若缺，保持失败/补齐可验证正规依赖，不绕过链接。任何新的构建必须原样保留生产安全设置并生成独立 provenance。
2. 同一VM内先盘点 Windows/WebView2 Runtime版本、用户完整性级别与是否处于可交互桌面、是否已有该冻结EXE或所属 WebView2 进程、现有策略/运行时环境是否覆盖或拒绝测试浏览器参数（只读布尔/类别，不导出策略明文）。原有归档四CRT核对完整；不安装系统组件、不允许新网络、不要将系统注册表策略改成允许调试。非专用/非空的档案或不匹配构件立即停止。
3. 只启动一次原正式负控+正控，原node smoke 命令不变，显式冻结绝对 EXE，HEALTHDESK_SMOKE_MODE=release-isolated，依赖固定和 TEST_ID/profile清理如workflow 541–545。先加入**独立旁路观察**，不调整原脚本的任何探针判定：在固定80秒窗口内、只对本轮已确认PID，记录 child alive、对应可见主窗有/无、对应WebView2 browser/renderer子进程有/无、实际运行时版本、现有测试参数是否出现的布尔值、预期 loopback socket 监听有/无及归属是本轮WebView2/其它/未知、TCP连接分类、原探针异常大类。仅记录相对时间、布尔或固定枚举；绝不记录完整命令行、用户名/路径、token、端点地址/端口值、原始响应体、页面正文或真实数据。若使用观察工具需要权限升级，先停止而不是给工具广泛权限。
4. 用第3步证据决定唯一下一步：

|现场分类|下一次最小目标；不是自动修复|
|---|---|
|主窗无、WebView2子进程无或快速消失|核Runtime是否存在、位数、签名、进程退出分类；检查原setup边界/依赖，不改门禁。|
|WebView2存在、主窗可见、监听无|核现有测试参数是否到达该Runtime及系统策略是否影响；查对应冻结版本的官方API/上游实现。若系统禁止，不修改生产DevTools，报告正式自动化方式受限。|
|监听存在但所有者不是本轮WebView2|端口竞争证据；只提出独立harness fail-closed 归属检查，绝不连接未知所有者，不把未知监听当ready。|
|本轮监听存在、TCP可达、原探针transport-error|错误细类定位本地探针/传输边界；禁止因此替换成宽松HTTP判定。|
|原CDP ready但真实页面/旗标/未注册命令失败|保留原断言和失败，进入该单一后续阶段诊断。|
|全部原断言、源/构件前后 provenance一致|本VM本冻结构件正式门通过，单次仍不使历史Hosted CI转绿或授权合并。|

5. 若旁路无法稳定关联PID与本轮观察时间，再拟独立 test-harness 诊断补丁，仅对现有错误对象将已允许的固定错误类别归一化，测试缺失/未知/超长/敏感字段不外泄、诊断异常不能掩盖原失败、同原80秒/160次/1秒边界；对监听归属未知要求失败或停止观察，不能误连未知对象。原native、DevTools、CI、工作流和成功条件零改动；启动诊断patch未实现、测试0、未申请合入。任何补丁需先独立合成RED/GREEN，再隔离实测。
6. 结束后核冻结构件SHA、停止本轮明确PID进程、记录无本轮残留；失败日志脱敏保留后仅由隔离测试环境清理已确认此次随机目录。不得读取/删除其它用户目录。原脚本失败仅finally(stop)；成功处才删除root (4723)，因此观察失败后只登记本轮随机目录残留，按隔离环境安全流程清理，不是本次修补范围。报告需要列出缺失观测项及正式门哪一项未执行，不能把窗口、网络探针或旁路证据当发布通过。

继续保留 PR23/BLOCKED，不运行远端CI、不改变候选及主线。未找到根因，故本轮不提出产品改动；待现场最小证据后才决定单一可证伪假设及修复测试。
