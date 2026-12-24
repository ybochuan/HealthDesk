# E3b-2 实际分析请求及逐次授权 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox syntax for tracking.

**Goal:** 将 E3b-1 的原生事实包接到真实协议冻结、逐次授权、受限传输和确定性证据输出。候选应用只有在用户明确核对精确请求后才能出站；测试仅使用隔离合成回环。
**Architecture:** 保留 E3b-1 local preview 无出网能力；另建 member-owned one-shot analysis runtime，复用 E1c dial/wire/jobs、原生 Key 系统凭据和严格校验器。三协议冻结请求和授权 header 专用；UI 只传选择、保存的 profile ID/版次及明确选择，不传业务内容或任意目标。
**Tech Stack:** Tauri 2 / Rust stable / SQLCipher / WinCred / rustls / Vue.
**Spec:** docs/p4/01-P4智能扩展与联网安全技术方案.md §5.4、docs/p4/02-E0数据接口与权限契约.md §5、docs/p4/05-E2b-E3a3联网运行层与阶段测试.md、docs/p4/06-E3b-1报告证据与本地确认.md.

## Global Constraints

- 基线 6c09a49，独立 feat/p4-foundation；另开 p4-analysis-transport-candidate，依赖既有本地证据与测试连接 feature，默认关闭；不改 main/日用/D6/P5。
- 测试无真实用户档案、Key、收费、厂商请求；只使用隔离合成 SQLCipher/loopback/fixture WinCred。
- 正式候选出站前从当前成员原生读取选中已核对事实，无默认自由文本、私密、附件、内部ID/页坐标；保留遗漏及不可比条件；真实日期和值仍敏感。
- 三协议仅固定可审 grammar、模型/recipient/前缀/路径/方法/body 及 header policy 确切冻结。预览最终完整请求正文和实际首跳、成本与敏感信息；单次确认精确任务，不复用 E3b-1 local receipt 或测试连接授权，不允许任意 URL/header/body/角色/工具/流式。
- 已验证同一 profile 的精确合成推理为送出前必需条件；未知公共自定义/聚合不推定最终上游，拒绝健康请求；回环仅在明确可能转发且不保证最终接收方的单独知情确认后允许，警示 HTTP 回环非 TLS。
- 真实成员/账户/安装/源修订/服务 profile 与 endpoint/slot revision、P4 pause/ref generation/会话 deadline 与任务精确收件在准备、授权、每次 I/O、发布和 IPC 回流均复验；Account/owner 短锁、无 I/O 等待持锁。过期/撤权/取消/未知送达不自动重发，不能撤回已发送内容。
- 响应由严格完成态 provider wrapper 提取受限 JSON，再由本次冻结包校验固定模板/引用；拒绝原文、模型自由 prose、诊断/治疗、工具、伪证据/数值、截断及未授权比较。还原事实及程序限制来自 Rust，不由模型填数。失败保留事实表/安全码/trace，无自动重试、无真实分析存档/导出。

## Review Focus

- 客户端修改模型、事实、请求体、目标或者借用 TEST_OK grant、旧 E3b-1 receipt，均不允许出站。
- Key 目标/代次与账号和成员绑定；握手后、写前、每次 I/O 重新核验，禁止同 account 他成员/旧会话或 header 重放。
- 真实首跳及不确定转发分别披露，用户未确认健康数据、成本、可能转发时不发送。
- 严格完整包且有证据；provider 文本对模型指令的伪造、重复键、工具、拒绝/截断、状态或模型不符整包拒绝。
- 任何崩溃、网络错误、取消或遮蔽后不得把已发送未知标成未发送，也不自动重发；迟到结果不交新账户。

### Task 1: Protocol frozen wire & parser
- [x] Native exact bounded service_analysis constructors, sealed HeaderAuth purpose and digest, fixed actual body preview / wrapper parsing.
- [x] RED/GREEN all 3 synthetic protocols, wrong type/body/model/usage/key/duplicate/truncation/tools, old probe contracts unchanged.

### Task 2: Member-scoped native credentials and transfer bridge
- [x] Concrete execute_service_analysis with real member and account authority/slot checks; no arbitrary resolver or generic writer.
- [x] RED/GREEN actual synthetic SQLCipher/loopback and WinCred-specific test; deny preconditions, revoke during wait, no retries, no lock recursion.

### Task 3: Native run owner and eligibility
- [x] Fresh exact preview, token/selector/route/cost/digest/task expiry, model-verified check, one-use grant and explicit cancellation.
- [x] RED/GREEN actual account/member/local loopback, stale mutation/authority/confirmation/no-send before consent; output facts and native receipts.

### Task 4: Candidate IPC and explicit send UI
- [x] Separate native capability, clear authorized context and consent, status/error/cancel and verified result evidence, no P4 send default or E3b-1 fake authorization.
- [x] Real Chromium synthetic IPC deep/light zh/en, narrow, stale/hidden/explicit consent and errors; Windows real isolated WebView2 candidate smoke pending.

### Task 5: Integration and independent review
- [x] Strict error registry, Linux isolated native library full, web/build/browser/package, exact candidate tree.
- [ ] Actual Windows CI and physical candidate smoke.
- [x] Update docs/AGENTS/progress and preserve failures/limitations. Push candidate only; follow CI.
