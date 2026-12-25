# P4 E4 第二轮组合验收实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox syntax for tracking.

**Goal:** 以最新 E2 候选 `6dfa8b1ee35af13bb7fa78c90841aeb1d5cca340`（包含 E4 第一轮修复）完成可在云端重现的跨功能验证。
**Architecture:** 独立 E4 候选，不改 main；保留 E0 冻结状态。只用实际编译前端、合成原生 IPC、实际原生可运行测试及独立 hosted Windows CI，物理/厂商证据另列。
**Tech Stack:** Vue 3/Tauri 2/Rust SQLCipher/Node 24/Chromium。
**Spec:** [E4 整合验收账本](../../p4/10-E4整合验收账本.md)、[P4 方案](../../p4/01-P4智能扩展与联网安全技术方案.md)。

## Global Constraints
- E2 实机延后；真实位置、厂商、Key、计费、健康信息、日用安装、正式联网/更新、P5/D6 不变。
- 保持现有断言，不以更宽超时或放松校验消除可重现错误；发现缺陷先 RED 后 GREEN。
- 1280×720 是逻辑浏览器视口，不是物理 DPI；合成 Tauri IPC 不等于实际 Windows WebView2。

## Review Focus
- 四种语言/主题组合中铰接 UI 重叠、水平溢出、焦点/错误文案不清。
- 天气每产品确认，过期、换源及候选关闭必须阻断网络行为。
- AI/settings 旧票撤销、默认入口、未批准外发及更新能力回退。
- 医学参考、备份、设置、D4/D5 的既有证据不可冒充最新实机。
- 保留每次执行入口、退出码、实际 PASS 组及未测项。

## Tasks
- [x] 基线：核对 Git 祖先/状态，npm ci、npm test、npm run build。
- [x] 天气：现有 `p4-commercial-weather-products.browser.mjs`、`p4-location-proposal.browser.mjs` 加四种 1280×720 组合与 reduce motion 检查；执行真实 Chromium、保留零外发和每产品授权。
- [x] AI/模型设置：独立审查实际浏览器 UI、主题语言、键盘、错误及外发边界。
- [x] 旧功能：独立执行设置、参考库、程序更新默认、键盘和 V2 浏览器回归；实际 Windows D4/D5 保留隔离待验。
- [x] 原生权威生命周期独立审查；可证实缺陷随回归修复。
- [x] 合并不冲突的测试和修复，复验全部变动场景与常规 build/test；在专项账本明确当前证据，推送独立候选。

- [ ] 独立产品候选及 CI 分支发布并核对远端 SHA；真实 Windows 实机、供应商及完整 OCR matrix 待验。
