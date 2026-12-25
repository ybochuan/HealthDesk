# W12 Member Environment History Implementation Plan v1.1

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 按合成数据先行、安全可恢复、真实许可后开放的方式，建设成员级环境历史和本地健康关联。

**Architecture:** 合规 native adapter 并行投影公用短 cache（无铸票权）和独立 sealed `FrozenWeather` 发布回执 → 当前成员 authority/单次票 → SQLCipher 可选固定四表与双恢复 → Vue 本地历史与关联。只有已审核 product+plan+source-clock 允许真实入库。

**Tech Stack:** Tauri 2 / Rust stable / rusqlite SQLCipher / Vue3 / Node24 / WebView2.

**Spec:** [W12 专项实施方案 v1.1](../../p4/25-W12成员环境历史与健康关联实施方案.md)。审查基线 main `b293b564bd3669dd6c89c45cf70286b66e11d609`；实施先核对最新 main、PR #10、A21 及 AGENTS，使用隔离候选分支。计划冻结时全为待办；2026-12-26 本地实现、收尾与已测证据见 [W12 本地候选验收](../../p4/27-W12本地候选验收.md)。以下为实施计划原始检查项，未将合成验证等价为生产验收。

## Global Constraints

- 所有五真实来源 `archival_rights=None` 不变，测试 fixture 仅 cfg(test) 或隔离 debug smoke，正常发行包无生产真实存档入口；禁止真实源调用、费用、Key、健康档和精确坐标。
- optional tables 为全无或四表完整；四表固定 DDL、严格数据验证、4096 快照/20480 链接/65536 审计事件、8192 bytes payload、16 links/operation、50 rows/page、366 days/range；cityIds≤8；事件保留安全撤权/作废/解除配额。旧 schema 标记保持；如确需迁移，先核实整个版本图并补双恢复。
- 60s monotonic 一次许可取真实 source expiry、native slot、member guard 的最早截止；双钟回拨不得复活。原生授权线性化点前撤权零写，授权点后合法提交仍可被最终交付拒绝；已合法提交未知回执不重放；原记录不改写。
- source/payload 不能由 renderer 构造，当前温/湿度白名单；未来日期补录和额外指标另验，不把预测当观测。
- 单成员及家庭备份明确范围、逐份重开对账；旧库未变、恢复新身份不继承临时授权或保存启用；源码和备份无原始 vendor body/密钥。普通导出/AI/诊断/手机同步默认排除。
- 测试使用合成独立根、真实 SQLCipher、Windows hosted 与物理分别登记。每批更新 PROGRESS.md、docs/p4/PROGRESS.md、必要 AGENTS.md；E0 冻结模板保持 notRun；新增 H31–H44 亦仅设计 notRun。新 candidate gate 在 Tauri Builder 之前独立隔离启动，不能打开日用根。

## Review Focus

1. 源合法、数据新鲜但许可或量表不同：拒绝；见 Task 1。
2. optional schema 部分存在或 restore copied layout 不一致：阻断，旧库不动；见 Task 2、3。
3. 票据完成与锁定/未知回执并发：已合法 commit 不重复写，不泄露到旧会话；见 Task 4。
4. 多城市同日、跨午夜和 null/0：日期/来源不可混、不改健康原记录；见 Task 1、5。
5. 恢复新身份旧 author/旧许可试图操作：拒绝旧许可，合法历史本地可回看；见 Task 3、4。

## Task 0 · 真实原生发布桥与候选根隔离（阻断开工契约）

**Files:** `p1/core/src/p4_weather/mod.rs/history.rs`、`p4_weather_commercial.rs`、`p4_weather_live.rs`、`p4_air_live.rs`（明确负控）、`p4_location_runtime.rs`（明确负控）、`session_runtime.rs`、main.rs/Cargo.toml、`p1/web/tests/p4-feature-isolation.test.mjs`。新增窄 sealed native publication，不开放 Snapshot decode / fixture 构造给 IPC。

- [ ] RED：`w12_published_receipt_only_after_native_final_delivery`、`w12_receipt_menu_wrong_product_and_forged_payload_denied`、`w12_true_expiry_earlier_than_permit_and_wall_rollback`、`w12_isolated_before_builder_default_negative`。当前天气 Phase::Delivered 不保留冻结事实，validate_delivery 清除槽；新 W12 无可信句柄。
- [ ] 实现独立单槽 typed receipt（native 成员/源/时间/许可/代次绑定、不可预测句柄）；请求准备时已激活目标成员 session 捕获 authority，最终合法发布后签发，错误产品/菜单/五真实源仍不发。新 W12 debug feature + pre-Builder 独立 opt-in/ROOT/WebView2/RootLease，不接日用；更新 closure weather 1024 组合/AI8，显式 candidate 与 Release 编译验证分开，零真实请求。
- [ ] GREEN：H31/H32/H35、原生源 gate 负控、feature closure 和当前 P4 全核对；独立提交。源准入所有真实 deny 不变。
## Task 1 · 保持准入封闭、冻结结构和时间语义

