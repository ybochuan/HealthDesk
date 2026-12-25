# W12 Member Environment History Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 按合成数据先行、安全可恢复、真实许可后开放的方式，建设成员级环境历史和本地健康关联。

**Architecture:** 现有 public weather cache → 原生 `FrozenWeather` + 确切发布回执 → 当前成员 authority/单次票 → SQLCipher 可选固定三表与双恢复 → Vue 本地历史与关联。只有已审核 product+plan+source-clock 允许真实入库。

**Tech Stack:** Tauri 2 / Rust stable / rusqlite SQLCipher / Vue3 / Node24 / WebView2.

**Spec:** [W12 专项实施方案 v1.0](../../p4/25-W12成员环境历史与健康关联实施方案.md)。基线 main `fc99fd9c302e9dd64363f74fe89fb8575e73bb50`；实施先核对最新 main、PR #10、A21 及 AGENTS，使用隔离候选分支。当前全为待办，不代表实现或验证。

## Global Constraints

- 所有五真实来源 `archival_rights=None` 不变，测试 fixture 仅 cfg(test) 或隔离 debug smoke，正常发行包无生产真实存档入口；禁止真实源调用、费用、Key、健康档和精确坐标。
- optional tables 为全无或三表完整；三表固定 DDL、严格数据验证、4096 快照/20480 链接、8192 bytes payload、16 links/operation、50 rows/page、366 days/range。旧 schema 标记保持；如确需迁移，先核实整个版本图并补双恢复。
- 60s monotonic 一次许可、原生 member/session/revision/source policy 授权，提交/交付分别重验；已合法提交未知回执不重复发送；原记录不改写。
- source/payload 不能由 renderer 构造，当前温/湿度白名单；未来日期补录和额外指标另验，不把预测当观测。
- 单成员及家庭备份明确范围、逐份重开对账；旧库未变、恢复新身份不继承临时授权或保存启用；源码和备份无原始 vendor body/密钥。普通导出/AI/诊断/手机同步默认排除。
- 测试使用合成独立根、真实 SQLCipher、Windows hosted 与物理分别登记。每批更新 PROGRESS.md、docs/p4/PROGRESS.md、必要 AGENTS.md；E0 冻结模板保持 notRun。

## Review Focus

1. 源合法、数据新鲜但许可或量表不同：拒绝；见 Task 1。
2. optional schema 部分存在或 restore copied layout 不一致：阻断，旧库不动；见 Task 2、3。
3. 票据完成与锁定/未知回执并发：已合法 commit 不重复写，不泄露到旧会话；见 Task 4。
4. 多城市同日、跨午夜和 null/0：日期/来源不可混、不改健康原记录；见 Task 1、5。
5. 恢复新身份旧 author/旧许可试图操作：拒绝旧许可，合法历史本地可回看；见 Task 3、4。

## Task 1 · 保持准入封闭、冻结结构和时间语义

**Files:** `p1/core/src/p4_weather/history.rs`、该模块 tests；如需测试辅助另置 tests module；P4 文档。

- [ ] 增加 `history_admission_all_real_sources_still_denied`、`history_snapshot_digest_binds_policy_source_clock_and_values`、`history_rejects_wrong_day_transient_and_policy_mismatch`，断言所有真实源 deny、单字段变更摘要不同、0/null、过期及跨日拒绝。
- [ ] 实际运行目标测试并记录 RED（尚无冻结摘要或新增语义对应能力）；不能删已有来源 deny assertions。
- [ ] 扩展冻结结构 canonical payload/摘要、独立 native policy/source clock；不得为合成测试开放生产 allowlist。
- [ ] 运行 `cargo test --locked --manifest-path p1/core/Cargo.toml p4_weather::history --lib`，所有目标及原有边界通过；E0 contract、error registry check；提交 T1。

## Task 2 · 成员 SQLCipher 原子底座

**Files:** 新 `p1/core/src/p4_weather_history.rs`（拆分 schema/model/store/tests 按需），`p1/core/src/lib.rs` profile_schema 和 guarded copier。

- [ ] 先写 `w12_optional_bundle_exact_layout`（全无/全套/部分/额外 DDL）、`w12_archive_validates_digest_bounds_and_nullable_values`、`w12_atomic_save_and_duplicate_digest`、`w12_cabinet_and_health_source_unchanged` 合成真实 SQLCipher 用例。
- [ ] RED：新表/复制/原子保存未实现；记录明确失败原因。
- [ ] 实现三个可选已知 DDL 表、严格 DTO/snapshot digest/row reference 校验、分页和 CAS、同事务保存/作废/链接/解除；对外默认不可用；`copy_guarded(source,to,restore,gate)` 采用现有白名单模式。
- [ ] 实际执行 W12 定向 lib 测试、原生 default 全库；已有原库 schema/健康/药箱未受影响；提交 T2 候选，未开放 UI。

