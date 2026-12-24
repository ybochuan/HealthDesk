# P4 E2b-2 / E3a3-2 联网运行层 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox syntax for tracking.

**Goal:** 将已持久化的配置接到原生逐阶段连接测试与工作台，保持真实供应源、健康数据外发和正式发布独立门槛。
**Architecture:** 复用 E1c transport、E3a-2 ProbeOwner、账号原生权限及设备 CAS。候选 WebView 只表达明确动作和配置 ID/版本，不决定目标、真实身份、授权快照或发包内容。
**Tech Stack:** Tauri 2 / Rust / SQLCipher / WinCred / Vue / TypeScript.
**Spec:** docs/p4/01-P4智能扩展与联网安全技术方案.md; docs/p4/02-E0数据接口与权限契约.md; docs/p4/03-E2a天气来源与E3a连接契约.md; docs/p4/04-E2b-E3a3设置配置与权限.md.

## Global Constraints

- 基线 db3fe9a，独立 feat/p4-foundation；默认构建不开放 P4；不合 main，不覆盖日用。
- 无真实用户 Key、健康内容、外部测试请求或定位；只用隔离合成档案与固定回环。
- 三阶段完全分离，握手无 HTTP/Key；可选列表；固定 TEST_OK 推理需单独知情确认且可能计费。
- 每次 I/O 与交付重新核验当前账户、安装、配置 revision、目标、Key revision、暂停状态、任务及许可；无自动重发、重定向、降级或续期。
- 天气 release 未证实不打开；未确认数据源不得提供虚构数据、AQI、官方预警或自动定位。
- 承认 Windows CI 仍在运行；Linux/浏览器/Windows 证据分列。

## Review Focus

- 模型改名但 endpoint 不变，旧任务仍应立即失效。
- 账户锁、成员切换、退出、系统锁屏、休眠、设备 pause 变化及并发配置变更一律阻止迟到交付和继续传输。
- 已准备旧阶段的确认、取消与重复点击不能触发或取消新阶段。
- 密钥缺失/已撤销/清理待定/错误认证分别显示安全明确状态，不回显响应正文。
- 天气配置变化后工作台不借用过期、他城或未许可数据。

### Task 1: Native configuration to runtime authority

**Files:** p1/core/src/p4_service_settings.rs, p4_device_settings.rs, new p4_runtime.rs (subject to native review), lib.rs, existing p4_ai_execution.rs if required; targeted tests in native module.
**Interfaces:** Native capture of saved account profile and device snapshot by token/ID/expected revision; construct existing Binding with exact snapshot; owner prepares opaque one-use native task; explicitly starts exact stage and uses existing RunningStage::run/ProbeOwner::finish. Serialize only safe stage status, task ID as bounded opaque hex and elapsed, canonical code.

- [x] RED: real isolated SQLCipher and loopback test for exact saved config, mismatch/no-grant, pause changes, model-only edit, owner cancellation and post-logout delivery.
- [x] Implement trusted capture/revalidate and native owner lock ordering; no lock during network wait; cover persisted revision changes and OS lifecycle.
- [x] GREEN (Linux/Chromium; native Windows separately pending): run targeted and full native regressions; independently review ownership/lock order and stale results.

### Task 2: IPC and candidate connection UI

**Files:** p1/core/src/main.rs, p1/web/src/P4ServicesPanel.vue, p4-panel-state.ts, p4-settings.ts, p4-settings.css, bilingual messages; add tests.
**Interfaces:** Coordinate fixed native DTO with task 1. Capability exact native bool: no route to raw URL/header/body. Phase preview/explicit execution/cancel/status and separate possible-charge confirmation. Unknown errors use registry.

- [x] RED: candidate browser tests for three separate actions, stale result/cancel, exact billing consent, pause/lock, error codes and unavailable capability.
- [x] Implement UI and main-window/native guard IPC. No automatic start from opening menu, save, or status refresh.
- [x] GREEN (Linux/Chromium; native Windows separately pending): TS, Vue, browser, default build gate and isolated actual Windows WebView2 smoke with synthetic loopback only.

### Task 3: Weather workbench and truthful readiness

**Files:** p1/web/src/Desk.vue, relevant weather component, p4-settings.ts, bilingual CSS/test, existing native weather view if necessary.
- [x] RED: enabled preferences but no released provider explicitly unavailable; pause and city updates refresh local display; default build hides candidate.
- [x] Implement standalone candidate weather view driven only by native preference/actual capability; independent scroll and compact responsive layout; no fictional weather cards.
- [x] GREEN (Linux/Chromium; native Windows separately pending): 1440x900 and 853x480, Chinese/English, dark/light, existing navigation regression.

### Task 4: Integration and independent review

- [x] Check contracts/error registry, Linux isolated Rust, JS/build/packaging/browser tests.
- [ ] Windows CI actual default/settings/runtime gates (explicitly not implied by Linux/Chromium).
- [x] Reproduce any failures (no weakening checks); record evidence and limitations in P4 and root progress/AGENTS.
- [x] Commit and push only authorized candidate branch with verified remote tree; do not claim vendor, physical location or health evidence approval.