**Files:** `p1/core/src/p4_weather/history.rs`、该模块 tests；如需测试辅助另置 tests module；P4 文档。

- [ ] 增加 `history_admission_all_real_sources_still_denied`、`history_snapshot_digest_binds_policy_source_clock_and_values`、`history_source_key_retrieval_and_terms_independent_conflicting_values_denied`、`history_rejects_wrong_day_transient_and_policy_mismatch`，断言所有真实源 deny、单字段变更摘要不同、0/null、过期及跨日拒绝。
- [ ] 实际运行目标测试并记录 RED（尚无冻结摘要或新增语义对应能力）；不能删已有来源 deny assertions。
- [ ] 实现独立 source_key/digest，sourceKey 不含 fetchedAt/terms和值，冲突值拒绝；规范 payload 摘要含全部原事实，model source clock 与 applicableAt 分开、当地日期归属、真实 TTL 双钟。独立 native policy/source clock；不得为合成测试开放生产 allowlist。
- [ ] 运行 `cargo test --locked --manifest-path p1/core/Cargo.toml p4_weather::history --lib`，所有目标及原有边界通过；E0 contract、error registry check；提交 T1。

## Task 2 · 成员 SQLCipher 原子底座

**Files:** 新 `p1/core/src/p4_weather_history.rs`（拆分 schema/model/store/tests 按需），`p1/core/src/lib.rs` profile_schema 和 guarded copier。

- [ ] 先写 `w12_optional_bundle_exact_layout_and_old_versions`（全无/全套/部分/额外 DDL）、`w12_archive_validates_digest_bounds_and_nullable_values`、`w12_atomic_save_and_duplicate_source_key`、`w12_event_audit_replay_and_reservation`、`w12_cabinet_and_health_source_unchanged` 合成真实 SQLCipher 用例。
- [ ] RED：新表/复制/原子保存未实现；记录明确失败原因。
- [ ] 实现四个可选已知 DDL 表、严格 DTO/source_key/digest/row reference 校验、分页/域同批解析，游标包含相关健康 ledger 变化、CAS、同事务保存/作废/链接/解除（unlink 按 linkId+expectedLinkRevision，即使旧目标 stale）及完整 append-only op events（多事件一 op / index，reserved 容量 active快照+active关系+(enabled?1:0)，恢复关闭消费关闭预留）；对外默认不可用；`copy_guarded(source,to,&CopyIntent,gate)` 采用现有白名单模式。
- [ ] 实际执行 W12 定向 lib 测试、原生 default 全库；已有原库 schema/健康/药箱未受影响；提交 T2 候选，未开放 UI。

## Task 3 · 单成员与家庭双恢复

**Files:** `p1/core/src/lib.rs` copy_verified_with_policy/低层 Vault copy 及 profile_schema；现有 `family_backup.rs` / `accounts.rs` / `staging.rs::Writer::recover`、家庭 ready 发布和对应测试。

- [ ] 先新增 `w12_member_backup_roundtrip_resets_enablement`、`w12_family_backup_only_selected_members_and_one_cabinet`、`w12_copy_rejects_disallowed_license_and_unknown_ddl`、`w12_copy_interruption_never_publishes_partial`、`w12_copy_intent_missing_context_denies_only_w12`、`w12_registered_stage_recovery_verifies_intent_and_digest`、`w12_stale_revision_copies_without_revival_forged_ref_denied`、`w12_near_family_cap_and_policy_unknown_health_unlock`。
- [ ] RED：T2 四表与真实复制器未闭合；确认失败原因而非夹具环境。
- [ ] 将 W12 四表及完整成员规范清单加入 fixed-layout rebuild/重开核对；单员加密 .hdb settings archive_kind/manifest 由原生来源构造并逐域核对，已知 backupId 绑定及家庭外层交叉确认；restore 清标记，源 enabled=true→false revision+1 append restoreDisable；已false保持revision/event，审计预算预留并重放终态，合法 payload/relation/audit 保留。类型化 CopyIntent 区分单/家庭备份、恢复、verify-only，利用明确选定账号/成员和目标 manifest；低层缺上下文仅拒 W12 转移。历史 stale 合法 ledger 版本可复制不可打开，伪造/越域拒绝。注册成员 tx 增原生受保护 stage intent（完整规范 manifest+已 sync 加密文件 SHA），检查 intent 优先于发现表。复用 verify_restored_member 在 registered recover 及家庭 ready/publish 前重验；整组表剥离/同 W12 换入不同健康内容拒绝。旧版组合/optional 布局和来源权限分层，未知许可不能锁死正常健康档；拒绝缺损/权限不明，旧备份不动，256MiB与1GiB/64人独立限额。
- [ ] 实际单成员/家庭 backup+restore 输出摘要和负控、磁盘满/中断/权限失效处验证；default native all tests；T2/3 整体关闭前决不注册写入 UI。

