# E3b-1 AI 健康分析证据与本地授权 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox syntax for tracking.

**Goal:** 构造真正来自当前成员已确认报告的最小证据包、受限输出校验器、原生一次性冻结预览，并提供诚实的本地预览工作台。
**Architecture:** Rust/SQLCipher 只读确认态与修订，原生事实包分离本地来源定位与待授权字段；来源和服务均从当前会话原生再捕获，一次性预览绑定精确字节；外部健康传输、派生报告存储和真实服务验证为后续独立门。
**Tech Stack:** Tauri 2, Rust stable, SQLCipher, Vue 3/TDesign.
**Spec:** docs/p4/01-P4智能扩展与联网安全技术方案.md §5.4; docs/p4/02-E0数据接口与权限契约.md §5.

## Global Constraints

- 基线 def8c526，独立 feat/p4-foundation；所有真实健康数据、外部模型请求、定位、真实 Key 及 main/日用更新均不在本阶段。
- 仅当前成员已确认且未作废报告行、明确选取；同报告或最多两报告、限定字段、严格数量和字节预算。
- 原值/原单位及必要日期仅在明确选择范围；内部成员/记录ID、文件名、PDF、rect、OCR候选/私密/备注/自由文本、提示注入内容绝不进入外发包。未知/不支持原因明确；无推测匹配或补值。
- 现有报告只含自由 context，标本/方法/人群/场景无可信结构化比对；除非有全部确定依据，不计算变化量，只并列事实并说明缺失，不自动医学判定。
- 严格 enum 输出、预授权引用、程序计算值，禁模型自由文本/数值/诊断治疗及工具调用。输入/输出不进日志，失败仅规范码和安全 traceId。
- 本地预览不是已联网、已分析或正式发送授权；只读状态、不自动外联；真正的外发在 E3b-2 之后需重新确认与验收。
- 默认构建隐藏候选入口，显式 native feature+主窗+真实成员 authority；所有旧和未授权任务禁止交付；不续期。
- 全部用合成数据和本机测试，Windows 原生与 Chromium 证据分列，不因设计契约 85 notRun 自动改标。

## Review Focus

- 报告候选、跳过、作废、修订中、他成员、内部 ID/定位/文件名及自由标签注入绝不外发。
- 同单位同名但方法/标本/人群/场景信息缺失时并列原值，不计算差值。
- 版本冲突、选择/成员/配置/设备暂停或 Key 变化、超时、重开、旧取消与重复确认全失败关闭。
- 明确展示实际最小请求字节、未纳入行及原因、接收方/模型以及“仅本地预览”。
- 模型结果假造 evidenceId、比较号、自由文字、诊断/处方、任意数字和额外字段全拒绝，不覆盖事实。

### Task 1: Native fact pack
**Files:** p1/core/src/p4_evidence.rs and tests; minimal report helper if needed.
- [x] RED isolated SQLCipher with cross-member, pending/voided/skipped/revised, unknown metric/unit and sensitive label fixtures.
- [x] Implement strict local/outbound DTO, source fingerprint and allowlisted canonical mapping, ephemeral IDs, bounded selection and conservative comparison.
- [x] GREEN (Linux/Chromium; actual Windows pending) test actual member data access and native cross-scope revocation.

### Task 2: Strict interpretation validation
**Files:** p1/core/src/p4_analysis_output.rs and tests, docs/error-codes.json and bilingual copy (root).
- [x] RED invalid/duplicate/unknown/oversized/unsupported IDs, numeric/free narrative/diagnosis, comparison mismatch, tool calls.
- [x] Implement bounded strict enum output with only authorized references; deterministic fact table independent.
- [x] GREEN (Linux/Chromium; actual Windows pending) targeted and independent review; adopt ai.evidenceRejected only when real parser exists.

### Task 3: Local preview and one-time authorization
**Files:** p1/core/src/p4_analysis_preview.rs and tests, p1/core/src/main.rs, lib.rs, Cargo.toml.
- [x] RED changed source revision/model/key/pause/session/expiry/replay/cancel after preview; exact digest bound.
- [x] Implement native capture of actual member and saved service identity, freeze exact bytes and one-shot local permit without any external call.
- [x] GREEN (Linux/Chromium; actual Windows pending) real synthetic SQLCipher, default/main-window/OS gate, no send API.

### Task 4: Separate candidate workbench
**Files:** p1/web/src/Desk.vue, P4AnalysisWorkbench.vue, dedicated DTO/styles/tests and safe copy.
- [x] RED candidate-only entry and current confirmed row selection; no automatic external calls; stale late preview/selection changes.
- [x] Show local facts, omitted reasons, explicit selected model/recipient, exact minimized data preview and local-only confirmation, no fabricated model result.
- [x] GREEN (Linux/Chromium; actual Windows pending) actual Chromium at 1440x900/853x480, deep/light Chinese/English and existing settings/weather regression.

### Task 5: Integration and review
- [x] Native full isolated library tests, frontend tests/production build, registry/contract/package/browser, exact-tree diff.
- [ ] Actual Windows smoke CI independent.
- [x] Document failures and fixes, deferred actual model execution/derived report storage/real vendor/medical claims. Update both progress files and AGENTS.
- [x] Push independent candidate only and schedule CI follow-up; no main/daily updates.
