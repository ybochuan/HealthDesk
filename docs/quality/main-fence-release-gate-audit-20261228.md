# HealthDesk 主线围栏与 Release 门禁复核（2026-12-28）

## 基线及范围
精确 main `60c81e0c5292b1539a0c7206244ca6dab2437584`，tree `373c50f644a6d4eea107ea0f5d87e95a6b74e2d9`。PR #17 head 4c46b95 合并 b3d07cb、PR #15 head 76ea7c2 squash 合并 60c81e0。CI [52097502286](https://github.com/ybochuan/HealthDesk/actions/runs/52097502286) 精确 head 与唯一 verify job 全绿；这是既有 debug/default、P4 组合和 Release check，不等同实际默认 Release 链接、封包、安装、原生闭集或签名通过。未唤醒本地 Windows、未调用 Codex、未启动远端 CI/PR。

## P1 M3 / GAP-02 / GAP-07 静态围栏
Cargo features 无 default 项。按 main.rs generate_handler! 顶层名称解析，**236 项 = 172 无属性 + 64 cfg 门控，0 重名**；比 docs/37 历史 235 多一个 r3_local_receipt。未直接宏展开或运行默认 EXE。11 个 device/R3 业务 IPC 的函数定义和 handler 均受 mobile-r3-candidate 门控；device_candidate_enabled 常驻返回该 feature，默认 false；MemberExternalHistory.vue:91 的 LocalReceiptCheck 只在 r3Candidate && collection=receipts 显示；r3Inbox 也要求 r3Candidate。device_agent_open 在 Accounts 内部非 Tauri handler，不把内部窗口对象等同实际 LAN listener。默认仍可读取既有历史；M3 不开放真配对/传输。完整运行时业务拒绝与有效合成成员、实际零副作用、物理系统尚待。
旧 q8DefaultClosureFlow 对 device_registry/private_exists/private15_status 仍期待旧业务错误码，而当前 handler 编译隔离根本不注册。修复候选用精确 `Command <name> not found` 检查 64 项，仍检验其余已注册命令的业务拒绝，不接受参数错误或超时作通过。测试将 64 项名单与源码机械比较，未来新增门控须更新且重新验收。

## GAP-01 批2（候选）
main 旧 package.ps1 固定 CARGO_TARGET_DIR/debug，未直接切换，旧 Verify 仍为 debug 冒烟路径。现候选为原 main-regression workflow 新增独立 release-verify job（不拆现有 verify job，不添加额外触发器）；原单 job 已 73–88min，串行再冷链会逼近/超 130min，独立 150min 预算。两个 job 都应为冻结提交成功；需实际 Windows CI 才能确定时间和资源成本。Release lane 独立 target，锁依赖，npm ci/build、固定 OCR、MSVC、零 feature --release native lib/bins 测试及真实链接、只对 release/healthdesk.exe OCR 门禁、记录源码/tree和 EXE/DLL 摘要。release-isolated 只接受显式绝对 EXE 路径，建原有临时根、令牌负控、账户与 WebView2 根、默认候选 flag、64 项不存在。没有安装/封包/日用覆盖；完整账户/记录/OCR交互、Release vs Debug 列表与依赖差、独立安装测试仍为批3/4。未修改 package.ps1、未把 debug 封包当 Release。
本轮静态 RED 0/4（旧缺三项 helper 和 Release job），GREEN **4/4** node --test p1/gap01-release-gate.test.cjs，node --check p1/smoke.cjs、PyYAML jobs 结构均通过；再与原 package-updater-candidate.test.cjs 组合实跑 11/11（新增4 + 既有7）。无 Windows MSVC/PowerShell 运行器，本轮真实 Release job、Rust test、WebView2 smoke 尚未执行。必须见实际 job 日志再标通过。

## GAP-17 三向对照
初筛 `fb20490` 的 qa-findings.json 15 项，修补候选 `2fc7026656e221c64862b21159761dfc57c772e8` 16 项（Q1-04 是后增）。候选已是 main 的祖先（ahead 103 / behind 0）；29 个 p1 产品及测试文件逐 blob 对照：26 完全一致，3 变化。Desk.vue 变化为异步组件加载、天气面板及 M3 r3Candidate 透参，原目标入口/状态相关段未被改回；useWindowController.ts 后续复用 rounded 快照，window-controller.test.mjs 追加两项 Q7 断言，原测试未删除。下表仅当前静态留存与既有同 SHA 主线全量 CI，不能将候选中的物理分数回填为当前产品全面验收。