## Task 4 · 原生 candidate 权限/生命周期/IPC

**Files:** `p1/core/Cargo.toml`（拟独立 p4-weather-history-candidate，依赖 p4-settings-candidate）、`p1/core/src/lib.rs`、`p1/core/src/main.rs`、`p1/core/src/session_runtime.rs`、accounts helper 与 W12 module。**Interfaces:** 按方案 §4，原生 current member capture/revalidate；preview 仅 token/native publishedReceipt/闭集 links，confirm 仅 token、permit。

- [ ] 先写 `w12_prepare_cancel_timeout_zero_writes`、`w12_late_lifecycle_and_aba_reject_delivery`、`w12_record_revision_and_policy_change_rejects_permit`、`w12_lost_ack_does_not_replay_and_restore_never_revives_permit`、`w12_default_ipc_has_no_write_capability`、`w12_authorization_linearization_three_barriers`、`w12_final_read_gate_rejects_old_context`。
- [ ] RED：未实现单次 owner/代次与 default boundary。实现测试级自有回执，不可由 renderer 发原天气或 Key；普通 build 不注册业务写入能力。
- [ ] 实现固定 60s permit 取实际期限最小值、单槽 receipt 与 permit 分离、Accounts→slot→member DB 固定顺序、授权线性化点（持固定锁序完成非OS检查后的最后一次 OS barrier 原子读取/guard，before decision / after decision before commit / after commit before IPC 确定性hooks）、final IPC gate、锁/休眠/退出/撤权清除、revision 绑定；无真实 grant 仍不能写真实源；读/list/resolve 也须 final gate；只读历史本地查询，权限错误码由 registry 生成；用户不需任何真实厂商请求。
- [ ] 运行 native targeted + default 和 explicit W12 候选、P4 组合测试、error-codes --sync（若实际新增）/--check、E0 contract；T2–T4 专项 review。

## Task 5 · UI 与本地时间轴

**Files:** `p1/web/src/P4WeatherWorkbench.vue`，新 `P4WeatherHistory.vue`、`P4WeatherContextLinks.vue`、`p4-weather-history.ts`，P4DevicePanel.vue/deep-link、messages.ts，现有相关健康详情/只读时间轴路由及 tests。

- [ ] 先加 `p4-weather-history.test.mjs` DTO/feature negative、range/cursor/value/revision 验证、原生 `w12_target_picker_reverse_and_exact_revision_resolver` / `w12_activity_start_day_sleep_end_day`、hotspot links 分页；真实浏览器 `p4-weather-history.browser.mjs` 覆盖 H19/H20/H27/H28；手工选择有确认，未授权/旧回执不显示。
- [ ] RED：未接 W12 capability/视图、默认入口/渲染、实际关联焦点未具备。
- [ ] 实现宽窄自适应历史与详情、设置成员独立开关/CAS 和三种页签，正常10类不新增、P4候选现有天气分类深链，compact/实时/重新 focus 零 member history IPC、关天气/Key仍可读取；独立 W12 targets/list/detail/links/reverse/resolve 及分页，不复用 AI timelineSource、权限拒绝/空/加载/冻结来源状态、明确作废/解除及确认反馈、只读时间轴叠加；深浅与中英，锁/切人清空，普通产品路径 AI/export/sync/诊断/打印不引入天气哨兵；另记 export.rs renderer rows 校验非原生全系统 DLP，不能用关键词替代来源。
- [ ] `cd p1/web && npm test && npm run build`；真实 Chromium 16组合（4视口×2语言×2主题），低动态/键盘/焦点；生产 dist default negative；原生候选 WebView2 增 W12 专项明确 mode/flow/HD_SMOKE_PASS，不以默认 smoke 成功替代。现有全部 P4 browser 门禁。

## Task 6 · 性能、开放评审及真实产品（独立门槛）

- [ ] 按 W12-H29/H42 在固定机 4096 快照/20480 链接/65536事件、热点单快照大量链接、同日多城、大量健康修订与深页正反查，冷/热各30次记录 p50/p95、峰值，以真实 SQLCipher→IPC→可见首屏分段测而非 mock；现有 UI 下 P95 目标≤300ms，超限据证据优化，不压缩/丢历史数据。完整主线 default + explicit candidate CI、Windows 原生物理行为及非管理员隔离 runtime。
- [ ] 来源分别完成具体产品留存/备份/恢复/署名审查和可信 source clock（W12-1 持续关门），单独设计历史产品/backfill 与空气等扩展。所有五真实源在完整许可终止后存储/备份/恢复权与合规备份回退边界明确、用户同意前保持关闭；P5/D6 独立。
- [ ] 汇总 H01–H44 各 SHA、命令、合成/物理证据、失败和剩余项，PROGRESS/AGENTS 与本计划勾选一致。真实供应商、实机、上线独立；普通版默认不开放，未经明确请求不覆盖日用。提交推送候选分支，CI 终态与审核后再决策 main。
