# P4 E4 整合验收实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** 在 E2b-10 主线固定基线上建立独立 E4 验收账本，复现并修复阻断问题，补缺而不虚报正式启用。

**Architecture:** E0 合同与 85 项 notRun 模板冻结。E4 独立记录每项证据的产品 SHA、构建特性、执行入口、结果与未覆盖边界，区分历史执行、此轮执行和物理/供应商门槛。

**Tech Stack:** Tauri 2、Rust/SQLCipher、Vue 3/TypeScript、Node 24、WebView2/Chromium。

**Spec:** [P4 技术方案 §8–9](../../p4/01-P4智能扩展与联网安全技术方案.md)；[E0 验收模板](../../p4/p4-acceptance-v1.json)；[AGENTS](../../../AGENTS.md)。

## Global Constraints

- 基线 `aec0da5bd209e3480f5537aedb664657de586206`；独立候选分支，不修改日用程序或真实档案。
- 未授权默认无真实供应商、真实定位、真实 Key、真实计费及真实预警发送。合成数据、回环及模拟 IPC 不替代实机。
- 原生权限与成员隔离、撤权代次、固定短期许可、错误去敏、更新签名与退出登录门槛不放松。
- P5/D6 与正式启用独立，不因 E4 审查扩大范围。

## Review Focus

- 未来日期超过 JS 最大安全计时器延迟导致快速循环；预警到期后不继续唤醒无用边界。
- 参考库切换但原报告行不变，历史项仍可查看但过期，已发或新导出许可拒绝。
- 拼错 desktop smoke mode 不能默默执行默认用例。
- 回归证据区分真实供应商、Windows OS 原生事件、模拟环境和历史版本。
- 未授权默认行为、成员/会话切换及备份恢复不能复活旧权限。

## Tasks

### 1. 基线证据及可运行回归
- [x] 固定 Git SHA 和实际构建能力，记录 repo 状态。
- [x] 执行 npm test、npm run build、E0 合同、错误码、打包契约；独立 Linux SQLCipher harness 仅在隔离副本去掉不可运行的 Windows/Tauri/OCR，保留真实 SQLCipher；明确排除实际 OCR 测试。
- [x] 执行相关实际 Chromium 合成浏览器测试；记录初次失败及复跑，不降门槛。

### 2. 三路 E4 定向修复
- [x] 天气远期边界：在现有 P4Forecast/预警测试增加可复现超界计时断言，最小修复后验证 TTL、换城、撤权。
- [x] AI 派生历史：相同来源但 reference 更新时禁止授权导出，独立预览/最终交付重验，离线历史可回看；先失败再修。
- [x] desktop smoke 路由：未知非空 mode 必须退出非零，不改变现有明确模式与无 mode 默认，验证拼写误差及历史调用者。

### 3. 证据合并及冻结评审
- [x] 在独立 `docs/p4/10-E4整合验收账本.md` 对齐 N/W/M/A/U/I 共 85 项。未取得完整证据的标 partial/pending；历史测试不冒充本轮通过。
- [x] 针对变更重跑前端/原生/浏览器，检查 git diff 和错误码、更新根 PROGRESS 与 P4 专项记录。
- [ ] 审查后独立分支推送；实际 Windows/真实供应商未验项保留，不自动合并、安装或启用。
