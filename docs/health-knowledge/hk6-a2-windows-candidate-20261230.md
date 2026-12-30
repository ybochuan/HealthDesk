# HK6-A2 Windows 匿名入口候选（独立 HK2 preview）

冻结父 a678be9fefdff0080a318252cf82dfbcdbc636b0；对照主线 82bbc8e。仅候选，不是产品上线。
实际源码白名单：A1 98f9f545，设计 bf76629b，Reader.vue 750ca110，catalog.ts 7be79018，HK2 main a9343115，Reports.vue 3f0a5de7，LabTrends.vue 8350c9ee，Desk.vue 1da6d270，reports.ts 976c1ea8，model.ts 9223c23d，activity.ts faebfe5a，medical-reference-view.ts 553ffeaf。实际报告 currentResults 的 skip/voided 和 LabTrends.series 筛选为源证据，但现存 context 是原文字符串，并非可靠 sample/method；因此未接实有报告。A2 fixture 的证据独立合成，不从真实字段推断。

## 候选操作
在已安装正常前端依赖的离线隔离检出中运行：从 p1/web 执行 `npx --no-install vite build --config hk6-a2.vite.config.mjs`，以独立静态离线宿主打开 dist-hk6-a2/hk2/a2.html。默认关闭；仅勾选“Enable synthetic entry”后且包状态为 approved-test 才有入口；无生产注册。公开主题选择33个稳定ID；日常固定 kind、运动通用活动时长、报告及趋势候选需人工确认。未知/不兼容回公开主题；原合成行 range/flag 与原文未进入知识请求，知识请求仅 {op:"detail",id}。回跳闭包只在内存、世代检查后恢复原焦点；锁/切成员/退出/语言/后台/报告状态/包变化/卸载均清空，另有 pagehide/visibilitychange。Reader.vue 新增可选初始 ID 与 privacy 事件；原 HK2 默认行为不调用该入口，不触碰正式 Reader/业务路由/IPC。独立 fixture 仅33主题元数据，没有正文、来源或数值规则，没有 HK4 草稿，approved-test 是合成状态不构成发布批准。Reader 原有手动本地过滤仍为 HK2 preview 语义，不是新增 A1 正式搜索接口；本候选不注册知识网络/更新/持久存储，CSP connect-src none 作为静态防线。

## 实际证据
指定云端 Node v24.24.0；工作区只读，未向本机磁盘写入。RED stub 8组，2组通过、6断言失败 exit 1（再次调整测试避免 null 解引用后复现同样分母）；GREEN 8/8 exit 0。附加两组实际 HK2 catalog reader 的 ID 读取/延迟取消/撤回及合成目录内容闭环，总10/10 exit 0（Node stripTypeScriptTypes 将冻结 catalog.ts 原样作为模块内存载入，候选及测试相同源码 stdin；实验特性警告）。A1 冻结原样 Node14/14 exit 0。没有 Vue/Vite/@vue/compiler-sfc 可用；Playwright 存在但无可编译 preview，故 Vue/Vite编译0、真实浏览器0、真实 Windows WebView2 0；全量项目 npm test 未检出、未执行。真实 DOM 焦点/IME/窄宽屏/主题中英文、真实 Session/MemberGate/数据库快照、网络观测 0，旧V1真实回归0；仅静态范围证明旧产品源码无差异。不启正式日用版、远端CI、不调用更新/未审资源。后续必须在 Windows 隔离环境验收后独立审批；仅此候选不应合主线或作为正式放行依据。