| 初筛 ID | 修补提交 | 当前 main 核查与既有回归入口 |
|---|---|---|
| Q1-01 | 6157b80 | HealthCalendar.vue exact；q1-a-visual.browser.cjs exact |
| Q1-02 | 6157b80 | MedicalReference.vue exact；q1-a-visual / medical-reference browser exact |
| Q1-03 | 6157b80 | HealthCalendar.vue exact；q1-a-visual browser exact |
| （新增）Q1-04 | abaeffd | main-chrome、window_geometry/adapter、config_tests exact；controller 后续 Q7 优化、测试追加；window-shell browser exact，物理 DPI 待独立 |
| QA-Q2-01 | ce738b5 | Desk.vue 后续改动不回退入口；qb-reminder-actions browser/test exact |
| QA-Q2-02 | ce738b5 | App.vue、NotificationCenter.vue exact；qb-reminder-actions browser/test exact |
| QA-Q2-03 | ce738b5 | SettingsSupportPanel.vue exact；Desk.vue 后续无诊断入口回退；settings-support browser exact |
| Q3-F01 | ce738b5 | App.vue/NotificationCenter.vue exact；qb-reminder-actions browser/test exact |
| Q3-F02 | ac7c921 | Gate.vue/messages.ts exact；历史4组双语回归；当前 main CI通过 |
| Q3-F03 | ac7c921 | FamilyBackup.vue/family-backup-messages.ts exact；family-backup browser exact |
| Q3-F04 | ac7c921 | SettingsSupportPanel.vue/settings-center-messages.ts exact；settings-support browser exact |
| Q3-F05 | ac7c921 | SettingsSupportPanel.vue/settings-center-messages.ts exact；settings-support browser exact |
| Q3-F06 | ce738b5 | NotificationCenter.vue exact；qb-reminder-actions browser/test exact |
| Q5-01 | c16a662 | Reports.vue exact；q5-reports browser exact |
| Q5-02 | c16a662 | activity.ts/sleep.ts/q5-history-order.test.mjs exact |
| Q5-03 | c16a662 | Reports.vue/q5-reports.browser.cjs exact |

当前 verify 下载的 46 套动态发现 browser 及 npm/native 成功不代表每条物理用例逐项验收，保留原证据和分数。完整实际新增候选 Windows CI 仍待。

## GAP-24 / 备份耐久性 / OV3
- family_backup.rs 核实各文件哈希、文件同步、stage 准入后发布：Windows `sync_dir` 实为 non-Unix no-op（Unix 目录 sync_all），但 Windows `staging::publish` 调 `MoveFileExW(..., MOVEFILE_WRITE_THROUGH)`，非直接普通 rename；仅有本机合成路径与同步证据，不能证明突然断电绝不遗失目录元数据。将原“even on power loss”过度承诺改为精确边界注释。真实 NTFS/断电恢复、跨安装便携恢复待验，源/旧包保持。
- OV3 UNVERIFIED 交接仅历史草案 RED，不应自动应用；主线后继整合存在独立 native 合成4/4、Web5/5和七日原生输出32行/10类证据。正式外发许可与全进程网络物理测试依旧待验。
- docs/32、34、37 增补时点指针，原历史证据不改。GAP-24 对外分发仍阻断：NSIS File 清单缺 NOTICE/LICENSE，实际最终链接/内嵌 OCR 及模型、ORT/DirectML/MSVC/WebView2、前端资源的许可、MPL 源码义务和 SBOM 差集均需权责人签认；不擅自更换许可、发布或请求厂商授权。D6 独立继续。

## 29 个 QA 文件 blob 对账

