# HealthDesk P4 E0 / E1a Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox syntax for tracking.

**Goal:** 发布一个可审核的 E0 契约候选，随后实现原生网络权限底座，不影响 S5。
**Architecture:** 统一原生策略与各用途受限适配器；前端和第三方服务无直接数据权限。Accounts 捕获真实票据，传输不持锁，发送前与交付前复核。
**Tech Stack:** Rust stable + Tauri 2 + ureq 3/rustls + SQLite/SQLCipher/serde/zeroize；Vue 后续复用 S5。
**Spec:** [P4 设计](../../p4/01-P4智能扩展与联网安全技术方案.md)、[E0 数据契约](../../p4/02-E0数据接口与权限契约.md)、[机器可读 contract](../../p4/p4-contract-v1.json)、[验收](../../p4/p4-acceptance-v1.json)。

## Global Constraints
- `feat/p4-foundation` 从 main 681f409 独立推进，S5 PR #9 与 main、日用版不碰；S5 合入后才重基/UI 接入。
- E0 文档与 validator 不修改生产错误码、设置注册表、原生命令或数据库，也不连接真实天气/AI。
- 初始传输预算：10s 连接、120s 整任务、256 KiB 明文请求、1 MiB 解码响应、公开 GET 最多额外重试两次、AI 不自动重发；TLS 严格、拒绝重定向，显式 loopback 才允许 HTTP。
- 不持 Accounts mutex 等待 HTTP；来源不可比/权限撤销/锁定/迟到响应不交付。永不默认外发健康内容；P5 暂无真实监听。
- 先失败测试、实现、通过复跑，再记录实际证据与独立审查。任何新错误语义先登记 `docs/error-codes.json`，复用 CommandResult。

## Review Focus
- 宽权限伪装成正常配置保存、暂停恢复扩权、改变地址后复用旧 Key：N01–04/N16。
- 发送前与交付前的授权代次竞态、未知发送自动重试：N05–09/N22。
- DNS/连接 peer 不一致、恶意重定向、证书不正确：N10–14。
- 回环/聚合服务并不保证数据在本机，未知上游不能自动传健康内容：M14。
- 备份恢复与诊断哨兵导致凭据/成员资料泄露：N15/N17–21。

### Task 0: E0 文档和静态一致性（当前）
Files: docs/p4/{01-P4智能扩展与联网安全技术方案.md,02-E0数据接口与权限契约.md,p4-contract-v1.json,p4-acceptance-v1.json,check-contract.mjs}, this plan.
- [x] 用户决议写入独立技术方案并提交设计基线。
- [x] 四路并行只读审查，整合数据/API/授权/预设/边界与验收。
- [x] 执行 `node docs/p4/check-contract.mjs`，应报 8 purposes、13 providers、10 states、15 proposed errors、85 cases；负向夹具必须拒绝默认开启、终态复活、非 HTTPS 公网、旧码复用、虚假通过。实际 Node v24.24.0 退出 0，8 purposes / 13 providers / 10 states / 15 proposed codes / 85 cases / 5 negative controls rejected；只验证静态契约。
- [ ] GitHub compare E0 与 main，只允许 docs/p4 和本 plan。确认 main 和 S5 不动，提交独立候选并交审；本轮不声称应用实现。

### Task 1: E1a 原生纯策略与错误契约 
Files proposed: `p1/core/src/network_policy/{mod.rs,grants.rs,jobs.rs}`, `p1/core/src/lib.rs`, `p1/core/src/network_policy/tests.rs`, error registry/生成文件。
Interfaces: `Purpose`、`Scope`、`PolicySnapshot`、`RequestStamp`、`JobState`、`PolicyDecision` 精确以 p4-contract-v1.json 为准；`decide(&PolicySnapshot, &RequestStamp) -> Result<Grant>`、`check_stamp(&Grant, &PolicySnapshot) -> Result<()>`、`transition(job, next_state) -> Result<...>`。不透传前端 actor。
- [ ] N01–04/N19–22: 构造 fake transport counter，初装=0，weather-only AI=0，pause=0，resume 仅原授权，P5 无监听，未知送达 AI retries=0。终态→running 必须 Err；风控失败不改现有公开更新策略。
- [ ] 运行 `cargo test --locked --manifest-path p1/core/Cargo.toml network_policy`，在实现前红。
- [ ] 只实现纯策略、显式 transition 与候选错误常量；将所需错误码登记到现有表/双语生成器，不额外错误信封。
- [ ] 同命令绿；`node p1/web/scripts/error-codes.mjs --check`、`cargo test --locked`（在 Windows 环境从 repo 根按实际 manifest）、`git diff --check`。
- [ ] 提交独立 E1a 纯内核，不加 Tauri IPC/UI。

### Task 2: E1b 账号授权与凭据事务
Files proposed: `accounts_network.rs`, network_policy/{credentials.rs,grants.rs}, existing Accounts hooks + DB tests。
Interfaces: `capture_account(token: &str) -> Result<AccountNetworkAuthority>`、`revalidate_account(&AccountNetworkAuthority)`、`SecretsProvider::{write,delete,contains}`（native fetch only for actual authorized transport）；复用 `Accounts::capture_member` / `revalidate_member`。
- [ ] N05–09, N15–19 用两个固定屏障验证切人、锁定、退出、休眠、超时与读/发布顺序；跨账号 list/get/cancel 拒绝；fixture secret 在前端、审计、备份、诊断均 0 命中；目标变更旧 Key 不转移；新句柄写失败、CAS 失败、旧清理失败均保留明确状态；恢复无凭据/许可复活。
- [ ] 对应专项 cargo test 红；实现账号级 CAS、系统凭据 provider 抽象、恢复/撤权钩子（Windows 实际提供器另作验证）。
- [ ] 绿 + 现有 Accounts、IA、恢复全库回归；单独记录系统凭据保护实测。若不可用，不回退明文保存。提交。

### Task 3: E1c 受限传输与取消
Files proposed: network_policy/transport.rs + tests; 复用锁定 ureq/rustls。
Interfaces: `send(VerifiedGrant, FrozenRequest, CancelHandle) -> Result<BoundedResponse>`，caller 不提供任意 network URL/body；限定 DTO，传输派生 origin/path。
- [ ] N10–14/N22: mock HTTP/TLS 证书失败、跳转、DNS/peer 变化、私网/任意 scheme、无效 URL、超限/超时/取消、未知交付；断言不外发、不会自动重发、无半份发布。TLS 测试证书只用于合成夹具。
- [ ] 红 → 最小传输实现（deadline + bounded decoder + cancellation + pre/post checks）→ 绿；真实 Windows TLS 与目标 peer 验证单列。
- [ ] 复跑默认构建、现有医学参考/程序 updater、全库与错误码门禁；保留失败证据再提交。

### 后续独立计划（不自动开放配置）
- E2：天气 adapter/cache → 授权定位/cache 与成员日期联动 → UI/真实源；W01–14。先落实真实来源许可、费率和覆盖评审。
- E3a：版本化 provider 与账号配置/合成测试 → 协议/模型能力与错误映射；M01–16。真实厂商测试前必须用户批准合成短输入可能费用。
- E3b：事实/可比性/冻结预览 → 结构化证据校验/派生报告；A01–23。E3c 之后扩展跨模块与对话，工作台业务与设置 UI 分开。
- E4：S5 合并后 UI 注册、布局/双语/深浅/键盘→真实原生 DPI 等证据→端到端合成及回归 U/I。P5 和 D6 不被自动放行。

