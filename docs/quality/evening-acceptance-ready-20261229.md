# 12月29日晚间现场验收准备与工作台账

此为冻结候选的现场工作清单，不是通过声明。主线 f50aacf25121cc007ac95fa923b6a50aa2444809，产品源 cae76e58754a0efd96514ecf2ce5a293b0126c17。M1–M7已合源码，独立Android构建CI11/11。用户电脑19:46仍离线，未启动电脑或虚拟机、未连接实际设备、未操作日用数据。严格使用合成账户和专用隔离目录。各软件独立运行，数据契约对齐，不共用数据库。

## 一、云端已完成（今晚不重复做）

|专项|冻结候选/证据|当前未验|
|--|--|--|
|CI Release 诊断|[68faaa2](https://github.com/ybochuan/HealthDesk/blob/68faaa2fe8b95d734e21bcd4c3e2b3bea9a9d44c/docs/quality/ci-release-startup-diagnostics-20261229.md)；本地Node38/38，Windows run 52472956444四路绿、Release原生676通过/6忽略、bin57通过、DirectML/OCR/pre-provenance过，CDP等待失败；Android11/11|真实隔离Release启动，最后post-smoke来源校验；第三轮CI未启动|
|桌面质量|[9b7a5f0](https://github.com/ybochuan/HealthDesk/blob/9b7a5f033d308642e5487ab2265189ca8b7846e9/docs/quality/desktop-sleep-dst-20261229.md)；睡眠时间逻辑测试2/2，实际原始回拨问题已复现；报告/用药/提醒/恢复共同审查|Vue完整构建及实页；导航期间回执风险待专门复现；周期日历策略待定|
|医学参考库|[dbfd5b2](https://github.com/ybochuan/HealthDesk/blob/dbfd5b2f5e17a6fd80a8875bc32f9ea7a68edd42/docs/quality/medical-reference-release-preflight-20261229.md)；实际原始包与目录一致、4+2测试（6类负控均拒绝），build.py --check通过|医学内容/来源与许可人工核对、正式渠道未部署；不是当晚关键真机门|
|H8/H9/T08 準备|[总索引4499d1c](https://github.com/ybochuan/HealthDesk/blob/4499d1c241e7323e232761d90b4ce96ddbba1041/docs/quality/onsite-weight-acceptance-20261229/README.md)；合成主机证据15/15，7单元、21个方法、41次计划执行|原生0/41；真正双端传输与非空档案正向升级另计|
|桌面运动 SD02|[b89ca71](https://github.com/ybochuan/HealthDesk/blob/b89ca718ef402336227b33be1c9867e529aa1e1b/docs/sport/sd02-b-weather-family.md) Codex记录 Linux90/90（含新增7/7）、default5/5、旧core6/6、前端420/420；W12原容量独立1/1，非满容量混合库；原T01[2518352](https://github.com/ybochuan/HealthDesk/blob/2518352212ec5e0c0941e72a15eb86c5c0161a16/docs/sport/sd02-t01-tx-helper-evidence.md) Linux19/19|Windows T01硬门保持，W12和限定家庭范围Windows另验；源和证据文档已核对，未独立重跑 b89ca71|
|M8 08a/T08|已冻结升级APK对与非空归档验收计划，[全量路线](https://github.com/ybochuan/HealthDesk/blob/018bf651b05a582822e0aff07db585b01ac2311f/docs/quality/healthdesk-full-function-roadmap-20261229.md)|同appId/同签名新versionCode，真正非空SQLCipher/Keystore正向保全与回滚，不能用旧空v5样本代替|
|D6|已完成隔离VM 0.1.2→0.1.3 真实更新及风险负控|不重复做日用覆盖、不构建日用，不对实际业务授权放开|

### 19:50 云端补充证据（不上主线）
- CI #23 第二轮实际 Release 关键 native/link/smoke 步骤54m53s（前置准备1m45s），失败后缓存 post未运行；其余四路实际 Cargo cache post 7–9秒、npm 2–5秒。当前只缓存 npm 下载内容、Cargo registry 缓存及索引。整份 workflow hash 使非依赖修改也产生冷缓存。先解决VM启动并全绿，再独立A/B处理 cache-policy 版本；维持锁文件、工具链、平台、lane隔离，不缓存编译构件、不改门禁、不预先触发远端运行。
- 桌面审查 [6ffab1d](https://github.com/ybochuan/HealthDesk/blob/6ffab1d9dc6e418129a2678e154c1f1b4b28f6bf/docs/quality/desktop-detached-record-receipt-20261229.md)：回执合成探针实际6次，正常挂载3/3收到，强制卸载3/3未收到；不代表可由实际UI触发。需浏览器延迟正常操作验证，确认可达才改父级回执所有权，维持锁、成员和旧回执保护。
- 医学参考 [dbefaf1](https://github.com/ybochuan/HealthDesk/blob/dbefaf1393c12efc6d8e83e162ad51fcb98ccfec/docs/quality/medical-reference-maintenance-inventory-20261229.md)：34来源、93双语段落、10条规则台账，生成器+原有测试共11/11；保留未知审阅字段空，不改医学内容或产品。此分支无需今晚实机；人工临床/许可核对另排。

## 二、最短关键路径（现场按资源允许并行，不强行占用手机）

0. **启动前检查一次**：等用户确认开始；Windows/VM在线、剩余磁盘、MSVC及Node24/Rust锁定依赖、WebView2可用、ADB/SDK API36 Google APIs x86_64镜像及KVM/虚拟化。记录现有VM/AVD和日用状态；只新建经许可的独立合成根，不删除旧VM/AVD，不动健康数据，不关闭加密/防火墙/安全开关。不在宿主新装不必要SDK，不擅自接管真实手机。若依赖不齐保持明确阻塞，不强行重复下载。
1. **Windows Release blocker（优先）**：冻结 PR #23 head 45dccf8/实际 tree 49cad3d，Windows独立checkout。按原Release验证步骤编译一次，保留Cargo JSONL/metadata、真实EXE及4 OCR模型/DirectML哈希、pre/post provenance；[诊断候选](https://github.com/ybochuan/HealthDesk/blob/68faaa2fe8b95d734e21bcd4c3e2b3bea9a9d44c/docs/quality/ci-release-startup-diagnostics-20261229.md)只调整同一EXE的测试脚本。实际运行隔离负控及正向冒烟，必要时以独立VM的真实窗口/进程、脱敏阶段（token file consumed、accounts/profile类别、child exit、counts、readiness）定位，不开生产DevTools、不扩大权限。只修实证根因；未绿不合main、不触发第三轮远端。
2. **Windows SD02 T01 与 H9 receiver**：在另一个明确冻结源目录分别跑T01 helper和H9 Core/SQLCipher接收，不能把同一构件的结果记到不同源码或候选。T01为SD02后续Windows门；[H9原生精确接收现场计划](https://github.com/ybochuan/HealthDesk/blob/96d47d973d1945a748c939166bd66dabeb28811b/docs/quality/od1-h9-desktop-host-plan-20261229/README.md) 单方法，用专用合成root，提交后失去响应/重开/原回执与拒重复原生证据；不启动真实网络。工具组的准备不当实际执行。
3. **Android API36（可与Windows分线，但避免同时占满内存和D盘）**：先独立 H8 synthetic AVD HDH8Current4K 与 HDH8Current16K 各8方法，再串行复用这两guest的相同页型执行独立构件 H9各9方法。每组审核SDK/page/ABI、app/test signer、原生方法日志、合成身份及权限拒绝边界，不能用普通设备或现有日用包替代。共34次Android计划执行，另1 Windows H9方法；原包、证据和suite不串。避免因失败继续发送陈旧/取消/未知outbox。
4. **M8**：再使用独立 secure 合成guest HDT08Archive4K/16K 各3个负控方法，必须与H8/H9隔离Keystore和合成系统凭据。原计划41次含这6次，以及步骤2的1次。真实正向T08非空升级、同签名/版本有效对、档案恢复逐项对账独立，不因负控绿宣布M8完成。若资源不够，先完成H8/H9现有两页，再排M8；不删其他数据或用空档案替代。
5. **可选快速桌面UI**：如果已具备锁定前端构建环境，在独立睡眠候选跑全量web tests+build及焦点UI：新手录跨午夜/回拨偏移分别选择，改日期后复位，春季不存在时间拒绝，历史只改备注不改变 frozen offset/zone。云端Node逻辑绿并非Vue/Windows已过。若锁定npm完整性失败，停止不绕过。不是今晚的P0，不因此延误步骤1–4。
6. **只在符合条件时推进**：真实M7 BLE、健康平台/厂商权限、M4实际双设备收发需要明确设备/授权，不重置/解绑实际设备；用户手机继续可用，必要时才联系。所有本轮缺失/拒绝/超时均记录，不标通过。最终进度表录入实际运行标识、精确源码、artifact及日志摘要和证据分母；由现场验证者独立复核。若只做到其中一部分，保留完整剩余列表，不强行把全部工作压在今晚。

## 三、需要用户做的最少动作

回家后确认电脑和VM启动、手机连接（只有实际手机专项才需要）。不需要手动执行长命令、重复下载、登录真实健康账户或签名材料。待确认后我按依赖先执行不占用手机的步骤1–3，只有遇到确需人机验证/真实授权时才请用户参与。三项新候选已各在独立远端分支，无远端CI、无合main、无日用构建。

## 四、现场第一轮实证（2026-12-29 21:00–21:07 CST）

- 确认 Windows 宿主在线，实际本机 main `f0fdf66`（另有未跟踪 .codex-attachments），未切换或修改主工作区，D 盘初始约 50.8 GiB；现有 SDK API36 双页镜像 revision 7 和 WHP 可用。无需提前占用真实手机。所有现场工作均为合成验收。
- **CI Release**：固定 68faaa2f 的诊断两文件实际 Git blob 与远端一致，在 Windows Node 24.22.3 运行 `node --test release-startup-diagnostic.test.cjs`，6/6、exit0。PR23 第二轮 Actions 无可下载构件，现有旧版 EXE 不匹配，不替代。宿主已有独立 Rust/MSVC 等历史工具链，待精确 Release 构件与隔离环境分时验证；未运行第三轮 CI，Release 启动与 post-smoke provenance 仍未通过。
- **H9 桌面接收**：本机冻结 f50aacf/tree 209d72cc 已存在，17/17 原 Git blob 精确；六文件接收 bundle 逐一核 Git/SHA256 全匹配。在独立 detached checkout 实际 preflight snapshot：17 blobs、3 DDL、2 SELECT；仅追加一段合成原生测试，唯一 tracked 修改 tests.rs，staged blob `59e9b94c09c32a15fdd87f7b43e02707720fef88` 及 SHA256 `6c333ffbfccf5b1c5687cd09cbb09fd351ba7cd765a68fe3bd9b797f4748f7d9` 与固定锁一致。Windows Python 主机原 test_host_plan.py 20/21，原 test_preflight.py 15/16（SQLite 3.50.4）；两项错误均为本机创建测试符号链接 WinError 1314，非业务断言失败，未启用开发者模式或提权。另在合成目录创建实际 Windows junction，严格 host checker 出具 linked path 拒绝（exit0）。原生接收 Rust 0/1（尚未编译）；完整正式 packet 仍需独立原始 source_before 和其余实际观测，不用当前准备替代。
- **SD02 T01**：本机冻结 checkout 2518352、原 Cargo.lock、4 OCR 模型、ORT 文件均核验；实际独立单 worker `cargo test --locked --offline --lib --features sport-workbench-candidate activity::transaction_tests::t01_actual_member_owns_rollback_and_commit -- --exact --test-threads=1` 已启动，在依赖编译过程中宿主连接暂断。尚未取得 native exit/通过；重连先看原日志及 exit，不重复启动。
- **H8/H9 Android**：H8 冻结 product cae76e5/tree dc84803，34 原始 blob、4 overlay 均核对；已有镜像，不下载；专用 HDH8Current4K 已创建且未启动，严格离线 Gradle `--dependency-verification strict --max-workers 1` 开始，在编译期间连接暂断。Android native 仍 0/34，T08 仍 0/6；重连只承接已有构建后再启专用 guest。
- **健康知识库**：用户单独授权本地 Codex，HealthDesk 项目下 HK0–HK1 已启动（GPT-6.3 Astra Medium，独立候选工作区），依据 [631b329 方案](https://github.com/ybochuan/HealthDesk/tree/631b329763b433a45a829c97a284ad6aedf2333f/docs/health-knowledge)。保留现有 33 项及旧读链路，144 个只是候选方向，不宣称已审核或已发布。
- 本轮尚未完成实机门；不得将准备与 host probes 计入 41 次 native 分母。无 main 合并、无日用版构建、无新远端 CI；D 盘资源限制下按分时策略继续。

## 五、H8 4KB 实测与现场继续推进

- 本地严格离线 Gradle 真实 65 个任务完成 exit0，2m29s；app APK 39,797,516 bytes SHA256 `33b5632c4fbae91c95f045a55c6f608351e42b8a8b729a0cb8b25e34bcdcbf0b`、androidTest APK 2,836,938 bytes SHA256 `d2271a22acbce2a5ac643658b3aed65bffc8914b6d19fac1c02affd0871e8a8d`。实际 v2 同签、权限/DEX、API36、6 ELF 与 ZIP 16KB 对齐，真实 APK 通过构建门。
- 首轮真实 Android16 dump 证据因 Packages 安装 User0 与 Queries User0 被旧工具重复计数而 fail-closed。仅修测试证据 parser：严格取唯一安装区和权限拒绝、全局拒非0用户，另外实际 `pm list users` 唯一 User0；新合成测试 RED/GREEN，最终35/35（原17+新18），旧工具冻结文件/旧失败保留。修复不是生产新功能或安全放宽。
- 4KB 新合成 guest 实际 API36/ranchu/x86_64、PAGE_SIZE 4096、airplane1、三 READ 权限拒绝、同 boot 前后身份；实际 instrumentation exit0，6.49s，OK (8 tests)，instrumentation code -1；八个方法各执行一次。前后拉回的 app/test 文件 SHA 与构建 APK 完全一致；root 实际读取 capture 和 instrumentation 原文件并重新计算 SHA256：`5c7c5ac50574e5e4f0f63f5ff7532898861e141d9ae7d613970f4fc4f8325ced`、`db6a9c024b87964a57487fcd908eb6d89fa3338ab449d2352b463c55fb395729`。原冻结 checker observed_count=8；capture 工具仍标识 CAPTURE_ASSEMBLED_NOT_ATTESTED，人工现场证据不能称为真实生产授权、实际 SDK 数据或真实手机验收。独立4K guest 安全关闭。
- 16KB 独立 guest 已实际冷启和双APK安装，API36/x86_64/PAGE_SIZE=16384、非兼容属性false/true、airplane1、User0；但 runtime permissions 段未出现明确三拒，R2 保持 fail-closed，0/8。第二次冷启动时包集合断言未满足，未重装/未放宽门、未跑测试。保留失败，最后一次只读复核归属与包/权限真实状态再决定下一步。H8 已通过8/16，H9 Android0/18，Windows H9 0/1，T08 0/6；总计划原生8/41，不包含真实正向档案升级。
- 21:20 SD02 OpenSSL vendored 已编完，继续编译 Tauri/ORT/image；连接曾暂停但按原 target 增量恢复，未取得 T01 native 结果。D 盘36.8GiB左右，禁止新 H9/CI 大型构建与新增 guest，当前组完成后分时协调，30GiB硬下限，不擅自清理。
- 健康知识库独立本地 Codex 报双包构建、检索、选题与异常包测试完成、原前端医学参考6项通过；准备旧 Rust reader 兼容验证，需要确认本地审批。尚未取得实际提交及最终复核，不宣称专项结项。无 main 合并、无日用构建、无新远端 CI。

## 六、SD02 T01 Windows 原生门通过与 Android 16KB 现场收尾（21:24）

### SD02 Windows 原生 Core
冻结 `2518352212ec5e0c0941e72a15eb86c5c0161a16`、tree `cb526d248608c03d93ad55d30eef44b28e4f78d3`，tracked clean。严格离线、锁定、Windows MSVC x64、隔离 synthetic Core；前一轮连接断续后的实际原 target 增量恢复，不使用旧二进制冒充。

| 测试 | 真实结果 | 时间 | log SHA256 |
|---|---|---|---|
| T01 transaction | 1/1, exit0 | 1.01s | cde98ccd3440abed0d36c53ccddb26dfd2ff6c1ea12f4ddc5a64683b565983d0 |
| RB01–08 | 8/8, exit0 | 14.76s | c6ca9e72f4b96f46c8ad69fce3629e84fe1a8f50476ea062d71bea6ab48f63b9 |
| 旧域 | 10/10, exit0 | 16.60s | 74ac740678a34e9e033a9a7bbf028384f21be6c77f8e3b0826c571ef143e66d5 |
| default OFF | 0 tests, 681 filtered, exit0 | 0.00s | e929ae4540ced05581440bb62dfbd149b10a612e6e016981b371d8f7905e51db |

真实 `cargo test --locked --offline --lib --features sport-workbench-candidate` 的 T01 exact/RB filter/旧域10方法；default 关闭 feature。实际 linked candidate AMD64 EXE 108,503,552 bytes SHA256 `274587ad5ef4ea4f67778fc7017f2d721948ee859b3ab5b6e9c8dcec303b672d`；default AMD64 EXE 108,330,496 bytes SHA256 `354000d3a5fd4f3888a3bcd633e1c29f67f05ecc59f80b8907127031b0c0f510`。实际 `--list` candidate 690 总、T01=1、RB=8；default 681总、T01/RB均0。汇总 SHA256 `f3b2568a346d8968bd3ad4ba776d05aed7ba4e474b71ea6de2bc22ffb748e78b`、本机证据汇总 `0f49724d08a6e679128ff7f1c9b3102969ec9f91fe86328e7564cd2681cfcdb3`。root 独立读取4份原测试日志、汇总、两份实际 EXE 字节大小并重算哈希，全与报告一致。T01 19/19 硬门通过，可启动 T02 候选开发；不等于旧EXE迁移、Tauri窗口、真实设备/IPC或安装/生产DB已验收。

### Android 16KB
最后一次同一专用16K guest 只读复核，实际三轮 launch 参数无显式 wipe-data/read-only；仍无法归因持久化异常。真实7轮(0–90s)包集合查询 exit0 但匹配0，app/test pm path 均 exit1；原第一次 runtime 权限段没有三项明确 granted=false，不能把未知/空/不存在当作拒绝。实际 cmd package help 没有 check-permission 子命令，pm list permissions -d 只列有限权限，不能证明全局未定义。未重装、授权、仪器测试；guest 安全停止。H8 4KB 8/8、16KB 0/8，H9 0/18；H8现场证据汇总 SHA `4655c33b739e3d89f2bec89e36168103bec094970679779f93199e864587ae1b` 也已由 root 重算。下一步独立核查 API36 r07 16KB image Health Connect 权限定义/系统权限控制器就绪和包持久化，保持原三拒标准。D盘实际34.74GiB，全部旧证据保留，H9/CI新大型构建待安全资源协调；不自动清理，不构建日用，不合 main，不触发远端CI。

## 七、H8 16KB 受控现场验收完成（21:35）

- 历史 e899bd2 同名 rev7/extension17 ps16k 曾真实完成 Health Connect initial/delta，原记录与本机四份文件哈希核对一致。Android16 AOSP PackageManagerShellCommand 的无 -g 分组查询并不枚举所有权限；原 pm list permissions -d 结果不能证明健康权限缺失。本次保留前两次阻塞、最后只读7轮，无覆盖、无权限放宽。公开参考：[AOSP Android 16 PM Shell](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/services/core/java/com/android/server/pm/PackageManagerShellCommand.java)、[PackageManager 文档](https://developer.android.com/reference/android/content/pm/PackageManager)、[emulator 参数](https://developer.android.com/studio/run/emulator-commandline)。冷启空包根因仍不下结论。
- 复用原专用16KB guest，不新建、不下载；冷启同一 boot 首先七项实际只读 readiness exit0，确认真实 HEALTH group 三权限、危险级别、系统 owner com.google.android.healthconnect.controller、Health APEX/service registered、controller enabled、公开 action 可解析。相同锁定APK、同签实际重新安装后原 R2 before 明确三项 granted=false，实际 API36/Page16384/x86_64、strict noncompat 值 false/true、airplane1、唯一 system User0；未 grant/revoke，未替换或放宽证据要求。
- **真实8/8 instrumentation**：exit0、4.434s、OK (8 tests)、INSTRUMENTATION_CODE:-1。前后证据完整且安装 APK bytes 与构建 app/test 相等，原冻结 checker verify_lane 分别 4KB 8/8、16KB 8/8 独立复核；boot 不同、APK/signer 相同。capture SHA256 `3eb133739ccb9687ca64a1142f18d00d0170ed9ed887af922e91da8c5f04590a`；instrumentation log SHA256 `5ae02bf08eb6c53f9675447cd903ac5beabac9b05c551417a76d0a3dc1b3a025`；test-plan SHA256 `7f158e780a893b2e453e7421fa7ae8d913c70689b7ad20fecbb2e1c1db2075a4`；readiness summary SHA256 `066c0450a769013d3312b59f096e29a119c21dfdad1ab1e31a7b30a3699c4ee3`，script SHA256 `90e44cd908e4e2f2eec6c2029e54fbd7f56bbf2b7aafc72b75b05c070a55f1df`。工具保持 NOT_ATTESTED，真实现场日志是独立人工验收证据，不等于厂商/真实SDK授权、真实手机数据、冷启持久性或正式同步。
- H8 **16/16**（两个页型），Android总体16/34，含Windows接收和T08的计划总体16/41；H9 Android0/18、Windows0/1、T08 0/6。guest 已安全停止。下一步 H9普通 preview/app-test 独立冻结构件与同专用guest的串行验收；其普通包不请求健康读取权限，不把未定义/未知或缺失等同于授权结果，不共用 APK/分母。
- CI：本机 Rust/Cargo fingerprint 与实际 PR23 Release job key逐字一致；Cargo锁定 registry 557/557哈希，Windows x64 npm tarball 90/90完整性，4模型与 DirectML 哈希匹配。开始 C用户目录隔离 target 的精确候选编译，D仅冻结checkout；原 Playwright 1.57.0 缓存缺失，按正式依赖审批处理，不用旧版本、不启生产、未触发 CI。D约34.08GiB，至少保30GiB；C保50GiB。其余 SD02 T02 [承接](sd02-t02-handoff-20261229.md)，两树独立；不合 main、不构建日用版。

## 八、合成 Git 测试隔离整改（21:38–21:41）

**事故与影响**：H9 host test 误将真实 detached worktree 当 `--snapshot` 输入；copytree 连带复制 .git worktree 指针，临时 fixture 的本地 Git name/email 设置误作用于真实仓库共享配置。测试被阻止，未进行 stage/build/native，立即停写。实际 root 检查最近五个 main commit 的 author/committer 均同一用户 GitHub noreply 署名；仅两项 repo-local Git 身份字段按最近提交一致身份恢复（原配置旧字节无备份，不冒称逐字恢复），实际 main HEAD `f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88` 与 tracked 状态不变，原有 .codex-attachments 未跟踪；21:38 后可见 all refs 合成署名错误提交数0，KB候选 21:26 的 `dea1899` 署名正常。未读取/修改凭据、全局配置、历史或业务数据。用户已获知。

**防复发硬要求**（仅测试隔离规程）：
1. 原始源快照只通过显式文件白名单与固定 Git blob 导出，目录内不得含 .git 文件、目录、worktree 指针、reparse/link 或其他仓库元数据；不直接复制活动 checkout。先核定每文件 hash、根路径是新建明确隔离目录，并断言 `git -C snapshot rev-parse --is-inside-work-tree` 非0。
2. 每个写操作（含 git init/config/commit）前确认 fixture 真正的 Git git-dir/worktree/path 都在独立临时根；不能复用真实 repo 的配置、对象目录、worktree 指针、环境 Git 路径。单测脚本未来应把这些检查做为 fail-closed 前置，覆盖 Windows worktree pointer 负控，不放宽 symlink/reparse拒绝测试。不要切换/清理活动项目。
3. 对真实仓库只读记录开始与结束 HEAD/tree、branch/status、必要 repo-local 作者/提交者字段，不读取秘密配置；fixture 实际出口异常保留，立即停写并核对。禁止重写历史或凭猜测恢复原字段。
4. 下一次 H9 host run 用无.git的独立25-file纯快照；实际 overlay staging 由冻结工具在明确单一干净 detached checkout独立执行。主机测试结果与 Android native 分母分离，Windows 创建 symlink权限不满足保持错误/未证，不提权或启用开发者模式。修复测试 fixture 设计不等于放宽正式安全门禁。

CI同晚的隔离 Release：R2 精确 head/tree，真实19项 Node release contracts 15过、4项文件 symlink fixture 创建 EPERM，本机严格原门失败即停，未声称正式门通过；为定位启动故障另立独立本机 Release 链接诊断，不改 workflow 门禁、不修改Windows权限、不用 junction 冒充文件symlink，保留原失败证据，真实启动仍须独立VM及正式门复验。

## 九、H9 Android 4KB/16KB 实测通过与旧AVD退役（21:49–21:52）

- 原 H9 overlay `0cddb470fe31062b1bbcee25e06e2ae6f98e60c4`，base f50aacf/tree209d72...，25源文件/9方法实际 preflight/stage；真实普通 app/test 独立冻结 APK 与 H8 不同。独立严格离线 Gradle 65/65、2m03s exit0，API36、manifest原普通权限、DEX类只在test、单v2同签、16KB ZIP/ELF alignment通过。原host在无.git的纯25-blob快照重跑11/12，仅Windows测试文件 symlink WinError1314环境限制；真实仓库身份/HEAD/status复核无变化。
- 原专用两个页型分别同boot真实 HEALTH危险权限定义与系统服务ready，system User0/nonmanaged、实际普通 app UID三拒，普通包无HC请求，不把不存在当作拒绝；前后固定实际APK/test签名、安装回拉SHA、boot、飞机模式，无真正健康记录/授权/外联。每页原9方法实际一次，且前后各独立实际guard测试1/1不计入9。每页原冻结被动checker verified 9，保留 NOT_ATTESTED 语义。

| H9页型 | 实际主测试/exit | 前/后guard | capture SHA256 | 原 instrumentation log SHA256 |
|---|---|---|---|---|
| 4KB | 9/9 / 0，9.372s | 0.153s / 0.122s | 8aed117430f5813843010b4d4b5d0cbb7f8f46aa47d0fbce72662ceb76ab0a89 | fe0550068d7a9f84ec2f548c72a8af3dd061099ca0225262147400654d565514 |
| 16KB | 9/9 / 0，9.483s | 1.068s / 0.172s | 3844602dd2c623be04e088908ddd741d20af044c0f86ed5b2977e12fefac3d27 | 7507695056baa2763392dfd9c898caa3f0f16d75d1b8a47a13814ede6f8d295c |

两页不同boot、同app SHA256 `9b635ae64c512b82b63792c65b991c203fca9dd916498e1fa059bfdd90666c35`、test `bed58f87c9f7bc74797d9f49255c9f9d659b0535e10f64f6da7bef6718e5ef82`、signer `b62b4b6e300a1b3ba5f76fce76614543ecb1a32710c07b80e500cd3a7246ef00`。16K严格 noncompat false/true，原验收未放宽。**Android H8 16/16 + H9 18/18 = 34/34** 原生方法现场真实通过，guard4/4另计；Windows H9接收0/1，T08 0/6，当前原生计划整体34/41。真实SDK收数/厂商/真实手机/真实两端传输、正式档案非空升级仍未验证。

**安全防护候选**：额外合成输入快照和 fixture 独立Git目录保护，实际RED 7项未满足(6失败+1错误)、GREEN 7/7，旧冻结测试11/12仍真实保留环境限制。test_preflight.py SHA256 `10b5a0a5f1a65900cbc77989fa1d9ed830cd40ce77326f778f801c2b24a2eeec`、test_snapshot_safety.py `ff028ba1121cbed2bd91b5e39289affea672166e2a90fc57a49dcb726e340af3`；RED `8e2e2c72f537e63e555110d7c191069a1fe7cac5719a4880338e84aecc90956a`，GREEN `6c3d0e5dbd8038463710ad038de52cd662a12cfdaadbdc1bedfc8fa8478a6b37`。防护为独立测试候选，未合 main/未改变原冻结证据。

**D盘明确退役**：三个仅今晚使用的合成 guest 各安全 stop、无占用/reparse；AVD配置、launch记录、SDK镜像版本/元数据、APK和四lane实际证据另存。用户明确选择仅清理 avds、avds-r2、avds-r2-16k 三目录，root再次核对路径/子目录/链接/进程后删，实际空闲32.99→45.22GiB，释放12.23GiB。SDK两种API36系统镜像、四组证据保留；清理后代理独立重新计算全部四lane capture/instrumentation/APK哈希完全不变。未删业务档案/项目或日用，后续验收使用新独立合成guest，不将退役视为持久档案测试。

## 十、R2 Git 夹具防护、T08 4KB 与 CI Release 实证（22:35）

### 合成夹具防误写
独立 test-only branch [940eecb](https://github.com/ybochuan/HealthDesk/commit/940eecbb5663ef45905ab43e886961b536bb14ed) 以原0cddb470为父，仅三份测试/说明文件。复用纯25文件白名单/逐blob、无.git/reparse/不属于任何真实worktree，fixture 独立临时目录验证 git-dir/common-dir，避免环境变量指向真实repo；新增驱动自身同样校验seed，R2 9/9实际通过（原12项实际11/12，唯一Windows symlink权限失败，无绕过）。主线与冻结验收原证据未改。用户保留知识库两个 HK3 AVD，不再清理；额度用尽后经用户确认已正常关闭唯一核明的 HK3Fold4，ADB 成功空列表并记录活动锁释放；文件全部保留。

### T08 Android 4KB 旧档案负控
精确候选 `9915883c0de78417088b232faf4fd779875af02b`，25原始blob、固定6 overlay 文件与 manifest规范字节相符；严格离线 Gradle 65任务 exit0（1m30s），双APK SHA256 `018e91c72985cfafec42e6ae81edeea32b01606f193d80a4a2021c3dd4b7bcbd`/`db85288da6b01dae7a21f3f1a191c2bf9b9131ffbe50c6683734322171082755`，单v2同签 `9a6929b8bc0a06eab556da5387e74eb5953017e66687a1093d3187e47e711546`。原APK权限/DEX/API36/ZIP及ELF对齐/固定资产核对成功。首次runner局部变量名错误、另轮发现其他guest的fail-closed原日志保留，均未运行方法。

新专用4KB secure guest 实际 API36 r07/PAGE4096/system nonmanaged/三明确dangerous定义及HC ready、真实三拒与 airplane/WiFi隔离。真实新合成OS credential验证成功，系统真实认证30s不改，无真实用户PIN/数据。原3方法单次 instrument exit0、Time6.367s、OK (3 tests)、final -1；实际 credential至主组结束9.589s。前后独立原只读guard各1/1（2.201s/1.902s，不计主3），前后同boot、UID、安装回拉APK哈希、secure/unlocked状态真实；冻结passive checker observed3。root从原文件重算 capture SHA256 `cf48e321cbdc4d30a69556d079ba0f25193520d51c868052a82ccd25e1ea1608` 与 instrumentation SHA256 `16a24a456f41617272258f2d67bc5ec064ba7c0f036d66f0940cc4fa1d638536` 一致。H8/H9 34 + T08 3 = Android 合成原生37/40（合Windows H9 37/41）。T08只是旧HDMB拒写、不覆盖现有历史/回执和历史保全负控，16KB待跑；正常的非空档案升级恢复/真实传输/真实手机仍未验。

T08 4KB guest正常stop0。用户22:34明确同意只清理该已验收的合成AVD，root实查路径、无活动、无reparse、配置清单及capture hash后执行，D空闲30.57→34.60GiB，实际释放4.03GiB；metadata、验收原始证据、SDK、HK3全部保留。用户允许D余量低于30GiB，剩余T08设置20GiB硬下限；CI运行期间原D30保护线不擅改。

### CI Release 本机独立链接诊断
- PR23 `45dccf89a99db6b24664862816da1299ca13f3a3`/actual merge tree `49cad3d0ca4bd7ea5a2920927926d80444330e99` 实际精确匹配。Windows真实Node正式前置19项15通过、4项创建文件符号链接 EPERM；原 gate exit1保留，未启用开发者模式/提权/替换断言。v24.22.3/npm10.9.4是本机诊断工具，并非 hosted CI v24.24.0/npm11.21.3逐补丁同环境。
- 本机独立前端 npm ci offline 90/90实际，Vue/Vite通过；四个OCR、locked crates557/557哈希、原Rust toolchain fingerprint逐字匹配。首个 Release lib exit101 LNK1120（OrtGetApiBase / ort-sys link_error）。锁定 ort-sys 源明确 extra env CARGO_NET_OFFLINE=true 先于固定cache命中而跳过链接。独立诊断复用原C target，保持CLI --locked --offline，验证完整固定Pyke dist cache与SHA，仅清理该进程额外env flag，未改变正式CI/H9原plan/网络/代码、不允许联网回退。实际重新编ort-sys/ort/healthdesk，真实静态库及DirectML匹配。
- 22:31 retry exit0，原 Release lib **676 passed/0 failed/6 ignored**（87.35s），bins **57/57**（0.23s），真实默认零feature optimized Release EXE **78,927,872B**, SHA256 `94a6b2c9b6d6ffb723563d15e6ad50cd45acb68c2a8d2bb3d30b880203153930`、DirectML **18,527,776B**, SHA `9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1`；原OCR/DirectML与 pre-smoke provenance 校验通过。root 再读两份真实测试日志及 provenance/字节核对：lib SHA `5ec4fe4a285e7be4e45da0c6f00bdec184d6f9f257efe0c1445a9f067f812479`、bins `fd3579a9e82f8fee7eb39bcef2a70bdf2b44fcd39c7ded28cfe3df21377f74f9`、pre `0782f3c01557535f744edf50b8a3500c1625262b974ef5eec95ede968896c6df`。本机独立链接诊断通过，不是原 hosted CI构件；正式Node19门、VM真实启动及post-provenance仍未完成。用户的独立已断网发行VM可用于后续只读ISO交接；不安装日用或改生产DevTools。

### H9桌面原生下一步
实地读取 Hyper-V guest唯一网卡Disconnected，C free115360768000B（约107.44GiB），D free0B，未见可直接使用的Rust/Cargo/MSVC，Python visible为WindowsApps别名。正式固定D目录、离线 cache/ORT正确链接及真实Cargo新artifact layout未满足，原Windows0/1保留。用户明确批准先在独立Dot云Linux运行真实Rust+SQLCipher原H9接收方法（失响应重开/原子回执/重复拒绝）；Linux只验证核心逻辑，不冒充Windows原生或真实双端传输。SD02 T02另行云端独立候选，保留冻结基线及独立target。知识库Codex额度用尽，保留已有HK1/HK2提交（70f337a/dea1899/e8e0d65/e31a9da）和HK3候选及AVD，未派新Codex。全程无日用构建、无main合并、无第三轮远端CI。

## 十一、T08 16KB 实测完成：Android双页型共40/40（22:38）

经用户确认4KB退役后，独立新 `HDT08Archive16K` 实际冷启52.211s，冻结同一app/test和同一签名，页大小16384、API36 r07、noncompat false/true、真实三个 HEALTH dangerous permission definition 与控制器ready、system User0/native UID/nonmanaged、隔离飞机模式、secure/unlocked、原拒绝边界均保持。真实新合成 OS credential 验证后至主组结束 7.840s（30s窗口未修改，无真实PIN/数据记录）。原三项 instrumentation 实跑同boot单次，5.568s、OK (3 tests)、shell exit0、final -1；前/后独立原只读方法各1/1（1.863s/1.819s，不计主3），安装回拉原始摘要/身份一致，冻结 passive verify_lane observed3；与4KB boot独立、app/test SHA及signer完全相同。

16KB capture SHA256 `b0f8c3c870b1be163aa9b5b50fb5d6e7df89d758bd31ee260a0b06af4e07f3e8`，instrumentation log SHA256 `2c857436b0b676c1d0a765287ece35614ac363ee0089fe4910877562b2df4d6a`。guest正常stop0、runner exit0，16KB guest保留，未删除；D实际约30.41GiB，C独立CI链接已完成。独立原始证据与所有失败前置日志保留。

**Android原生合成计划总40/40**：H8 4KB8/8+16KB8/8；H9 4KB9/9+16KB9/9；T08 4KB3/3+16KB3/3，另H9、T08各前/后 guard4/4不计分母。合Windows receiver规划40/41（Windows0/1），不包括M8真实非空正向升级、实际真实手机、厂商接入或端到端真实同步。隔离发行VM断网确证，保留作后续Release启动；其无原H9 dev D盘/工具链，用户授权独立Dot Linux先实测真实Rust+SQLCipher，不能替代Windows。CI实际EXE/OCR/DirectML/pre已通过，正式Node原门和VM实际启动/post尚待；SD02 T02独立云端TDD RED/候选进行中。知识库额度用尽保持已提交与本地候选、两个AVD文件，未继续调用Codex。不合main、不构建日用、不启第三轮远端CI。

## 十二、22:49 后续实际承接与发行VM验收准备

- SD02 T02-A 云端最小独立候选 [b5c752198039e1621d42db211ffad0a2ce0b8acf](https://github.com/ybochuan/HealthDesk/blob/b5c752198039e1621d42db211ffad0a2ce0b8acf/docs/sport/sd02-t02-native-preview-linux-evidence.md)，父2518352不并 b89，仅5路径 test+candidate cfg、实际 Accounts/Vault/SQLCipher、临时Zeroizing票与真实guard，显式UTC FIT只读预览/检查/撤销。新增7/7（确定deadline缺接口 RED后GREEN，16.94s），候选联合28/28（含7，49.62s）、default旧域5/5（4.69s），默认681总/T01/RB/T02注册0，marker 6404原值、schema4/4。Linux临时库清单287依赖与正式锁逐项匹配，非完整Tauri/Windows。真实证据文档含日志 SHA；未开放产品/DDL/同步，完整时区/日期/offset/来源/冲突语义待后续T02，之后新候选Windows复验，再考虑T03/T04；不把历史测试跨树相加。
- H9 desktop 云端冻结源 f50aacf，272/272原blob、6/6原bundle、17/17原锁、4/4固定模型均 verified，唯一test追加blob59e9b94。Rust1.101.0、真实SQLCipher Core、Linux独立临时库清单无Tauri/动态OCR（不执行OCR），锁依赖离线编译中，指定方法尚未实际运行；Windows0/1保持，不声称真实传输。
- 发行VM ISO：原下载两次失败保留、同官方URL Range完整ZIP37,858,374 B SHA256 `97cde0e6f2bfc44422cdb37ea507ca06f257b8bd70852ee532d44684e46561fc` 与官方清单一致，Node v24.24.0官方便携含LICENSE、Playwright1.57.0，冻结真实EXE+DirectML/四OCR原hash、原19门禁+诊断6独立目录。实际只读ISO 224,702,464 B SHA256 `7f46e7d58114b66f3375dbb16f35c5c471e9b72ba1c93a9fb6f7288e8e21e9ac`、manifest SHA256 `277edfd6463d39583800ef0a771391dce3e4a1d9d177de93472eb4b3021fdd3f`，解包541/541逐文件尺寸与SHA一致。通过正常 VMConnect 菜单挂载隔离VM，guest实际通知 D: DVD HD_PR23_TEST。请用户在guest执行一次 `powershell -NoProfile -File D:\run-guest.ps1`，默认先独立核对原19和诊断与构件，只在正式门符合同批验收才起进程；如Windows文件symlink权限/脚本策略拒绝则停，不绕过。目前挂载已证，正式测试回执未收到；未确认启动成功，也未触远端CI。
- 健康知识库本地Codex会话因额度用尽而结束。已实际核本地分支 `candidate/hk01-631b329` 最新 e31a9da，HK0–HK1提交70f337a/dea1899，Python17/17、原Rust独立reader6/6；HK2 e8e0d65/e31a9da，离线Vue真实Edge6/6、WebView2 5/5、Node8/8、原入口6/6。HK3普通独立debug工程17个文件已暂存但未提交，实际APK构建66 tasks（5执行61命中）、4KB最终4组各7/7、16KB后续修订3组各7/7（不同迭代执行累计49，非最终同APK pair一致重验），分屏 adjacentWindow 尚有失败。源码保留、不重新调用Codex。33稳定指标、88段仅工程阅读、5段权利待查不进入正文展示，144候选指标方向非审核通过，新增医学内容审核0。HK4审定、HK5签名更新及HK6生产深链均未开放，未安装或推远端。

## 十三、22:53 Linux H9辅助实证与发行VM执行阻塞

- H9 云端真实原生单条接收测试 1/1，exit0，0.35s；同一原生ELF执行R3全组9/9（原8项+同一H9复跑，不作为10独立用例），exit0，2.59s。独立[证据 d57d5cc](https://github.com/ybochuan/HealthDesk/blob/d57d5cc57a4ee068a742c7eabaf890de77db2fb7/docs/quality/od1-h9-desktop-receiver-prep-20261229/linux-native-auxiliary-evidence.md)。ELF SHA256 `09623620d7a0390c547429a7799f96feac96afe7e763c8ee0620ddbe16c87f7a`，原生单测日志 `e264cd87fbad05e986c667219753353a3f9b313964b839dfbf7faf9dfadf2213`，R3日志 `2df5d129ec0f58b3bccb8f0676181c1a6d56b670a0be11a6d207c1e099289775`；实际SQLCipher链接符号及源271/272不变、唯一冻结test追加获复核。Windows正式0/1及真实wire未验，不等同跨端完成。
- 用户提供22:51虚拟机截图：管理员 Windows PowerShell 执行冻结光盘 `powershell -NoProfile -File D:\run-guest.ps1`，系统明确禁止脚本，`PSSecurityException/UnauthorizedAccess`；未运行脚本、未启动程序、未取得正式Node19及release smoke/post回执。不可将环境拒绝混同HealthDesk运行故障，不更改安全策略或绕过；保留独立构建、哈希和ISO，待后续合规验收方案。远端CI未重跑、主线与日用版未动。

## 十四、22:57 隔离发行VM正式实际回执

用户确认可运行后，读guest实际证据：`filesVerified=541`, `networkDisconnected=true`, Node `v24.24.0`, diagnostic6Exit=0, formal19Exit=0（19 passed/0 failed，226.988ms），ocrExit=0。前后冻结EXE 78,927,872 B SHA256 `94a6b2c9b6d6ffb723563d15e6ad50cd45acb68c2a8d2bb3d30b880203153930`、DirectML 18,527,776 B SHA256 `9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1` 均相同，source/tree/manifest与冻结证据相符。

真实启动：`launchError=false, childExit=3221225781 (0xC0000135 STATUS_DLL_NOT_FOUND), childSignal=null, token=file, accounts=missing, profile=missing, stdoutBytes=0, stderrBytes=0, attempts=1, lastProbe=transport-error, elapsedMs=525`；尚未启动至应用main/隔离token消耗。回执 status=BLOCKED，smokeExit=null。不能归因为CDP或认定post通过；保留guest原始目录和回执，下一步确定缺失运行时DLL，优先只读PE依赖/实际环境证据，不盲目安装、不放宽验收、不改变主线/日用版/远端CI。

## 十五、23:04 CRT 修复候选介质及 T02-B 保全

- 冻结EXE `dumpbin /DEPENDENTS` 实证直接依赖 MSVCP140.dll、MSVCP140_1.dll，后者链需 VCRUNTIME140.dll、VCRUNTIME140_1.dll。用户实际guest查询 System32 `*140*.dll` 只有 `msvcp140_clr0400.dll`, `vcruntime140_1_clr0400.dll`, `vcruntime140_clr0400.dll`；非目标CRT。原 `p1/package.ps1`、`offline.nsi` 与D6安装契约明确在EXE旁部署这四个CRT；裸Release夹具漏带。宿主已有官方VS Redist四DLL，AMD64、版本14.51.36247.0、Microsoft Authenticode Valid，原Q8四hash完全一致。按现有个人测试app-local契约补齐，不安装System32，不下载或改程序，不把授权扩展为对外分发。
- 新只读ISO `HD_PR23_CRT` 225,736,704 B，SHA256 `cf6d526b5cedb6d56004974b93b6ea89fe383c59bf0e1997a70c6c6fbb417f1f`，manifest SHA256 `5ef5fa54109e5a03e8a41a1f5969ceae67347c19c11b3bd273d2bb69cfb3e8c1`，547文件实际解包逐项SHA相符。原541项539/541完全相同，README与launcher追加CRT receipt校验，新增4CRT+2证据；原EXE/DirectML、正式19/诊断6/OCR及实际启动入口完全不变，旧ISO与失败回执保存。23:04 VMConnect正常挂载，guest实际卷标D: HD_PR23_CRT，原脚本已结束、未输入命令、未变更系统策略；等待用户手动复验，未宣称启动成功。
- SD02 T02-B 原生环境意外重置，单次恢复仍reconnecting/offline，官方Rust1.101.0三包SHA校验成功，268冻结源码blob已按ref取回核返回SHA/长度但实际落地仅1。保全独立[未执行RED草案5fad6e8](https://github.com/ybochuan/HealthDesk/commit/5fad6e839307d1f70888673c910d3a4e4555dd1b)，父b5c，唯2文件（测试及实施交接），原7组之后追加4项前瞻RED，新增原生编译和实跑0/4，无GREEN、无生产实现。此前T02-A7/7与联合28/28仍独立有效，需后续稳定环境恢复后严格按RED/GREEN及Windows复验。主线/日用版/CI不动。

## 十六、23:06 CRT复验实际结果

新介质在断网独立VM实测回执 `filesVerified=547`, `networkDisconnected=true`, Node v24.24.0、diagnostic6Exit=0、formal19Exit=0（19通过）、ocrExit=0；原冻结EXE/DirectML及四个微软CRT的前后SHA逐一匹配 manifest。用户实际可见 HealthDesk 登录窗口（欢迎使用、登录/注册、空用户名密码、中英切换）。原DLL loader `0xC0000135` 已越过，实际 `token=missing`, `accounts=directory`, `profile=directory`, `childExit=null`, `childSignal=null`, `stderrBytes=78`, `stdoutBytes=0`。

正式 CDP `/json/version` 启动探测158次，均transport-error，80014ms，PowerShell回执status=BLOCKED、smokeExit=null，negativeExit未单独记录；实际已进入正向启动，不宣称单独负向回执通过。未执行post-provenance。原环境与远端CI失败阶段更接近，但不能据此确认同一根因。后续只读核验 WebView2 环境/实际stderr及官方启动参数、原CI证据，不延长超时、不改生产DevTools、不绕过门禁。主线/远端CI/日用版不动。

## 十七、23:09 PR23 CDP 针对性诊断评审（待实施，不是修复完成）

- 远端真实 run52472956444/job162328875313 同冻结tree的 `isolated desktop CDP ready []` 为原assert失败文案，不是成功。诊断6项证据只覆盖超时范围、失败闭合及路径计数，不代表真实CDP通过。源码中隔离声明静态字符串长度可能与78字节 stderr 对应，原文未采集、不能确认。正式tauri.conf `devtools:false`，Wry实际调用对应运行时安全配置；不能仅因该配置就认定根因。
- 优先测试 harness 分阶段脱敏诊断，区分启动、loader、隔离root/profile、WebView启动、transport、HTTP、会话、IPC，已知固定文本用枚举分类，其余仅计数与unknown，不输出动态端口、URL、路径、token、用户profile或原始stderr。仅下一轮断网合成验收观测本次测试实际WebView2版本/架构、启动退出与布尔/枚举式本次进程状态，不查其他进程完整命令行，不开放额外调试入口、不改变安全配置。
- 先对诊断本身RED/GREEN；原80s超时、1s探测上限、生产devtools=false保持，原负向无token、正向启动、隔离root、5候选false、更新禁用、64缺失命令、真实IPC与pre/post一致全部保留。窗口可见、目录成立、单项native均不替代正式门禁；只有确证故障类别后才评审最小测试侧修复。若本质为发布安全边界，保留正式阻塞，另作不开放生产调试入口的独立验收设计，经批准且真实验证后才讨论替代。今晚停止guest复验，未更改产品、主线、远端CI、日用版。

## 十八、23:20 主线归档与独立项目承接

用户明确收尾合并非知识库/运动工作台成果，实际更新 main `82bbc8e7229e8d1dbb9c54568364e2d34082f494`，父 `f50aacf`。准确比较仅选中9个 Markdown 路径、0删除，不变更产品源、可执行候选工具、CI、依赖。H8/H9/T08、D6、Android独立CI等证据及普通七域/06f计划被归档，不强合PR23或任何未验产品候选。原晚间文档历史继续保留，不整体合入。

原知识库本地会话用户自主恢复；23:20只读确证 active、最新commit `88d3e44`（17 files,915 insertions,git cached检查及scope核对exit0），4KB r3开/横/闭/大四日志各7/7，旧16KB r2三组各7/7，最终同版16KB/分屏续验。未替用户发Codex指令、未修改知识库工作树/主线。T02-B另获用户继续开发授权，本地 C 独立纯文件导出冻结1126+四OCR资源；初次archive EOL不符保留失败，改成专用冻结对象库的原始blob输出而非活动工作树，依赖核验中，0新编译/原生测试，不声称GREEN。

## 十九、23:23 断线前独立工作保全

T02-B Windows C盘独立纯文件环境真实重算 b5c tree `4463a6bff0596066a54ce6aebe224a553cb288a4`，1129 tracked、4 fixed OCR，非git/reparse；registry 557/557 crate SHA锁一致，ORT两文件核验完毕。C95.94GiB/D30.51GiB，未启动编译，新4项草案精确落地。CI R3仅独立小型源码与测试，基于68faaa2f锁定原两脚本，便携Node24.24.0实际新测试3项预期RED、exit1；两项缺 `createReleaseStderrClassifier` 与一项缺 `releaseFailureStage`，不是语法/环境错误。静态文字分块、未知/截断/大输入不输出内容和固定阶段枚举仍待实现，保留原6+19回归、CDP判定与生产围栏。未写入实现、未提交R3、未执行新VM/CI。

Windows连接自然离线，停止两项本轮继续编译/实现，安全保留源、草案、RED和锁依赖。用户仍有持续开发授权，待自然连接恢复在同一独立目录续跑，不重启机器、不重复创建、不得争用知识库/真实数据或降门禁。main保持82bbc8e纯文档归档。

## 二十、自然恢复连接后的独立进展

CI R3 [候选01c47f13](https://github.com/ybochuan/HealthDesk/commit/01c47f13a2288062b22e2fcb3168c0b4af9a4aa0)，父68faaa2f，3路径（smoke测试脚本、独立新测试、证据文档），实际远端ref/tree/blob核对。Node24.24.0，新3预期RED→3/3 GREEN，旧6+新3共9/9，原19+诊断9共24/28；同宿主同Node未改基线15/19，四例为相同symlink EPERM，保留失败，不代表正式联合全绿。固定枚举及脱敏计数，无原始stderr，原CDP判断、超时、负向、IPC及post不改；无新R3 Windows VM验收，CDP根因未证，远端push run0，不合PR23/main。

T02-B 固定草案tree b4064a22、1130 tracked+4模型，18份fixtures逐SHA重生通过，原隐藏2jobs runner启动初期短暂未见进程/输出，严格防重复复核确认原PID仍在，未启第二个runner；实际日志已出现依赖编译。只监控原构建直到真实退出；新RED/GREEN均尚未验收，保留草案与既有T02-A证据。

## 二十一、T02-B 原生构建监控断线

原唯一2jobs RED runner实际进展367条依赖编译记录（RapidOCR、Chrono及tzdb等），最后C92.89/D30.35GiB。连接自然reconnecting后transport恢复45秒失败，末次未取得原runner最终退出文件或确切缺功能RED诊断，当前新增0/4实跑，不推断失败或通过。完整冻结源、独立cache与原日志保留；自然online后先检查原evidence/t02b-red.exit.json、stderr及pid，不重启、不重复构建，只有真实正确RED才继续最小实现及GREEN。main/日用/CI不变。

## 二十二、12月30日 00:10 独立候选后续实证

- T02-B复连确认原初始真实编译RED exit101，预期19缺接口错误；最小实现新增4/4、初轮联合32/32。独立审查发现比较票在最终交付前失效和已证坏raw未释放边界；原A7/B4测试全文前缀保留，额外2条先编译RED，再仅hook真实2行为RED，最后最小实现GREEN。最终[独立 Windows 证据](https://github.com/ybochuan/HealthDesk/blob/35e41b6a4286dc5e9b40ae1ed76c886824125742/docs/sport/sd02-t02b-native-windows-evidence-20261230.md)：B6/6，联合34/34，默认681/T01/RB/T02注册0、旧域5/5，marker6404/schema4/4均exit0。最终提交35e41b6，父5fad6e8，实际3路径，产品默认无新增命令、持久FIT Unknown，不合主线/CI/开放功能。明确后续T02整合、跨树备份/同步、TCX和持久去重待处理。
- HK3用户自主恢复的原本地Codex最后提交5bdc4c1562e9afed5f5d090887a3d974878e830e（工程88d3e44），实际同一对APK九组模拟器51次（4KB4×7、上下左右实际分屏2/2、16KB3×7）；JVM3/3、Python17/17、Node8/8；物理折叠屏/ARM64/TalkBack/正式签名更新、新医学审核仍待，分支仅本地，不触碰/合并main。该专项下一步HK4内容与权威来源、版权/医学审核。
- D盘用户确认12个旧debug/build及incremental子目录，逐路径、重解析和精确字节核对后执行，实际删除12/12，获批逻辑25.54GiB，实际空闲从80.35到103.41GiB新增23.05；用户确认此前模型约50GiB为其本人删除。其他源、EXE、日志、知识库、Steam保留。该项不影响C盘独立T02-B。

## 二十三、00:13 M8及H9独立准备

- [M8 four-APK preflight 0ff1a2b](https://github.com/ybochuan/HealthDesk/commit/0ff1a2b22d222a7ea67593af9fddfc0cae5b888f)，父49ad3938，仅新增3个p0测试/说明文件。最终合成RED 33项32预期失败、GREEN33/33；两端原锁Git blob24/24只读复核。验证元数据并拒已知历史签名/旧APK、四角色合同、v3→v4、同包/SDK/target/未授权、来源及overlay绑定；返回METADATA_CONSISTENT_NOT_ATTESTED。无实际APK字节/签名/构建/安装/升级/非空原生正向，M8正式仍0。下一小步独立dry-run构建前置计划和合成测试，不会在未明确授权前签名/安装。
- [H9 Windows离线方案R2 940120a](https://github.com/ybochuan/HealthDesk/commit/940120afa4e5c4079991ce8c6e03f51b6822ac9a)，父96d47d9，仅新增64行纯文档。当前Windows宿主原锁557/557、四OCR和两ORT资源SHA均一致，真实固定 MSVC工具可观察。原ORT源码锁版本的CARGO_NET_OFFLINE=true在查缓存前拒链接，原验收0/1不能假称满足。新方案仍要求实际断网专用Windows、独立普通Git、锁和缓存核验、原正式manifest/feature及真实SQLCipher；仅提出受审修订变体，未批准未运行0/1，不改变旧门限或替代真实隔离，Linux辅助不等于正式Windows。
- T02-C从35e41b6独立推进，范围是TCX有效主源/undo、双Accounts真实history变化、真实barrier撤权、跨角色隔离、时间投影边界；保持持久FIT Unknown，先真实原生证据，再讨论T03/T04持久化与跨树备份/同步。未合main、未开放真实产品或触发CI。

## 二十四、00:19 新独立候选实证

- [T02-C Windows只读承接证据4c495b3](https://github.com/ybochuan/HealthDesk/blob/4c495b3e2693718e320ade1621c07df3a38ed4ca/docs/sport/sd02-t02c-native-windows-evidence-20261230.md)：父35e41b6，只2路径（测试与证据），原13条测试前缀逐字相同，原实现c6dd79c3不改。五组合成原生测试覆盖真实TCX导入/attach/select/undo、同成员第二连接真实历史变化、跨线程AccessBarrier revoke、跨成员/账号隔离、实际投影亚分钟边界；原实现直接GREEN，不人为制造RED。5/5、联合39/39、默认681/T01/RB/T02注册0及5/5、marker6404/schema4/4全部exit0。实际候选AMD64 PE、原始日志哈希及远端ref复核，无额外CI/主线产品变更。下一门T03受控引用/事务rollback设计验证，持久FIT Unknown保持，T04待独立门禁。
- [M8 dry-run c828fb2](https://github.com/ybochuan/HealthDesk/blob/c828fb2ad0174e8ae9bfa579e6726da944fb806a/p0/m8-four-apk-metadata-preflight-20261229/DRY-RUN-READINESS.md)：父0ff1a2b，3份新增纯测试/证据文件；真实固定24原blob及两份SDK36 metadata文件核验，26项RED25失败→26/26 GREEN，联合前33为59/59。实际CLI输出UNAPPROVED_DRY_RUN_ONLY、MISSING_NOT_FROZEN、native_methods=0/actual_artifacts=0，所有执行/批准false，无subprocess或写构建能力，不创建密钥/签名/AVD，不改变原门。源码/SDK metadata的有限核查不等于完整工具链或四APK签名。下一小步原生seed/observe测试模板草案及实际源码契约审核，未编译/冻结不冒称通过。

## 二十五、00:29 T03-A与M8模板静态候选

- [T03-A原生只读引用与旧布局真实rollback证据 f9f3ae5](https://github.com/ybochuan/HealthDesk/blob/f9f3ae54ff6a4179dc26647ffddcd2ba2e044e67/docs/sport/sd02-t03a-native-ref-rollback-windows-evidence-20261230.md)，父4c495b3，仅3路径（test-only实现、测试、证据）。真实RED32个预期接口缺失后4/4 GREEN、联合43/43、default681 T01/RB/T02/T03注册0、旧域5/5、marker6404/schema4/4均exit0，原18测试前缀不变。仅StagedSportRef strict内存 proof、原raw/hash/owner/authority/history/期限，TCX占用布尔是形状负控而非持久层真实互斥。唯一旧layout非法合成payload实插一行，旧ActivityEvent及list拒绝，同IMMEDIATE显式rollback，SQLite total_changes +1为尝试，逐seq raw/schema/version/reopen及原历史保全。没有合法新事件提交、DDL、正式SportRef、持久去重或T04。T03-B继续纯设计审查，保持正式gate。
- [M8 native模板草案ed00fc5](https://github.com/ybochuan/HealthDesk/blob/ed00fc5b15b7d2cb6ab4a688404ec2ac9426fa1a/p0/m8-four-apk-metadata-preflight-20261229/NATIVE-TEMPLATE-DRAFT.md)，父c828fb2，仅4新增test-only路径，RED37/37失败→37/37、另3负控RED→最终40/40，含前59联合99/99，old/new各17原blob34/34。真实源码接口只读对照，静态DRAFT_STATIC_CONSISTENT_ONLY、reviewed/compiled/approved=false、native0，实际签名/构建/安装/非空升级0。合成seed/observe草案自定义noBackup/DB路径隔离、真实OS认证必须独立实跑、两成员逻辑记录/原ReceiptKey比较；缺raw revision op/digest、原Home receipt、unresolved body完整证据，禁止反射/导密钥绕过。继续独立模板审查及合成raw witness设计，原dry-run仍MISSING_NOT_FROZEN。无新CI或main/产品改动。

## 二十六、00:36 关机前保全及云端承接

- [T03-B 设计3537abc](https://github.com/ybochuan/HealthDesk/commit/3537abcf30483c67761913d875d9ddeadb68a881)，父f9f3ae5，仅1份设计文档。冻结B1 typed fact proof、B2 owner/adoption/reconcile、B3实际旧TCX互斥和投影、B4 marker/layout inventory、B5恢复与wire版本拒绝五组，实际新增测试0；正式持久引用、schema及T04合法原子写/回执需独立审批与门禁，旧布局不能写真实新事件、旧票不自动commit。
- [M8独立模板审查e350571](https://github.com/ybochuan/HealthDesk/commit/e35057192a050e327c5a7856e7bf409d78018d16) 父ed00fc5，仅新增55行独立审查；old/new原versionCode均3、ContextWrapper不隔离包级Keystore、open(false)有writable恢复/状态预期变化，需区分raw原始证据和允许恢复差分，缺raw revision原operation/digest等、Home提交回执及未决正文。需严审独立合成app overlay、固定原生raw witness及同签四APK，尚未授权实施该overlay、未编译、native0，R1原dry-run保持MISSING_NOT_FROZEN。
- 用户要求健康知识库Codex内容提交推送后关机、后续云端。核对独立 `candidate/hk01-631b329` 原HEAD434c990，已提交六批HK4内容；第七批 `seventh.json`（18未审核草稿）和`test_seventh.py` 两未追踪文件，Codex额度中断，本地test_seventh因audit未接入7而RED。仅此两路径以明确WIP `[skip ci]` 提交 `79ea0f13bcd1b924bb331a5e100b921c829187ae`，GitHub远端候选ref实际验证与本机相同，push runs=0。工作树干净，无医学/许可审核完成宣称，无生产内容开放；未合main、不构建日用。用户授权正常关机前复核无编译/模拟器进程，shutdown请求exit0，Windows连接实际下线。后续仅独立云端任务，保留本地资料，待自然开机后再议正式Windows/安卓原生验收。

## 二十七、关机后云端独立续作

- [HK4第七批工程候选 c548ecf](https://github.com/ybochuan/HealthDesk/commit/c548ecfd1182feceb8a51d95746b7fb0658a3455)，父用户已推79ea0f1。19冻结文件逐Git blob核对，原38项4 KeyError:7 RED exit1；新增登记/回归后41项真实RED（1失败3错误），最小实现后两轮41/41 exit0。唯一4路径 audit.py、test_seventh.py、README.md、第七批review说明，未改原18篇草稿、原JSON blob或前6批审阅摘要；六份原审阅逐字相同。累计154篇/308段/105不同来源（指标71、预防38、训练/营养/睡眠各8、男性1、女性2、两性18），审核通过0。只工程注册/来源约束，不医学签核、许可分发或发布。原Codex分支、main不变，push run0。下一步只核现有来源官方可达及许可入口，不批准内容。
- [T03-B B1 synthetic 65d38ce](https://github.com/ybochuan/HealthDesk/commit/65d38ced8e0c343d465534b3b219883ec2f1d68d) 父3537abc，Python合成6/6（初始缺模块import ERROR不是行为RED）两轮；[B2 076a950](https://github.com/ybochuan/HealthDesk/commit/076a950db1e65aab9d219e37ce285d55eb1f19e7) 父65d38ce，B2 7/7并原B1 6/6重跑，均仅独立三路径Python/测试/文档。源、scope、事实投影、原始摘要、恢复mapping与历史anchor比对仅review/Unknown，不赋予adopt/send/commit/receipt/持久写权限。原生Rust/真实FIT/实际授权/完整跨端仍未验，后续应获批新严格codec/marker、实际原生resolver/正式布局与旧发行拒写/恢复及同步门，不叠加模型冒充原生。
- [M8 R2 3b28317](https://github.com/ybochuan/HealthDesk/commit/3b28317fa71c0a558ff492482b10f4485da980d5) 父独立review e350571，仅3路径静态源锁/测试/设计。old/new各19原raw blob共38/38匹配，补锁WeightTables/HomeTables；44项RED（4fail/1error）、最终44模板+33旧元数据77/77 exit0。103尝试中原dry-run26因其独立12文件/实际SDK夹具缺失setup失败，保留失败，不计77或宣称重跑通过。原Kotlin模板/dry-run未改、MISSING_NOT_FROZEN、native0/真实APK/签名/安装/升级0。独占descriptor有界写、根链接、真实credential及包UID alias、open(false)恢复差分为设计，raw witness app overlay未实施。仅云端、无Windows/VM/Codex/CI/main变动。

## 二十八、00:46 HK4官方来源身份复核

[独立来源核查 a6e9da1](https://github.com/ybochuan/HealthDesk/blob/a6e9da133df33d4e62db24d71ea93f5b38c67912/docs/health-knowledge/hk4/seventh-source-check-20261230.md)，父c548ecf，仅新增1份文档。实际公开官方页面11/11可读，标题/机构/页面日期11/11与原登记一致，3/3官方许可入口可读。CDC water更新日与审阅日不同，WHO Healthy diet具体页未见单独CC许可声明，所列权利细节继续核对，不以机构政策推断单篇、跨法域、翻译或第三方权利。保留18篇原reviewQuestion，0医学、版权或分发审核通过；原稿、规则不改，不发布，未新跑代码测试。主线、原Codex分支和Windows均不改。

## 二十九、04:18手机业务云端任务启动

用户01:01明确授权恢复额度后由云端Codex独立推进手机剩余业务，并由主协调者逐阶段审核后续发任务。04:18轮次核实已恢复、主线仍82bbc8e，实际创建并启动 GPT-6.3 Astra Medium 云端独立会话，当前进行中，首阶段06b1普通成员用药计划/服药记录（桌面revision与Android journal/parent、100有效计划、成员隔离、原子回执及未验证门）。随后普通06c1及其余七域按既有主线冻结设计衔接，06f独立私密门保持。不使用用户Windows、不以模型冒充真实Android，不合main、不主动远端CI/日用，不重复派单。当前仅确认任务启动，无新实现/测试通过声明。

知识库用户偏好统一简洁来源归属显示，无单独版权分类操作。独立[静态设计339312e](https://github.com/ybochuan/HealthDesk/commit/339312ea772235aadbe7a52f9cf8012171e83294)，仅1份文档：保留内部实际来源、stage/distribution/rights-hold及发布门禁，区分原文日期未知/实际核查日期、版本，现有只读URL/离线标识；HK4内容没有接读者，UI未改变、未经真实复验。

## 三十、04:18后Codex首阶段续接

[06b1-F1候选ce9b52f](https://github.com/ybochuan/HealthDesk/commit/ce9b52fbdf80c547c2b78d56418fa3ff3486e035)，父82bbc8e，16路径远端核验，默认M6实验门；JVM RED22项仅第101条超限未拒→24/24，原合同、50任务、Web medication4/4、Android策略34/34、27×2双语资源/默认门通过。采用旧日志可重放、新有效计划最多100（停用计数）及旧记录回执、MemberGate门和普通无外链记录，实际Android编译/Compose/SQLCipher/真实撤权或跨端仍未跑，新合成仪器用例未执行，不能称生产验收。未合main/远端CI。实际独立复核后，同一Codex会话已接受06c1普通月经小阶段续接，保留旧候选，默认门与06f私密边界不变。后续先核真实源码/候选/测试，不冒称真机。

## 三十一、04:35 Codex 06c1审查与06c2续接

[06c1-F1 e67782d](https://github.com/ybochuan/HealthDesk/blob/e67782dec15fbee2b0a9a2593545c7a98a3e5440/docs/quality/06c1-f1-local/README.md)，冻结父ce9b52f，远端2提交、27路径（实现26+记录页），复核实际CycleRules/CycleRepository/CycleState/入口及原生未跑用例。JVM首轮28中4 RED→最终29/29（旧24+新5），实际桌面cycle.ts及新Kotlin14/14同输出，旧合成26/26、Web周期2/2与用药4/4、Android策略34/34；宿主替身不证明原生。保留正常成员独立M6实验日志、修订父操作、日期重叠、开放期、缺记与不确定语义，默认关闭，不向06f或公共日历传播。Android编译/Compose、真实MemberGate/SQLCipher、恢复/同步及真机均未验；远端main与06b1原分支未改且push run0。已实际提交同会话06c2-F1口腔健康下一阶段，独立候选，不发PR、CI或日用构建。

## 三十二、04:43 Codex 06c2审查与06c4续接

[06c2-F1 4013510](https://github.com/ybochuan/HealthDesk/blob/4013510d5e5f945086f7665661f8bc5551af9a7f/docs/quality/06c2-f1-local/README.md)，父e67782d，远端2提交29路径（实现28+进度页），复核OralRules/OralEvent/OralRepository及旧围栏的6处明确接线适配和新围栏7处准确接线。首轮33项4 RED→34/34 JVM、实际桌面口腔统计15/15，适用字段56/77及本机事件重放14，旧143/143、周期14/14、Web三专题9/9、Android策略34/34，宿主替身仅状态冒烟。普通口腔护理/用品、同成员原墙钟记录、FDI牙位、未知/明确0秒、历史更正作废恢复；不触药柜/临床/通知/真实同步。新增原生用例未执行，不能证明真实SQLCipher/MemberGate/Compose/设备/备份。main不动、push run0。已实际向同会话发06c4-F1生活指标小阶段，从精确候选承接；先生活指标，再饮食及同一water:mL事实，禁止双写。默认关闭，不合main、不触远端CI/日用。

## 三十三、04:50 Codex 06c4审查与06c3续接

[06c4-F1 31d191a](https://github.com/ybochuan/HealthDesk/blob/31d191ad25a73d9bce4638df7c85a211ecdeb365/docs/quality/06c4-f1-local/README.md)，父4013510，远端2提交27路径，实际复核LifeRules/Codec/Repository/State：单成员生活指标实验表，四类模板、不可变kind/unit、停用留史、全域expected与条目历史区分、精确十进制及缺记/未知/0、跨午夜仅展示分日。单water:mL本机预设标志并非桌面映射，不由餐食派生；批量import/undo未开放。首轮39项5 RED→40/40 JVM，17条输入对应实际lifestyle.ts 18分日片段与16趋势行逐字节一致，周期14/14、口腔15/15、Web四专题14/14、策略34/34、四专题宿主替身和静态围栏通过。原生测试源1项未执行，真实Android/SQLCipher/MemberGate/Compose/备份/设备/Rust均未验。main未改、push run0。已实际同会话发送06c3-F1/C3a本机餐次与模板，C3b真实饮水快捷依C4原生稳定，现阶段不双写、不实际启用；C3c关联等待权威事实。默认围栏保留、不合main/远端CI/日用构建。

## 三十四、05:00 Codex 06c3审查与06d1续接

[06c3-F1/C3a 83333d7](https://github.com/ybochuan/HealthDesk/blob/83333d71a1826aa2aafb276633886b7d0fee51c0/docs/quality/06c3-f1-local/README.md)，父31d191a，远端2提交34路径，复核实际MealRules/MealCodec/MealRepository：六类餐次、1–40食物、最多20标签、原份量缺记或0、归属日、版本锁定模板快照、修订作废恢复、原始来源与历史，1024事件/48KiB每条/16MiB总限额。首轮44项3 RED→JVM45/45，历史150/150、C3a适用字段75/75（剩8个外链明确不开放）、实际桌面餐次16/16、Web五域18/18、策略34/34；五组宿主状态仅替身，五个围栏复跑通过。C3b饮水快捷需C4原生、C3c关联需同成员权威，未创建新水库或自动写水事实。Android编译、真实SQLCipher/Compose/MemberGate/备份/设备等未验。main未动、push run0。已实际同会话派06d1-F1/D1a病程症状，独立候选，D1b/报告/跨域待后步。不发PR/远端CI/日用。

## 三十五、05:09 Codex 06d1审查与06d续接

[06d1-F1/D1a 08b6894](https://github.com/ybochuan/HealthDesk/blob/08b6894e55a63d160da22242d891ed9b7ec8fd08/docs/quality/06d1-f1-local/README.md)，父83333d7，远端2提交31路径；实际复核EpisodeRules/Codec/Repository，普通病程、症状、父子范围、开放期、历史修订、冻结接受日及明确时间偏移，父作废仅隐藏子投影，保留子历史；独立实验表限1024事件/8KiB每条/4MiB总量。初始49项4 RED独立复现，最终51/51 JVM，历史合成132/132、共同字段56/56、实际桌面20/20、Web27/27、策略34/34；六组宿主仅替身，六围栏通过。Android编译/SQLCipher/MemberGate/Compose/备份、设备、Rust与跨平台时区规则版本仍未验，D1b和外链封闭。main不动、push run0。已实际同会话派06d-F1/D0报告本机受限候选，原件与确认事实区分；真实媒体/相册权限/OCR/跨域连接继续封闭。不发PR/远端CI/日用。

## 三十六、05:12 06d报告候选因额度暂停

云端Codex原会话06d-F1/D0实际失败原因usage limit，最后可见历史合成198/198，首轮JVM55项（旧51通过、新4 RED）；原计划为合成文本原件会话内审核，不新增持久表，实际报告候选未完成/未推送，远端candidate/06d-f1-local返回404。账户5小时剩0%、周22%、credits0，工具返回预计北京时间09:20恢复；续查已调整到09:21，保留原会话并在额度恢复后按冻结父08b6894及现有RED继续同一报告任务，不重复派单、不换模型。已有六项源码候选已独立核对并推送。真实媒体/OCR/权限/原生/跨域仍封闭，main不改，无日用构建。晨间统一汇报，不夜间重复通知。

## 三十七、07:50 CI Release 诊断候选正式复验

用户07:46要求修复CI门禁。读取原run52472956444的实际job162328875313尾部：Release构建成功、四OCR资源与DirectML校验通过、前置provenance通过，随后 isolated desktop CDP ready 断言失败，aggregate严格拒绝。Linux云端从R3 01c47f13a2288062b22e2fcb3168c0b4af9a4aa0取回并以远端Git blob校验10/10，包括smoke.cjs、两诊断测试、原三个门禁测试、release-provenance/materialize代码、main.rs、workflow。Node24.24.0执行 `node --test p1/release-startup-diagnostic-r3.test.cjs p1/release-startup-diagnostic.test.cjs p1/gap01-release-gate.test.cjs p1/release-provenance.test.cjs p1/materialize-release-companion.test.cjs` 得28/28 exit0，原4项symlink限制在此次Linux已实际通过，不替代Windows。PR #23候选通过CAS非强推45dccf8→01c47f1，差异仅两诊断提交，原生产配置、DevTools、全部冒烟断言、CI拓扑不改变。真实新 [main regression run](https://github.com/ybochuan/HealthDesk/actions/runs/52640166045) 已in_progress、[Android run](https://github.com/ybochuan/HealthDesk/actions/runs/52640166034) queued；等待原Windows startup及aggregate实证，如失败依据新脱敏证据确定根因，不降门禁、不合main、不构建日用。

## 三十八、07:54 CI 拆分独立复审、当前 main 对齐与合并授权

用户明确要求复审CI拆分后合并。核对PR#23实际19路径、五个Windows lane依赖impact并行、可信base与两侧精确raw diff仅严格draft轻预览、full必需五路+impact/aggregate、失败/取消/未知拒绝，缓存仅npm完整性下载及Cargo registry/index（无target、node_modules或EXE缓存），天气测试仅debug正向、Release增加真实拒绝负控，维持锁、权限和产品。既有完整Windows run52640166045仍运行，不取消重跑。Android run52640166034实际34/34 policy后失败，job162899715423日志BASE_SHA=f50aacf25121cc007ac95fa923b6a50aa2444809，但checkout ab2b4a5c0dd37f90f6c152262cb11e4251c9e9fd，远端Git双父验证为82bbc8e7229e8d1dbb9c54568364e2d34082f494和01c47f13a2288062b22e2fcb3168c0b4af9a4aa0；严格身份校验应当拒绝。main从旧基线到当前9文档路径，无Android/产品变化；分支保护/rulesets API403，不能声称配置已核准。已保全新当前基线 [候选0eb683f](https://github.com/ybochuan/HealthDesk/commit/0eb683f9e6e891c4117379426a683ff8ba1f0448)，单父当前main82bbc8e，实际tree=1f5ed17cadf17b90e9f9b217a8a800ae334731d4完全同已检出的合并树，19改动路径，behind0、push run0。保全提交有skip-ci，不是可合并PR；等当前Windows实际结果，必要修复后以当前main重新创建无skip-ci的新正式PR，严格检查同一准确合并树的Windows五路及aggregate、Android完整8模式/合同/aggregate均成功再依据用户授权合并，不改其他候选或构建日用。未取得全绿，不得合并。

## 三十九、M8 08e实际源锁盘点及收尾矩阵

用户08:00要求M8收尾。实际独立 [08e候选2f85c1d](https://github.com/ybochuan/HealthDesk/blob/2f85c1dc87f27520ea040b25c53fc07bfc763650/p0/m8-08e-lock-inventory-20261230/README.md)，父R2 3b28317，仅4路径。独立云端从当前main82bbc8e取6 Gradle lock+verification metadata且父同blob，逐Git hash 7/7。实际Python3.12.16严格解析RED9项21子失败+1error→9/9 exit0，实际清单命令0；280唯一锁坐标全部有声明SHA-256，verification 520组件927构件声明，240metadata-only非弃用证明；普通/HC releaseRuntime同84坐标、debug分别86/97、AndroidTest80。84行CSV与完整280 JSON可重复生成，均非实际包payload/签名/SBOM或许可证审核。查SQLCipher4.9.0、Kotlin2.0.21、coroutines1.7.3正式标签许可，AndroidX源仓入口，仅来源线索，原NOTICE/真实分发待审。云环境实际无Android SDK/Gradle/ADB/emulator/KVM，无法执行正向APK升级；T08旧档案4K/16K负6/6既有证据不替代正向，08a原生/真实构件0。08a–e各自已列硬门与验收条件；08b Windows H9仍0/1，08c真实性能/隐私/折叠与回退，08d适用T01–T11，08e实际构件和签名/许可仍待。不触用户电脑/main/远端CI/日用。

## 四十、08:22 桌面运动 T03-B3 实际 Rust/SQLCipher 历史读证明

[独立候选473bfcc](https://github.com/ybochuan/HealthDesk/blob/473bfccd72ead066dcd361e4259444cb9543b916/docs/sport/sd02-t03b-b3-native-history-readproof-20261230.md) 父076a950，远端4路径全增。实际源251/251 Git blob，四OCR资源精确锁hash，仅3个Rust文件加test-only helper/测试，原代码字节复核，辅助Linux Rust1.101锁287包均来自原558锁（0新项），真实bundled SQLCipher/openssl。旧锁直接--locked因辅助依赖裁剪exit101，精确比对后实际--locked构建，后续--offline --locked。原生RED实际0/2 internal.unavailable，GREEN2/2；同树owner24/24+activity4/4+sport10/10=38/38已含B3，默认681注册无B3/运动候选，2旧布局拒绝及3 legacy活动合5/5。真实手录/TCX附加/选用/撤销后活动当前选用与live/retired历史来源区分，原raw seq/payload及DB stamp不变，错revision/旧ticket/不同成员拒绝，最终persistedFIT只Unknown。只读事务rollback、无实际sportRef/正式DDL/marker/产品入口、恢复或跨端，不把真实历史读证明当写入授权；Windows本候选未验。main不动，push run0，后续B4精确布局与B1/B2真实native resolver、T04等待续。

## 四十一、08:41 桌面运动 T03-B4 实际原生 marker/layout 读证明

[独立候选2b97404](https://github.com/ybochuan/HealthDesk/blob/2b97404edc7a638e88009beea2a724c464bbbcc3/docs/sport/sd02-t03b-b4-native-layout-proof-20261230.md) 父473bfcc，仅test门内子模块与证据，远端3路径全增。251/251冻结源Git blob，后250不变与原测试字节复原；四OCR资源原SHA，Linux Rust1.101+实际bundled SQLCipher/openssl辅助锁旧558→287无新identity。真实4项RED0/4→4/4，sport14/14、owner24/24、activity4/4、W12原两门各1/1共44/44（已含B4），默认681注册无B3/B4候选、旧域5/5。原门90个声明marker组合、80现代组合实测base与ingest/cabinet predicate一致；并非每个标记的真实原始库/回执全通过。关键旧布局风险：旧marker11+声明sport表/合成哨兵，冻结当前旧Rust只读open可打开；严格same_layout与本次fixture-only gate拒绝，实际源字节/原schema不变。验证未知marker、缺表、大小写sport名称、temp影子、原W12 live与归档标记拒绝。必须正式新marker与合法sport fact/event原子提交、旧Windows发行EXE实测；+3200只是非碰撞候选，不分配，不假称生产门修复。正式T04、B1/B2真实事实/采纳、B5恢复/wire、Windows尚待。main未动、push run0，无DDL/产品功能/日用变更。


### 2026-12-30 08:50 CST — SD02 T03-B5 原生既有合同回归
- `candidate/sport-t03b-b5-native-20261230@b848169e0a75cce0512d743918432a18df0735c2`，Linux Rust/SQLCipher 新增3/3；R3 11/11（含新增3），已有家庭恢复23/23、运动14/14、owner24/24；默认681注册无B3/B4/B5。仅测试候选，当前普通体重/睡眠/步数收件及历史回执恢复保持，未知运动/版本拒绝；Android CANCELLED 与旧回执不得作为运动发送授权，尚未原生验证。T04未放行，完整持久resolver/adoption、原子marker、正式恢复及旧EXE仍待批准与验证。主线未变。
- CI观察：52640166045 的 Release smoke 仍失败（子进程未退出，token missing、accounts/profile directory、stderr isolated-startup-notice、158次 transport-error），其他五项成功、aggregate失败；Android 52640166034 stale base 失败。未合并、未重跑。


### 2026-12-30 09:22 CST — 手机06d继续执行
- 实际额度5h恢复100%、周22%、credits0；原同一Codex会话06d中断turn failed，远端候选404。已送续接指令，admissionOutcome started、turn 01a2c48a-c912-7503-8c28-51f98cce9ca2。精确父08b6894e55a63d160da22242d891ed9b7ec8fd08；先检查旧RED和工作区，不声称完成、不合main/日用、不启真数据或权限。待结果复核后续下一阶段。


### 2026-12-30 09:27 CST — 普通手机第七项06d-F1/D0交付
- 独立核远端 `candidate/06d-f1-local@ac6b944e65df830f19f5caae585762dec074983c`，父08b6894、2提交29路径。源码58d74db；报告README、green.txt、host-green.txt、ReportSession/State核对。Codex实际日志称JVM56/56（旧51+新增5）、历史198/198、候选/确认122/122、实际reports.ts15步、宿主7组、围栏7、Node46/46、静态gate34/34。独立只读核分支和保存证据，未复跑；仅当前成员会话合成文本，无原件、真实OCR、持久Native、跨端或全面验收。
- 同一会话继续 D1b-A 无外链普通就诊事实/复查计划独立本机候选，turn 01a2c48f-0c9e-739e-8e9e-1b233ff2aaba started。D1b-B 真实权威链接及报告完成、C2b/C3c外链等仍关闭。main 82bbc8e 不变。


### 2026-12-30 09:34 CST — D1b-A 及 C2b-A 续接
- 独立核远端 `candidate/06d1b-a-local@063291c0cab88c4a3dd41f130a1e2e70e184389f`，父ac6b944、2提交31路径。Codex保存JVM61/61、12步实际桌面对照、宿主8组、静态围栏8、Node58/58、gate34/34。源新增实验就诊表与无外链九字段/历史、复用既有FollowPanel；原生测试准备而未运行。远端README、green、host-green核对未独立重跑；D1b-B关闭，真实权限/原生/跨端未验。
- 已继续 `C2b-A` 口腔无外链临床事实子切片，同一手机云会话 turn 01a2c495-73ad-773d-ba32-ea9cf41c68c0 admission started；真实复查/计划/就诊/药柜关联保持关闭。main82bbc8e未动，未触发正式CI或日用构建。


### 2026-12-30 09:41 CST — C2b-A 及 C4批量续接
- `candidate/06c2b-a-local@ea72aa33c07a81dbc1c488b6919adacf7e743496` 独立核远端、父063291c、2提交28路径、README/产品差异。Codex保存JVM65/65、共同向量68/68、含review旧15/15、实际桌面新混合18/18、宿主9/9、围栏9/9、Node58/58、gate34/34，未独立复跑。复用原口腔表新增六种无外链临床记录；review 只照录，不完成计划；旧器未知kind未证兼容，原生/真实权限/跨端仍待验。
- 已继续 06c4 C4 批量导入/撤销纯合同子切片，同一手机会话 turn 01a2c49b-c9c4-7365-8ff4-13611a81fc49 started。固定合成批原子约束，不开放旧布局持久import、真实文件、C3b水快捷、外链或跨端。main82bbc8e未动。


### 2026-12-30 09:48 CST — C4批量合同与联合原生准备
- `candidate/06c4-batch-local@73ab12170a05726531eb3572b20aec8b077dde5b` 独立核远端父ea72aa3、2提交10路径全为独立测试目录。Codex保存RED7/7→GREEN7/7、实际桌面对照116/116、既有65/65、宿主9组、围栏10、Node58、gate34，独立复核SHA/范围与README未重跑。batch.patch仅临时模型，Android以及旧事件格式不动；不开放真实导入或C3b。正式批量格式、容量、回执、旧版拒写、非空升级后验。
- 已发同一手机Codex联合原生验收准备/精确兼容审查 turn 01a2c4a1-b1ad-72e4-bfb7-470bb4736358 started。核真实注册/工具链；仅已有锁定离线环境可编候选，不装额外SDK，不启模拟器/Windows/CI/日用、不混06f或放开真实权限。无环境则形成最小执行清单和明确阻塞。main82bbc8e未变。


### 2026-12-30 09:54 CST — M6普通域联合原生验收准备完成，暂停Codex兜底
- `candidate/m6-ordinary-native@cd0f165ef0f0c5a25d28a2fc7004ab78895d850b` 独立核远端，父73ab121、1提交11路径全部独立验收目录，Android tree不变。Codex记录74 Android路径/141 pins、16类30源码方法，精确白名单普通9+共用1、前台1另行；解析器合成5/5、旧围栏9/9+C4、CI静态34/34。独立核README/变更，不冒为真机。云端缺JDK17、SDK36、build-tools36.0.0、Gradle8.11.1及缓存；未编译/签署、实际原生两页0/10各，真实MemberGate、Compose、Room/SQLCipher、非空恢复待验。旧前台脚本限HealthDesk_API36_M4，16KB不能直接复用。C2b新kind旧版拒写，C4批量格式，D0原件，D1b-B权威与06f独立安全门均保留。下一步仅已批准本机隔离完整工具链和真实测试；停止重复派单，暂停兜底检查，等待设备环境及后续指令。main82bbc8e未动。

### 2026-12-30 14:03 CST — 三线现场准备与独立设计复核
用户13:57同意先并行推进 M8、CI、桌面运动三项。实际三位独立子代理分别提交一份文档，root 独立回读、compare 均为各自冻结父 ahead=1 behind=0 仅新增1文件；无产品源码/DDL/CI/日用或主线变更，无新增原生执行、未调用 Codex。
- M8 [R3 e632ad8](https://github.com/ybochuan/HealthDesk/blob/e632ad8e6f644912957747297aa9548e7bc24813/p0/m8-four-apk-metadata-preflight-20261229/R3-ONSITE-GO-NO-GO-20261230.md)：复核真实两轨 DAO/MemberStore/outbox/原模板，明确原样本每空间2记录/5修订/1draft、2 home header/2 item/1 receipt、2 outbox 的待证据矩阵；旧 seed 先 reopen 会提前恢复在途状态，升级恢复需独立受审样本。官方 Android Os 未发现公开 openat，SecureDirectoryStream provider 条件性，必须实际 API36 验证，不假定支持。四APK、独立 witness、正向0，仍 MISSING_NOT_FROZEN/NO-GO。先审查实际 API36/工具链，不预占 AVD；若仍阻塞，优先已冻 cd0f165 普通域每页10方法。
- CI [R4 ec91c36](https://github.com/ybochuan/HealthDesk/blob/ec91c36d252851390b9f05a8a8ff1b05d8fd7d86/docs/quality/ci-release-startup-evidence-r4-20261230.md)：复查真实 run52640166045 原始日志、7/7关键 blob；一次性令牌被消费是预期，隔离后的158 CDP transport errors才是观察到的阻塞；实际Hosted run无artifact，已有VM旧EXE不同，不能冒充。下次优先固定现有合成VM/EXE，按原80秒门并行只读观察窗口、所属WebView2、参数是否生效、监听归属与错误大类；无根因证明不改门禁/盲重跑。Android仍精确PR身份失败，main82bbc8e不变。Windows新实测0。
- 桌面运动 [T04-A 28842a8](https://github.com/ybochuan/HealthDesk/blob/28842a8d08f54c94244082afd9a0167f4f1897c9/docs/sport/sd02-t04-a-persistent-design-review-20261230.md)：独立实查 activity::list(copy) 先于 extend且重序列化，不能声称原 seq/raw保全；90旧marker精确映射及所有 PRAGMA 写者需集中防能力位丢失，不预分配数字；首个合法FIT单场 source/fact/event/receipt/marker 唯一成员IMMEDIATE，恢复、旧发行拒写、W12与双端独立存储/同步合同逐门。先独立审查，native B1/B2模型续验、layout/codec及旧Windows EXE、再另批真实写；未实际放行持久化、未新增运行结果。主线和原候选不动。
- 今晚先实际 M8 go/no-go；若工具链/见证未齐，不把单独 app-pair当验收，先用可用 API36 合成槽完成普通域原生编译及白名单。Windows CI 只复现已知启动阶段并保持原门，H9 receiver 1项待实际Windows。完整验收后才安排合并、同步和正式发行。

### 2026-12-30 17:12 CST — 健康知识库 HK4/HK5 三路并行交付
用户17:03明确技术难度大的交 Codex，其他由小川判断。分支独立：main仍82bbc8e，原本地Codex候选79ea0f1不动；不接未审内容、不做日用/设备/正式发布、无远端CI。
- HK4 第八批 [cc23bad](https://github.com/ybochuan/HealthDesk/blob/cc23bad46c98a9fca91e2b08873ba0a6f436717e/docs/health-knowledge/hk4/README.md)，父339312e总ahead5，仅四路径（eighth-editorial-candidate.json/test_eighth.py/audit.py/README）。子代理实际独立 Dot cloud Python3.12.16、22源blob核对、基线41/41、7个新用例RED 9失败断言→GREEN7/7，全部48/48 exit0；八批历史摘要1–7保留。新增12篇24段10来源（10指标及男/女各1），原始官方/论文10/10页核查，合计166篇332段115源、81/144指标候选方向。Root独立核远端ref/diff/README，未独立复跑；所有四审均null，0批准，仍禁止入包、接读者/产品。
- HK0/HK4 [292c7b6](https://github.com/ybochuan/HealthDesk/blob/292c7b6b9c7c2624dd47759880e28bb5eceb9a2a/docs/health-knowledge/hk-evidence-review-20261230.md)，父339312e ahead1仅38行审查文档。5段旧库逐条候选出处及剩余条件，rights-hold保持；两条糖尿病原版原表仍0/2，不把2025中国基层不同文献当原表或修改旧规则。第七批3篇6段官方章节概念关联，0医学/编辑/双语/权利批准，未改正文与原值。Root回读并compare。
- Codex HK5 [首阶段6753e8e](https://github.com/ybochuan/HealthDesk/blob/6753e8ee7c27da2007af6643849773af585be839/docs/health-knowledge/HK5-synthetic-20261230.md) 父339312e，独立三个测试/证据文件，实际云端报告11/11合成、17/17既有Python、V1构建一致1/1、HK2 Node8/8，exit0。Root核验ref/diff/源码和证据，未复跑。固定合成信任根、包族、版本、撤回、回退内存模型。原V1/读者/CI未变。
- 同会话第二阶段 [fd954ef](https://github.com/ybochuan/HealthDesk/blob/fd954ef67ea6f77b249e58832ee8dc6d24d9c14d/tests/hk5/persistent/README.md)，父6753e8e ahead1，独立persistent三文件。Codex记录真实19/19持久化合成，11/11首阶段、17/17旧Python、V1 build1/1、8/8 Node；实证5个退出点，验签之前保守暂停读取使中断不错误回到旧包。Root核ref/diff/代码/README，未复跑。无独立可信防整目录回滚锚、实际磁盘写满、断电、并发及原生 Rust/Windows/Android；生产更新器未接线。两阶段已完成、停在复核，正式HK5及HK6待继续，不调用生产签名/渠道。

### 2026-12-30 17:28 CST — 健康知识库第九批与 HK5 第三阶段
用户17:21明确继续推进，技术复杂HK5交Codex，第九批由小川并行处理。Push均独立候选[skip ci]，main 82bbc8e 不变，不合main、改产品或日用，不开生产签名/正式知识包或CI。
- [HK4第九批520a447](https://github.com/ybochuan/HealthDesk/blob/520a44795c151752090c41dd638916a159dad333/docs/health-knowledge/hk4/README.md) 精确父cc23bad，ahead1/behind0仅4路径。子代理实际独立云Python3.12.16，基线48/48；新增7测试RED 10失败断言 exit1→GREEN7/7，完整55/55 exit0，九批逐项summary exit0；8旧JSON/8旧测试Git blob 16/16未变。新增12篇24段6个来源（10指标TIR、静息心率、HRV两型、肺量四方向、睡眠效率/WASO及男女膀胱常识各1），累计178篇356段121源、91/144指标方向；男3女4、两性18、训练/营养/睡眠各8、预防38。6/6原始页面实核查；PLOS CC BY4、ATS CC BY-NC4、JCSM权利待确认不冒许可，四审全空0批准、禁止分发。Root独立核ref/compare/README，未复跑。
- [HK5第三阶段e77de79](https://github.com/ybochuan/HealthDesk/blob/e77de790d63c4d8a8cd131e0bf061991ab3a2316/tests/hk5/contract/README.md) 精确父fd954ef，ahead1/behind0仅新增4份合同测试及证据。Codex同会话完成：实际合成整目录旧快照可恢复已撤回版本，独立测试预期能拒绝但不构成持久平台锚；Python3/3包含15连续向量，OpenJDK签名15/15（13有效2拒），第二阶段19/19、首阶段11/11、旧Python17/17、V1构建1/1、Node8/8实际exit0，root核ref/compare/README及实际测试文件未复跑。官方DPAPI/KeyMint均不能单独证实应用最新账本；各端独立状态/恢复协议和可信见证选型待批准，真实Rust/Tauri/Kotlin/API36未验。保护离线阅读需求：现有V1行为保留，V2正式启用需独立评估离线可信状态、恢复与防回滚边界，不虚称全快照防回滚。已暂停本轮Codex兜底监控等待下一批。

### 2026-12-30 17:37 CST — HK4 第十批与 HK6-A 业务入口映射并行完成
用户17:31明确开工，第十批内容和HK6-A设计独立。main仍82bbc8e，不调用Codex、不改生产代码/日用、不运行远端CI或设备。
- [HK4第十批b702613](https://github.com/ybochuan/HealthDesk/blob/b7026138d1cd0f5b61e1e1fad3490eaf9e8fdb63/docs/health-knowledge/hk4/README.md) 精确父520a447，ahead1/behind0仅4路径。子代理实际独立云端Python3.12.16旧55/55，新7项RED 9失败断言 exit1→GREEN7/7，完整62/62 exit0，10批逐项summary通过、前9原JSON与测试18/18 Git blob不变；Root独立核ref、compare与README，未复跑。新增12篇24段6页来源（5新1重用），10指标包含白细胞分类、B12、叶酸、LDH、TPOAb、TgAb；男性、女性成人基础知识各一。累计190篇380段126来源、101/144指标方向（70.1%），男4女5两性18、原稿保持0审核批准、禁止入包/接读者；6/6实际NLM来源页与版权政策区分核对，非专业批准。
- [HK6-A 864441b](https://github.com/ybochuan/HealthDesk/blob/864441b38fb1f3a4fe43b8e4188dbf2286d768fa/docs/health-knowledge/hk6-a-entry-mapping-20261230.md) 父339312e，2提交仅1设计文档91行，Root独立核初稿035c947及追加15行服务端说明/远端ref。冻结catalog33唯一ID/34来源全部引用有效、173精确词键跨ID冲突0；10/10桌面源码blob和4/4原生源码树同main。逐ID区分明确枚举、报告精确候选且手动确认、通用主题、未知入口；保留旧报告range/flag和旧V1，单纯查询不传人员/值/病历/来源凭据，业务按钮只固定主题ID，无搜索历史/自动出站/跨程序健康DB。已复核V1真实native IPC search UTF8<=512/limit1–100/offset<=4096，旧detail含rules，普通read前后版本/撤回与最多3重试，P4 analysis_generation与普通read独立，不能宣称普通ABA已解决；HK6新摘要与代数、默认OFF及匿名适配是待实现。五阶段原生/UI/包验收仍未跑；Android普通报告目前仅cd0候选，HK3/HK2独立，批准草稿0不接生产。下一步A1匿名合同测试与真实双端入口候选（另批评审），继续内容来源审核与扩充，不放宽HK5防回滚或发布门。

### 2026-12-30 17:47 CST — HK6-A1 匿名查询合同及 HK4第十一批完成
用户17:39明确继续，分别起独立候选。main 82bbc8e 不变，不改正式产品/日用、不调用Codex、不触CI或实际设备。
- [HK6-A1 a678be9](https://github.com/ybochuan/HealthDesk/blob/a678be9fefdff0080a318252cf82dfbcdbc636b0/docs/health-knowledge/hk6-a1-anonymous-contract.test.cjs) 精确父864441b ahead1/behind0仅独立测试文件665行（blob98f9f54）。子代理实际云端只读Node24.24.0 stdin隔离：初次stub RED13/13失败exit1→GREEN13/13；补主动检索/静态词来源RED 3/14失败exit1→GREEN14/14，读回相同源码再验14/14 exit0。覆盖33固定ID/9分类/173词键、业务白名单、报告样本/方法/显式确认，额外敏感字段拒绝且无echo、UTF8/pagination/control、包OFF/pending/撤回/错误状态、package/UI ABA、迟到与回跳拒绝；全是合成测试，不代表真实IPC/UI/零网络落盘、Rust/Kotlin及平台已经实现。Root已独立核ref/compare/代码结构，未复跑；后续A2 Windows、A3 Android独立候选与真实原生验收，旧V1和业务均保持。
- [HK4第十一批822a4e3](https://github.com/ybochuan/HealthDesk/blob/822a4e3a8c232ae698cdc12cd72755144a16f282/docs/health-knowledge/hk4/README.md) 精确父b702613 ahead1/behind0，仅4路径。子代理实际云端Python3.12.16，父26/26冻结blob核对、原62/62；新增8项RED 14失败断言exit1→GREEN8/8；完整70/70 exit0，历史1–10摘要逐项一致，24历史输入读回一致。新增12稿24段9个实查来源窗（8净增、1精确复用），10个候选方向RDW两型/尿pH/ApoA1、B及比/Tg/TRAb/TSAT/SHBG及成人男性LH、女性泌乳素两篇。现202篇404段134不同来源、111/144（剩33方向）、男5女6两性18。权威原页与日期/权利线索明确，论文许可版本待核，不外推研究阈值或诊断；全部四审null且批准0、禁止入包/读者。Root核精确远端ref/diff/README，未复跑。下一步继续按用户决定扩大内容及医学/双语来源复核，同时保持A2/A3和HK5原生门禁。

### 2026-12-30 17:58 CST — HK6 双端候选与 HK4 第十二批预备
用户17:51明确继续；三线独立。main 82bbc8e 不变，无Codex、远端CI、实际设备、日用、正式业务或知识发布操作。
- [HK6-A2 7b156cc](https://github.com/ybochuan/HealthDesk/blob/7b156cc3adc5be3d4a3c549b28c0f87396d929ee/docs/health-knowledge/hk6-a2-windows-candidate-20261230.md) 父a678be9，ahead1/behind0仅8路径，8/8读回逐字一致。独立HK2 preview复用Reader.vue可选初始ID/privacy，默认OFF、仅合成33项空正文资源，明确报告/趋势合成条件、匿名固定ID、回跳代数/CSP；原生产/V1/业务及IPC不变。Node24.24.0真实stub RED 6/8失败→8/8，附加冻结实际catalog.ts内存加载及取消/撤回闭环总10/10，原A1 14/14，exit0。Vue/Vite/compiler-sfc缺失、只读云；Vue编译/浏览器/WebView2/真实DOM/网络数据零观察、旧V1运行回归均未验，不代表Windows真实接线通过。Root读回ref/compare/证据与关键候选文件。
- [HK6-A3 1160d04](https://github.com/ybochuan/HealthDesk/blob/1160d0476ec3657f8a59ed1b091e8e17c9c60169/docs/health-knowledge/hk6-a3-android-host.test.cjs) 父a678be9，ahead1/behind0仅独立276行Android宿主合同。真实Node第一轮RED10/12→12/12，第二轮稀疏数组RED1/13→13/13，原A1 14/14，候选读回后13/13。实际HK3 exported launcher、pending/synthetic、临时SQLite与测试receipt不能直接充作已审业务入口，未来普通App内部非导出候选仅复用Compose布局；禁止现有外部Intent/业务负载，普通域/公共入口与代数、锁/切成员/后台/迟到/回跳门。缺Kotlin/SDK/Javac/Gradle，原生及UI0，未改manifest/产品或权限；下一步Kotlin test-only与真实API36双页。Root核ref/compare/源文件，未独立重跑。
- [HK4第十二批待登记交接 d9b6227](https://github.com/ybochuan/HealthDesk/blob/d9b62271cc50f0659684ade15a8456daf3f6eb00/docs/health-knowledge/hk4/twelfth-preflight/README.md) 精确父822a4e3的草稿2eac18d及后续交接只新增4文件；草稿12篇24段10方向，9源（4重用5新），四审null/禁止分发。两次Dot cloud连接失败（HTTP503，随后exec-server transport disconnected）导致Python/临时写权限实跑0。为避免未引用blob丢失，Root把原代理提交未执行 audit.py.in/test_twelfth.py.in 完整blob放入独立preflight目录，原audit注册与11批正式工程摘要不动，后续仅隔离实际RED/GREEN后登记并复核1–11历史。现工程有效统计仍202篇404段134源111/144指标、70/70；第十二批预计累计214/428/139、121/144，仅待验不计已通过。用户电脑未连接，未用模拟结果冒充。待云端自然恢复或晚间本机已获批环境后执行交接，优先M8不被知识库验机占用。


### 2026-12-30 18:28 CST · HK4 第十二批工程登记完成

- 独立云环境恢复；候选 `candidate/hk4-twelfth-dot-20261230@f05755027e61dbb307f2759e08f17178c650333d`，冻结父 `d9b6227`。输入 48 个文件 Git blob 一致，首轮因冻结选题文档未导出失败，补齐原文件后旧 70/70；新 RED 8 项/12 失败断言、退出 1，真实 GREEN 8/8，完整 Python 3.12.16 78/78 退出 0。第1–11批 summary 与基线逐行一致。第12批 12 篇、24段、9来源（净增5），累计214/428/139，指标121/144，剩23方向；四审批准0，未入包/读者、未改产品。提交差异4路径，其他1541个 blob 不变，main 82bbc8e。18:30 预定复验已提前完成，取消重复执行；M8 优先事项不变。


### 2026-12-30 18:37 CST · HK4 第十三批与运动 T04-A1

- HK4 独立候选 `candidate/hk4-thirteenth-dot-20261230@bc28bbeff919a24a236deb72c92322abce7d32d1`，精确父 `f057550`。12篇/24段/9原页，净增8；累计226/452/147源，指标133/144（剩11）。实际独立云 Python 3.12.16 基线78/78退出0，RED 8测试16个失败断言退出1，GREEN8/8退出0，全量86/86退出0，历史1–12摘要未变，13入口12/24/9/批准0、24段摘要生成。根复核分支、唯一提交及4文件差异，四审null，不入包/读者、不分发；main 82bbc8e 不变。第14批已接续 123–132、144，未完成。
- 用户18:32同意使用 Codex 6.3 Astra Medium 推进运动 T04。原云会话 6b334143-a880-83ee-8651-6e3741c2110c turn 01a2c682-67dc-72d1-ad4c-5e9e2d6e11b3 进行中，父28842a8，计划独立 A1 native B1 只读 resolver（非正式唯一持久事务 B1）。实际 native FIT CYCLING/多 metric/None 及端点与原 B1 Python RUN 模型不同，不得直接移植。保持生产OFF，不指定正式marker、schema或IPC，无真实用户写/发送，非Windows实测不可替代。用户18:35要求以后新开会话减少额度浪费，已调整 A2 承接；不打断当前 A1。晚间M8优先不变。


### 2026-12-30 18:40 CST · HK4 144/144 指标选题草稿完成

独立候选 `candidate/hk4-fourteenth-dot-20261230@f9467e6d835ed20f9853ac2420ddd3d6245a9512`，精确父 `bc28bbe`；新增11篇/22段/13个原页，累计237篇、474段、160个不同来源页，冻结v1.1指标选题144/144、剩0；男性6、女性7、两性18、预防38、运动8、营养8、睡眠8。独立云Python 3.12.16：父51/51输入Git blob逐字核对、86/86基线，8新增RED/16个失败断言退出1 → GREEN8/8，完整94/94退出0；历史1–13 summary逐字相同，第14入口11/22/13/批准0、22段摘要。冻结 SHA256 `e90e9645f8aa35bc70965af258a03e51eed4324a75771509e229b69ed85c95b3`。根复查唯一提交4路径、13来源/11文章/22段、四审null、main 82bbc8e 未动。原始来源日期及限定权利仍独立核验，不凭出处判断许可。工程草稿覆盖100%，不是数据映射或专业审核/上线100%；禁止分发、入包或读者接线。下一步以精确冻结稿进行逐篇证据/语义及来源权利审核清单、HK6双端候选原生验收；今晚优先 M8，暂不触日用/CI。


### 2026-12-30 18:42 CST · SD02 T04-A1 完成，A2 新会话承接

- A1 独立候选 `candidate/sd02-t04-a1-native-dot-20261230@54b833d8ba77e6592e0d4b80c6def1b74d419627`，精确父28842a8。根核对远端HEAD、唯一4路径差异、cfg(test)声明、独立内存SQL与证明逻辑及日志。原生 Linux 辅助（非 Windows/Tauri）RED 缺末段0/1退出101，GREEN7/7、固定构件联合85/85（Accounts31 + sport14 + activity4 + R3 11 + family23 + W12 2），均退出0、0失败/忽略，default681注册无候选、旧5/5，模型B1 6/6、B2 7/7另列。只读复用 native CYCLING解析/owner/held raw/投影与完整事实段，None区别0、合法终点多指标、拒修改/跨成员/ABA/过期与晚撤权；成功 READPROOF_ONLY/PERSISTED_UNKNOWN。未验证Windows/旧EXE/Android、无生产持久写/marker/DDL/IPC/grant/发送或CI，main 82bbc8e 未改。
- 用户18:35要求新开会话减上下文浪费，18:42已成功启动 A2 Codex 6.3 Astra Medium 新会话 `6b34dffd-cc10-83ee-8745-f6da657ea0dc` turn `01a2c68a-ffec-74db-903f-6b5a2147f90c`，独立候选 `candidate/sd02-t04-a2-native-dot-20261230`，仅 native B2 所有权/restore mapping 只读合成证明（A1精确父），禁止正式 adoption、grant、receipt、scope扩大和持久业务写。A2结束即停于A3之前，不影响晚间 M8。跟踪任务已改为新会话。


### 2026-12-30 18:50 CST · SD02 T04-A2 暂停

A2 新 Codex 会话 `6b34dffd-cc10-83ee-8745-f6da657ea0dc` 指定 turn `01a2c68a-ffec-74db-903f-6b5a2147f90c` 终止，平台风险检查返回 failed（无本轮结果或运行证据）；远端 A2 候选 ref 查询404，未形成可验证提交。A1 `54b833d`、main `82bbc8e` 仍精确不变。停止重试及自动承接，A2 原生测试未验证；不绕过风险检查，不影响晚间 M8，其他工作可继续。


### 2026-12-30 18:57 CST · SD02 运动显示与统计口径只读复核

完成独立文档候选 `audit/sd02-display-data-quality-20261230@c50af8659219dac94ffee8c91243370829c1fc23`，精确父54b833d、仅新增 `docs/sport/sd02-display-data-quality-review-20261230.md`。实际核查显示、统计、导出及已有测试等11个 Git blob 与main 82bbc8e一致。纯 V8/Intl 时区算例 2026-11-01纽约重复01:30两种偏移、120/180分钟；实际源码 ActivityPage:87–89 仅用宿主 Date 单偏移且详情无offset，尚未实机复现。现有周统计按开始日归次数/距离/步数、时长按日拆；TCX原秒与含间歇统计分钟已区分，保留空与零。后续FIT显式来源（现导出仅TCX/manual）、独立活动/经过/间歇时间、原单位精度与真实零（合成FIT 56.5s/59s、1234.56m、HR缺失、0 W）及“运动步数”明确标识独立验收。无生产代码、构建、设备、CI变更，A2风险检查暂停原状，不绕过。


### 2026-12-30 19:03 CST · SD02 普通显示/民用时间修正两条独立候选

- 墙钟时间 `candidate/sd02-activity-wall-time-dot-20261230@4b33c5f628c59242d75e2948d07ee18408858632`，精确父 c50af86、一提交4路径（ActivityPage.vue、activity-time.ts、activity-time.test.mjs、证据文档）。复用 dailyTime clock/utcLabel，重复时刻需明确选择 UTC 偏移，原历史端点不重算，非法/春季缺失时刻拒绝，详情显示记录偏移。旧午夜表与统计分支不改。真实 Node24.24 只读云内存 loader 冻结18个blob：旧逻辑适配 RED 3/6失败退出1，GREEN6/6退出0，旧activity3、overview6、sleep1合计10/10退出0；非Vue/Windows或全量验收。根复查精确父/单提交差异后挂牌。
- 显示 `candidate/sd02-activity-display-dot-20261230@7c9a682f1beb63cb14f230e2508da46867768768`，同精确父 c50af86、ahead4/behind0、仅4路径(ActivityOverview、activity-overview、messages、test)。实际 Node24.24 基线10/10，RED 2失败退出1，GREEN12/12退出0，4 blob读回复跑12/12；一项静态模板契约，非SFC或实际界面。运动步数与全天区分，统计口径说明，缺失—无单位/真实零保留0及单位，中英标题，公式和圆环不改。Vue/Vite、Windows实机及全量组均未验证。两候选独立未合，main 82bbc8e 不变，不修改 T04-A2、不调用Codex、无CI或日用构建；晚间M8优先。


### 2026-12-30 19:07 CST · A2 业务数据验收准备及协作调整

用户19:06明确后续由小川处理、不交Codex。独立普通业务审核 `audit/sd02-display-data-quality-20261230@a037b50daa3c5d379d19b163fd448803909bfc71`（父c50af86、仅 doc `docs/sport/sd02-a2-business-data-checklist-20261230.md`）已读回核对7项：原详情来源/时间、原单位精度、圈与采样、重复统计、恢复后业务内容一致、旧TCX/manual活动兼容、双端显示语义对齐。基于冻结FIT合成原值书面验收条件，无新的运行证据、无生产实现；A2原生验证仍暂停、无候选提交，不重试或绕过风险检查；主线82bbc8e不变，M8优先。无Codex续派。


### 2026-12-30 19:10 CST · SD02 普通运动界面联合候选（减验机）

独立 `candidate/sd02-activity-ui-joint-dot-20261230@fd02cbd5ae2d82bdcc37869ec67138274dd6bcb2`，精确父 main 82bbc8e；未合main。两候选4b33c5f及7c9a682的8个互不重叠路径精确Git blob组合，另新增联合证据文档（仅9路径）。根核查26输入路径审查基线与main一致（2新增在两树都无），独立云导出26/26校验，真实Node24.24联合首次18/18退出0，增未改TCX后27/27退出0（时间6、概览8含静态契约1、活动3、睡眠1、TCX9），远端readback所有输入匹配后二次27/27退出0。联合只含普通显示/时间修正，不继承A1/T04额外测试、无A2/权限/存储/同步。Vue/Vite未安装、Windows真实界面与全量npm/原生0；待本机自然在线且M8优先验收完成后一次补验，不重复两轮，不改主线/日用/CI或调用Codex。


### 2026-12-30 19:23 CST · HK4 全量草稿审阅台账/日期备注

独立候选 `candidate/hk4-review-ledger-dot-20261230@59a8b3d90fa633739f044d40f66a495879d1eb1c`，精确父 f9467e6，7个新增文件（生成器、5测试、review-ledger README+4 JSON），53个冻结输入原blob未改，根读回53/53及新7/7。实际独立云 Python3.12.16 旧94/94、新结构4项RED4失败→4/4，拒覆盖负控RED1失败→GREEN，用户19:21确认缺日期可备注，备注RED1失败→GREEN，最后5/5与全量99/99 exit0；两次生成逐字一致。237篇目录（7修订取最新）、474段现有摘要、161个来源ID/160原页。150条日期日精度、9月精度、2原网页无日期（index `dateNote` 明确原网页未标注、另记录核查日2026-12-30），103有日期未记性质、39未记录独立权利定位、105未记录独立核查文字字段（非等同从未核验）、56篇未留逐篇语义审核问题。独立Live复核WHO/FDA缺日期及NLM重复URL页3/3可读，NLM旧/新ID同原页2024-10-09更新，WHO报告日期不是网页日期、FDA页未见日期；仅6段概念对应核查，不是专业医学/双语/权利审核。四审0、禁止分发/发布/入包/读者；main82bbc8e未变、无Codex。后续依精确段落摘要补齐审核问题及来源证据，不挤占晚间M8。


### 2026-12-30 19:29 CST · HK4 56篇复核问题补齐、来源补录 R1

- 独立问题 overlay `candidate/hk4-review-questions-dot-20261230@079ff8b85593d7fe2949e8f0b5d8e91699fa4068` 精确父59a8b3d、仅4新增路径；56个原null编辑ID、112段摘要、39来源，逐篇专业核查问题不改原文和原181问题。现行237篇拟题覆盖237/237、原14批summary及原60blob不变；四审0、不得入包/读者。实际云Python3.12.16基线99/99，新增8测试stub RED29失败断言+3错误退出1→8/8退出0，全量107/107退出0。仅9个必要原页查阅辅助问题语境，非逐页医学签核。原日期未知两条仍null备注。
- 来源补录R1 `candidate/hk4-source-evidence-r1-dot-20261230@56c024f0d927fc8649c25579d2d7263fa669cd72` 同父59a8b3d、4新增文件；19/19原页可读（NLM13、CDC6）、原日期一致；19条权利定位/核查说明、15明确日期性质，其余4明确备注展示日期性质未知；MPV引用日晚于页尾日期、CDC抗菌药页发布/更新顺序异常照实留疑点。56个现行段摘要与原批次及来源冻结摘要绑定，旧台账不变。真实99→107/107（8新增，初stub RED14失败断言2错误退出1→GREEN8/8），完整退出0。补证后尚20权利定位、86核查字段、88日期性质未知/未确认；均仍未审批。用户19:24明确无法确认来源标注“来源待核实”及核查日；无日期备注不猜。R2继续目标剩20权利定位，待实测；未改main/日用/CI、不调用Codex、晚间M8优先。


### 2026-12-30 19:34 CST · 知识库参考性声明及不确定来源备注

用户19:33明确知识库仅科普与资料参考、不作为权威，如有问题咨询专业人员/机构；单纯日期缺失/来源待核实元数据以备注呈现，不为填满字段而阻塞合规内部参考入库。独立 `candidate/hk4-reference-disclaimer-dot-20261230@b8ddb16b004098f452be7e0861034ba9afdd40a5`，父59a8b3d，1文档 `docs/health-knowledge/hk-reference-disclaimer-and-source-notes-20261230.md`；冻结中英提示、原网页未标日期/日期性质未知/来源待核实/地址变动等备注及核查日语义，桌面/Android独立程序阅读器一致。元数据备注不是医学权威声明、签核或权利许可；明确复用受限资料必须替换或许可；现237草稿四审0，不批量入包。未实际改UI/产品/主线；晚间M8优先。R2仍在独立核查环境恢复，未登记。


### 2026-12-30 19:38 CST · HK4 受限来源替换预研

独立 `candidate/hk4-reference-disclaimer-dot-20261230@5e9b370231dc7e0d27b024894f39fab852fd871b`（父b8ddb16，1新增文档）。R2发现两条 Cleveland Clinic 来源存在明确AI/数据集复用限制，影响现行4篇8段，历史稿冻结不作外发/入包材料。只读预研独立替代线索5个，Frontiers两篇、香港卫生署、NICHD、NHS，保留原页日期、性质、适用人群/证据范围及权利线索，均待审。尚未找到完整覆盖myths两项原命题的合适依据，不强行换源/反推因果，不复制受限内容；用户确认来源待核实备注、科普参考免责声明。R2 20原页核查后独立云断开/重连现场丢失，正在精确重建，尚未登记。无产品、main、日用、CI或Codex调用。


### 2026-12-30 19:44 CST · HK4 R2 实际登记与联合审阅候选

- R2 原预检 `fcb955f` 已在根独立云可用后验证：69/69精确Git blob、旧107/107退出0、实际生成20源/56引用段（Cleveland阻断8段）、canonical SHA256 f4d425c42afc2141f4f9784bd8162400a0b6f10f7d5b307363a99415b56302c3；RED 8项14失败断言+2错误退出1→GREEN8/8，完整115/115退出0。独立 `candidate/hk4-source-evidence-r2-dot-20261230@eff5bbdc6cbe4e224a7eea9a7f5a83699c1f0d2a` 精确父fcb955f，5路径、原68输入不变。20原页证据中18概念定位、2明确复用阻断仅元数据；日期性质12已确认、6未明、2无日期注记。R1+R2初始39权利定位欠账全部有权利线索/阻断备注（正式批准0），37条概念定位、初始105缺中的68剩余概念核查（含2受限、66可继续另查）；103日期性质缺确认中27已确认、76仍待确认/已备注，原台账不改。
- 联合 `candidate/hk4-review-ready-dot-20261230@a3ffa4d030f130b8419de267657b12a77cbc54d0`，精确父eff5bbd，精确组合079ff8b问题 overlay 4路径、5e9b370参考声明及替代源预研2路径，并新增联合证据文档1路径。独立根云真实组合全量123/123退出0，两独立入口退出0：237/237拟题齐备、原181未改、56新增题绑定112段/39来源、39权利定位注记、37概念定位。原68+已登记5+组合6个Git blob一致；main82bbc8e不变，四审0、禁止分发/入包/读者、无Codex/日用/CI。后续补66个来源证据与2受限源替换待办，统一参考声明/来源备注待双端实现，不延误今晚M8。


### 2026-12-30 19:50 CST · HK4 R3 剩余66来源证据统一登记

独立 `candidate/hk4-source-evidence-r3-unified-dot-20261230@5b54ec25ccc6a142576a8cc4059a67c653b37ae5`，精确父 a3ffa4d，仅7新增文件。三组预检 A58ee1bb、B73f46ed、Cad16114，22/22/22互不重叠，66条均原页可读或同DOI原刊证据（sedprep DOI直开未确认但同原刊PDF/条目确切；保留旧URL/日期，不冒充重定向）。两条观测日期差异（ACTH、sedprep）照实留待复核；六展示日期性质不明备注，58确认相同旧日期性质；不将版本变动的新日期替换旧冻结记录。196段源/批次/台账摘要绑定。原初105条无独立概念证据的 R1 19+R2 18+R3 66=103概念位置，另2受限8段仅元数据及限制线索并待替换/明确许可，现161来源ID/160网址均有台账证据或待审/限制备注。原103有日期未定性质中85确认，18原日期性质仍未确认（10早期+6本轮展示+2版本差异）；另2无日期不造日期。真实独立云Python3.12.16父80/80+3观察blob、123基线，新增7测试stub RED8失败断言+1错误退出1，GREEN7/7，完整130/130退出0。实际R3入口66/103定位/2未完成概念（受限）/批准0；原audit237/474/160及144方向、批准0不变；canonical 9702eb075638dd3af812a76e2b7c88f5217104af7a0706c60cadb1df32de3b45，JSON SHA256 6453de1a13883aaafb16cf9ed832f5702425c863c1ae3d9838d7a0210e76efb9，远端读回原80/80、新7/7。四审全部pending、禁止分发及正式包/读者接线，main82bbc8e不变。下一步按已确认参考声明及来源备注完善双端只读阅读器，M8今晚仍第一优先；不调用Codex。


### 2026-12-30 20:00 CST · HK6 双端参考声明与来源备注候选

- Windows 独立候选 `candidate/hk6-windows-reference-notice-dot-20261230@9b85bb6c93ef63359a730e149c1b16ce24909622`，精确父7b156cc，仅6路径（HK2 Reader/copy/A2Preview/style/test/review）。新增4/4文字测试、旧A2 10/10及A1 14/14；根云按远端真实7个Git blob逐字重建并运行 `node --test p1/web/hk2/reference-notice.test.mjs p1/web/hk2/a2-entry.test.mjs docs/health-knowledge/hk6-a1-anonymous-contract.test.cjs` 28/28 exit0。无Vue/SFC/Vite/真实WebView2或视觉验证。
- Android 独立候选 `candidate/hk6-android-reference-notice-dot-20261230@dc68e3003fc78d931da0c055a71dd960f579e401`，直接父17ad4cd，原始父1160d047，累计2提交5路径；最初6/6、补空关联来源RED1/7→GREEN7/7。根云按远端真实7个Git blob逐字重建并运行 `node --test mobile/hk3/reference-notice.contract.test.cjs docs/health-knowledge/hk6-a1-anonymous-contract.test.cjs docs/health-knowledge/hk6-a3-android-host.test.cjs` 34/34 exit0（7新增、13 A3、14 A1）。Kotlin JUnit新增2方法、Compose新增1方法未原生编译/执行。空引用时提示仅是防御性UI，未放松现有冻结包完整性检查。
- 两端简短及全文中英文逐字统一，空关联来源明确待核实；34个现存V1来源没有结构化日期，因此显示原始日期/核查日期待核实，不宣称原页无日期，不从version推断日期；来源初核/仅题名/待核实、原引用、冻结包、工程预览分发禁止及默认OFF均保留。两个客户端独立，仍无237篇HK4正文接入、权利/临床批准0不变、主线82bbc8e不变；未调用Codex、未构建日用版、未触发远端CI。
- 后续验收：Windows隔离HK2/A2 Vite构建+真实WebView2缩放/主题/来源面板/全文；Android独立HK3 API36 4KB/16KB、短全文、双语、主题、来源展开和字号/折叠模式，实际0。两端均需原先隔离/合成环境与新候选精确SHA，先M8后适时安排HK6；不要以宿主测试代替原生通过。HK4目录索引/待审元数据与内部参考性质不等于授权/临床签审/正式分发。


### 2026-12-30 20:40 CST · 本机 M8 准入与 M6 普通业务双页实际推进

- 20:24 用户到家，Windows 环境接通。主工作区 f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88 干净，D 103.28GiB，Android36 rev2/BuildTools36.0.0、两 API36 Google APIs r07 x86_64 镜像在。M8 真实四APK及保全夹具未批准冻结，正向 0，未开工、不把 T08 6/6 负控计入。转批准的 M6 普通域独立候选。
- M6 cd0f165 真实 Windows LF 检出、141 pins/30方法清单与5/5解析器通过；修复本机 CRLF 和 GBK 环境不改源码，另取历史四合同对象。前两旧围栏通过，第三06c2脚本 Windows 路径反斜线兼容错误，未声称九组全绿。独立 JDK17.0.21.1、Gradle8.11.1、复用0.58GiB冻结依赖、严格offline；32/32 tasks exit0，JUnit XML 65/65（12 suites）；Debug app/test 构建 37执行+30up-to-date exit0，同签名v2、API36、两ZIP 16K对齐、6 ELF alignment≥16K。app BA45F89C...、test133F47D4...、signer86783cf9...，两个真正全新独立合成 guest 分别4K 10/10（8.662s）及16K noncompat 10/10（9.327s），同APK不同boot/new install、User0、离线，两次adb exit0和严格 parser；log SHA4K 7257b822f4304c3212e6be28669b50886a00e9880aa7e715c65dede0105f927e，16K edafeb6975b01e92dac41c6ebb6050d3cdcdf84b6d195412b4a13f516e019ee0。两专用机已关闭未删，完整证据保留。独立文档候选 `candidate/m6-ordinary-native-evidence-dot-20261230@1ca8513d1ef51ad82953aedea84fff30b4b0b62f` 精确父cd0f165仅1新增。真实前台成员流程、06f、跨端同步及M8非空正向未验，不合main。
- 桌面普通运动 `candidate/sd02-activity-ui-windows-evidence-dot-20261230@e421be13178aab201fd0885811d32a73267b144d` 原产品父fd02cbd，仅1文档，Windows实际 Node24.22.3 单项27/27、全量428/428、vue-tsc/Vite build exit0，15.12s，保留 chunk warnings。原锁完全一致复用依赖，未安装日用/未触及T04-A2/权限/持久层，真实WebView2交互待验。D 92.84GiB。无Codex，无远端CI，main82bbc8e不动。


### 2026-12-30 20:52 CST · 本地同步与 HK6 双端现场构建、Android 界面验证

- 本机 D:/HealthDesk 已安全 fast-forward f0fdf66→82bbc8e7229e8d1dbb9c54568364e2d34082f494，真实 main=origin/main，原2个未跟踪项无碰撞且保留，tracked clean。远端main不变，未构建/安装日用，未合入普通业务、运动或知识库候选。仅获批同步源代码。
- Windows HK6 reference notice 9b85bb6：独立 LF 检出、同锁现有依赖、Node24.22.3/Python3.14.11/SQLite3.50.4，实际宿主36/36；HK6 A2 Vite及旧HK2工程读者实际构建 exit0 1.75s/1.58s，冻结 HK1 hash ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a；实际本地浏览器文件预览不获允许，停止，不绕过，不宣称WebView2界面通过。独立文档 `candidate/hk6-windows-notice-onsite-dot-20261230@97331fe77c0542339819e07208922126bb80c5c4` 父9b85bb6一份旧报告追加，未改源码。
- Android HK6 dc68e30：独立HK3、冻结资产哈希一致、JDK17/API36/Gradle8.11.1严格offline；66执行、1m48s exit0，JVM 5/5（2 suites）、verify_apk.py通过；同签 app9a81a9d.../testb0c5d28... signer2a76d310...。实际两台全新独立离线API36 User0 x86_64 4KB 320x640小屏 compact 8/8 15.215s、16KB noncompat 2560x1600平板 wide 8/8 24.012s（不同boot，精确同APK）；同16K font2.0 实际compact额外2/2 5.793s后恢复1.0。各组 strict raw start/pass pairs and final -1，adb exit0，独立解析8/8、8/8、2/2，共18真实执行（2重复可访问性）。log SHA e2f4a2836648069d39f50b52a51a8b8021b35624aff613c49a9d01ca6b8ea591 / 6c48b5a3f86d3e36c6773237b5d6c261b3790584c594032fb61303e0935cf03d / 9d3c424e3127063ed5b880f5c6cdc0956df6c8b00efbcbb7023c2c9aa015ef8d。两专用 AVD 关闭未删除；真实中英文提示、来源日期备注、主题、旧目录、撤回/隐私/键盘及适配通过，空源提示仍宿主防御性验证，旧分屏、物理机、Windows WebView2、新业务接线未验。独立证据 `candidate/hk6-android-notice-onsite-dot-20261230@c989564a571d7543824f5352bbcd7301aeb78807` 精确父dc68e30，仅1文档新增。HK4 237稿未入包，四审0，受限两源待替换/许可；无Codex/远端CI/main或日用变更。


### 2026-12-30 21:02 CST · M8 产品范围与优先顺序复核

`candidate/m8-product-acceptance-roadmap-dot-20261230@9058a8916453769d3d13878ee107fdabc3737547` 精确父 e632ad8，一份新增路线文档。实际只读主线 82bbc8e 的 Hdmb/Snapshot/LocalTransfer/MemberStore 及 Windows 家庭备份；现有 HDMB/1 为受限空档案，现有 Snapshot/导入不能恢复非空普通记录；两轨 app Gradle versionCode 都3。M8 分 A0/A1 原位升级用户可见普通记录历史保留、A2/A3 完整保全/失败恢复；B/C 正式版本化非空档案数据与独立客户端语义对齐为新功能；M6 20/20 与 T08 负控6/6不得计入M8正向0。推荐先独立评审调试版真实递增构件、在合成正常UI内做 A0/A1，完整保全另审；已发用户选择（先隔离原位升级/先开发非空归档/先CI）。当前只文档、未执行/未改代码及正式权限。CI PR23 仍 open、同head，hosted精确构件 artifacts=0；本机D81.52GiB、main82bbc8e clean，无可核实运行中隔离VM。无Codex/CI/日用版；已通过M6/HK6不重复。


### 2026-12-30 21:43 CST · M8-A0/A1 双页真实原位升级用户可见子门通过

- 用户21:17明确选先隔离原位升级。独立旧2d732ca3/ba833a7e和新cae76e5/dc84803c两个LF worktree，旧无改动，新仅隔离Debug版本声明3/0.3-m2→4/0.4-m8-synthetic，正式版本/源码权限不变。JDK17/Gradle8.11.1/API36严格offline，两轨65/65执行各exit0；四APK实物均唯一同签v2 signer831183b5，old app0e1478ed/test1daef703、new appb95e3d3b/test67a0982d，4 ZIP/P16、两APP合计12 ELF≥16KB真实核验成功。测试APK仅构建验证未安装或执行，A1使用正常UI非原始见证。
- 4KB fresh Pixel7 API36/4096，v3初装21:26:04，API36 appId vs userId 解析误报后，以已装APK原哈希/pm UID严格确认续接，没有重装。正式正常系统认证，合成A 71.23→71.24与理由、B 82.34各独立可见；锁定后实际覆盖v4 21:34:57，同boot、UID10216和firstInstall不变。再次正常认证两成员，A history和滚动页9/13、B history7个有序可见观察相等（含时间、来源、精度、修订理由），证据14条SHA 12d7d890271322d791cbccaf8f9adfdf3316900487e2976e7645c10cd3aa8695。4K A1通过，关闭保留。
- 16KB fresh Pixel7 API36/16384、官方 noncompat false/true，old firstInstall21:40:10；命令流初次EOF只完成v3安装、未设置合成锁或录入，原1条证据 SHA669d05a4保留；r2严格同boot/UID10213/old APK SHA续接、不重装清库。非空正常UI合成录入、B初始0条、A修订，先锁定后同签同包实际 v4 21:42:30；首次安装与UID和boot身份不变；升级后 A/B 各1读数、独立历史、A9+13及B7有序显示同旧（重叠观察不称独立字段）。r2退出0，18条证据SHA1482e837aa7eb8677cfc9026c53b2e5410a57d747ccb58d4503235ca9cf9214b，安装后新APK SHA b95e3d3b236c06d869f91599135d3776aaabda5800b6619b2f5a948bafbc59d4，noncompat/离线状态保持。与4K不同boot，两专用机均关闭未删除，真实证据 D:/HD-M8-A0A1-20261230，合成凭据仅进程内未打印/上传。
- 独立候选 `candidate/m8-a0a1-onsite-observable-dot-20261230@f656cc41efc0fb110fde9b1e50d3a8c1ba609c7f` 从cef63dd追加16KB证据，原文保留；A0四构件及A1双页真实可见普通测量原位升级通过。**不等于完整M8/T08-A原始保全，A2/A3未知字段/未完成状态/正式回执仍未验，B/C非空可携归档/跨端未实现。** 未授权原始见证、真实数据与生产权限，旧负控保持，正式main82bbc8e本机远端均未改、无Codex/CI/日用版。