| path | 候选 blob | main blob |
|---|---|---|
| p1/core/capabilities/main-chrome.json | 238e88f560d355c3531a0b89407b62b162b8213c | 238e88f560d355c3531a0b89407b62b162b8213c |
| p1/core/src/window_chrome/config_tests.rs | df0888d08360a83663836eb82ca9a0ecadb2039e | df0888d08360a83663836eb82ca9a0ecadb2039e |
| p1/web/src/App.vue | 3d68b0a04e804f36ddd2d0b8f462a82f27f300cf | 3d68b0a04e804f36ddd2d0b8f462a82f27f300cf |
| p1/web/src/Desk.vue | 15bc70b7a8e04da19c12d66b4821f2e58c11d70f | 1da6d270658b541ca146a17cfb342df329ff888c |
| p1/web/src/FamilyBackup.vue | 53cbe8ded085f0f4e69e21b5da4ee3f5294423a8 | 53cbe8ded085f0f4e69e21b5da4ee3f5294423a8 |
| p1/web/src/Gate.vue | 5881a275fbcc5c260dde46bf227a3eae2fc29a14 | 5881a275fbcc5c260dde46bf227a3eae2fc29a14 |
| p1/web/src/HealthCalendar.vue | 26f55c7f5145dacf4ed6dc2d5ee575a5caf65597 | 26f55c7f5145dacf4ed6dc2d5ee575a5caf65597 |
| p1/web/src/MedicalReference.vue | b55c311ee816b0666af5edb49abf55f29b246958 | b55c311ee816b0666af5edb49abf55f29b246958 |
| p1/web/src/NotificationCenter.vue | 88a7fceb726f4f1e494b77c33f818a980330753b | 88a7fceb726f4f1e494b77c33f818a980330753b |
| p1/web/src/Reports.vue | 3f0a5de79ca998ce3d4d55f8dc492eb90b136216 | 3f0a5de79ca998ce3d4d55f8dc492eb90b136216 |
| p1/web/src/SettingsSupportPanel.vue | cf4405582c9b1e1871654b2263aeae6599f3f22e | cf4405582c9b1e1871654b2263aeae6599f3f22e |
| p1/web/src/activity.ts | faebfe5a1f3536150a5bda0915ebb77606b464f1 | faebfe5a1f3536150a5bda0915ebb77606b464f1 |
| p1/web/src/family-backup-messages.ts | d6f00ad4221021510fe8c2fac7a7619d9df8f40d | d6f00ad4221021510fe8c2fac7a7619d9df8f40d |
| p1/web/src/messages.ts | 0fa0cb501395763519c9beda51588ecd4c5a1262 | 0fa0cb501395763519c9beda51588ecd4c5a1262 |
| p1/web/src/settings-center-messages.ts | 3e10e9daf4ca2eab4047f6621e2fa7e54d6f437a | 3e10e9daf4ca2eab4047f6621e2fa7e54d6f437a |
| p1/web/src/sleep.ts | f2f65e48c95cfe5e28f7bdd7a1843c4809951d90 | f2f65e48c95cfe5e28f7bdd7a1843c4809951d90 |
| p1/web/src/useWindowController.ts | fcfe9b753d542e674778b0ba81c647723d1a6741 | 9e6d6fc57f6c48cd5531fa880b1f01fdd72560c8 |
| p1/web/src/window-adapter.ts | 1b60cf2f65d1ec202ec1ddfeca18942ffa912bc0 | 1b60cf2f65d1ec202ec1ddfeca18942ffa912bc0 |
| p1/web/src/window-geometry.ts | 540d89cf3d59ab69f3459e36a7b5a5191a9dd0b7 | 540d89cf3d59ab69f3459e36a7b5a5191a9dd0b7 |
| p1/web/tests/family-backup.browser.cjs | 09133be3609e1f0b1bf7281d67ea9e6addf13514 | 09133be3609e1f0b1bf7281d67ea9e6addf13514 |
| p1/web/tests/medical-reference.browser.cjs | f7f8f1db059bef0dba113775830c0a6f8ae74238 | f7f8f1db059bef0dba113775830c0a6f8ae74238 |
| p1/web/tests/q1-a-visual.browser.cjs | fe8fa6cf2f952e44facf9a5d62ddcd7eae5c8548 | fe8fa6cf2f952e44facf9a5d62ddcd7eae5c8548 |
| p1/web/tests/q5-history-order.test.mjs | 68dd41ffefd7e6bfc77cca0e8bec5446c96f3c85 | 68dd41ffefd7e6bfc77cca0e8bec5446c96f3c85 |
| p1/web/tests/q5-reports.browser.cjs | 77da5d79073853f1295e3ed3ea8ceb67301eec7a | 77da5d79073853f1295e3ed3ea8ceb67301eec7a |
| p1/web/tests/qb-reminder-actions.browser.cjs | 643cec14884e375246bf7e38d59f2a1382738bf4 | 643cec14884e375246bf7e38d59f2a1382738bf4 |
| p1/web/tests/qb-reminder-actions.test.mjs | 0062bc6cc0e34741cb47cd38ac39f8a77a187431 | 0062bc6cc0e34741cb47cd38ac39f8a77a187431 |
| p1/web/tests/settings-support.browser.cjs | 047686dfe6840815a9506ea8469161c42c680f86 | 047686dfe6840815a9506ea8469161c42c680f86 |
| p1/web/tests/window-controller.test.mjs | ed2fa34c2e233a7cdf17dd6f1c578dc50b6af4b7 | f750c2ff80bb1d0b4437a3049ccb3c08468fd462 |
| p1/web/tests/window-shell.browser.cjs | 9464d5527734dc6dcff057f929b97184f564264e | 9464d5527734dc6dcff057f929b97184f564264e |