## Task 3 · 单成员与家庭双恢复

**Files:** `p1/core/src/lib.rs` copy_verified_with_policy 及重开比对；现有 family_backup.rs / accounts.rs 恢复路径与相关测试。

- [ ] 先新增 `w12_member_backup_roundtrip_resets_enablement`、`w12_family_backup_only_selected_members_and_one_cabinet`、`w12_copy_rejects_disallowed_license_and_unknown_ddl`、`w12_copy_interruption_never_publishes_partial`。
- [ ] RED：T2 三表与真实复制器未闭合；确认失败原因而非夹具环境。
- [ ] 将 W12 三表及规范清单加入 fixed-layout rebuild/重开核对；restore 明确将 enabled 关闭且迁移策略确定 revision，合法 payload/relation 保留。拒绝部分/坏 schema 或无复制权，不丢行降级。restore gate 检查实际 account/member；旧备份不动。
- [ ] 实际单成员/家庭 backup+restore 输出摘要和负控、磁盘满/中断/权限失效处验证；default native all tests；T2/3 整体关闭前决不注册写入 UI。

## Task 4 · 原生 candidate 权限/生命周期/IPC

**Files:** `p1/core/Cargo.toml`（拟独立 p4-weather-history-candidate，依赖 p4-settings-candidate）、`p1/core/src/lib.rs`、`p1/core/src/main.rs`、`p1/core/src/session_runtime.rs`、accounts helper 与 W12 module。**Interfaces:** 按方案 §4，原生 current member capture/revalidate；preview 仅 token/native publishedReceipt/闭集 links，confirm 仅 token、permit。

- [ ] 先写 `w12_prepare_cancel_timeout_zero_writes`、`w12_late_lifecycle_and_aba_reject_delivery`、`w12_record_revision_and_policy_change_rejects_permit`、`w12_lost_ack_does_not_replay_and_restore_never_revives_permit`、`w12_default_ipc_has_no_write_capability`。
- [ ] RED：未实现单次 owner/代次与 default boundary。实现测试级自有回执，不可由 renderer 发原天气或 Key；普通 build 不注册业务写入能力。
- [ ] 实现固定 60s permit、transaction/commit 前与 final IPC gate、锁/休眠/退出/撤权清除、revision 绑定；只读历史本地查询，权限错误码由 registry 生成；用户不需任何真实厂商请求。
- [ ] 运行 native targeted + default 和 explicit W12 候选、P4 组合测试、error-codes --sync（若实际新增）/--check、E0 contract；T2–T4 专项 review。

## Task 5 · UI 与本地时间轴

**Files:** `p1/web/src/P4WeatherWorkbench.vue`，新 `P4WeatherHistory.vue`、`P4WeatherContextLinks.vue`、`p4-weather-history.ts`，P4DevicePanel.vue/deep-link、messages.ts，现有相关健康详情/只读时间轴路由及 tests。

- [ ] 先加 `p4-weather-history.test.mjs` DTO/feature negative、range/cursor/value/revision 验证；真实浏览器 `p4-weather-history.browser.mjs` 覆盖 H19/H20/H27/H28；手工选择有确认，未授权/旧回执不显示。
- [ ] RED：未接 W12 capability/视图、默认入口/渲染、实际关联焦点未具备。
- [ ] 实现宽窄自适应历史与详情、设置成员独立开关和三种页签、权限拒绝/空/加载/冻结来源状态、明确作废/解除及确认反馈、只读时间轴叠加；深浅与中英，锁/切人清空，普通 AI/export/sync 不引入天气。
- [ ] `cd p1/web && npm test && npm run build`；真实 Chromium 16组合（4视口×2语言×2主题），低动态/键盘/焦点；生产 dist default negative；原生候选 WebView2 增 W12 专项明确 mode/flow/HD_SMOKE_PASS，不以默认 smoke 成功替代。现有全部 P4 browser 门禁。

## Task 6 · 性能、开放评审及真实产品（独立门槛）

- [ ] 按 W12-H29 在固定机与 4096 快照/20480 链接容量记录 30 次冷/热样本 p50/p95 和峰值、分页查询；现有 UI 下 P95 目标≤300ms，超限据证据优化，不压缩/丢历史数据。完整主线 default + explicit candidate CI、Windows 原生物理行为及非管理员隔离 runtime。
- [ ] 来源分别完成具体产品留存/备份/恢复/署名审查和可信 source clock（W12-1 持续关门），单独设计历史产品/backfill 与空气等扩展。所有五真实源在明确证据和用户同意前保持关闭；P5/D6 独立。
- [ ] 汇总 H01–H30 各 SHA、命令、合成/物理证据、失败和剩余项，PROGRESS/AGENTS 与本计划勾选一致。真实供应商、实机、上线独立；普通版默认不开放，未经明确请求不覆盖日用。提交推送候选分支，CI 终态与审核后再决策 main。
