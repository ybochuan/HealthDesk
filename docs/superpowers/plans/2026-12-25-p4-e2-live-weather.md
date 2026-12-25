# E2b-11 真实公共天气候选实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** 在 E4 第一轮修复候选基础上接通明确授权、无健康数据外发的真实公共天气预报，继续 E2 后续阶段。

**Architecture:** 保留 E1c 受限 HTTPS、原生账号/设备偏好、既有 Open-Meteo 请求 grammar 与严格解析器，新增独立 debug-only p4-forecast-live-candidate。只有用户在已保存公共城市后明确准备/确认一次才可发最多三个 GET。结果临时、分产品时效；独立合成 smoke mode 不可与真实 candidate 混建。正常构建没有实际读取权限。

**Tech Stack:** Tauri 2、Rust、Vue/TypeScript、现有网络 policy、SQLCipher、Win11。

**Spec:** [P4 方案](../../p4/01-P4智能扩展与联网安全技术方案.md)，[来源许可核对](../../p4/09-E2b-4天气数据源选型与许可核对.md)，[E4 账本](../../p4/10-E4整合验收账本.md)。

## Global Constraints

- 固定基线 1f7befbc37c8bde1cf5836a046042202b7bacb99，继承 E4 修复，独立支线；不动 main 或日用。
- Open-Meteo 免费接口限非商业用途；本候选仅本机个人非商业开发验收。不得以 CC BY 数据许可推定免费商业客户端权限；商业发行另作授权/付费或 self-host 来源评审。
- 明确首跳 HTTPS、三条固定产品请求、已审深圳/北京公开坐标及可能被服务商看到的 IP/城市，禁止精确设备位置、个人标识、健康数据、自报 URL/正文/Key、未知供应商。
- 只保留临时模型估计且发布时间未知；不把接收/有效时刻当发布、实测或历史。独立产品失败保留真实的其它成功项，不显示虚假无预警。
- 每次 I/O 及异步结果发布前真实 account/session/device revision、原生 OS barrier/期限、任务匹配；不后台自动发、重放或自动重发。
- 实际公开固定城市样本仅用于解析核对，不在仓库保存真实 provider payload；合成 fixture/实际源/真实桌面分别记录。

## Tasks

### 1. 真实公开来源候选原生 owner
- [x] Native feature 显式启用及 P4ForecastLive 独立一次性 permit，TTL 120 秒，exact revision / scope / 3 GET preview。
- [x] 现有受限 transport 接入，确认前零连接；取消/锁/暂停/改城 ABA 拒绝迟到和下一请求；各产品独立，全部失败为规范错误。
- [x] 真实公开来源结构用固定深圳 gazetteer 三条 GET 核对；不代表应用实际请求链路。合成 transport/decoder/Rust 权限测试与一次性许可红绿。

### 2. 原生命令和视图
- [x] p4_weather_live_available、prepare_p4_weather_live(token, expectedRevision)、start_p4_weather_live(token,ticket,confirmed)、cancel_p4_weather_live(token,ticket)；真实候选仅 debug 具备，正常/合成 build 不可实际发。
- [x] Vue 真实产品明确署名、City/来源/IP、非商业用途，独立状态/取消；手动刷新由逐次同意触发，不自动加载；旧 token/修订/页面生命周期抑制发布。
- [x] 前端真实 Chromium 模拟 IPC 验证默认 gate、合成样例保持、无真外联、过期、窄窗深浅中英文。

### 3. 收尾与后续 E2
- [ ] 整合审查、独立分支推送、CI 编译及真实 Windows 候选验收另列。
- [ ] E2b-12：空气质量独立产品，核对 Open-Meteo air-quality-api/CAMS 署名与地域/花粉缺报。不可将模型预测称为监测实测。
- [ ] E2b-13：Windows 单次定位、明确系统权限及本地受支持城市映射，拒绝/超时/覆盖不明保留手动。无原始经纬度 IPC/落盘/联网；实机需要用户授权系统权限。
- [ ] E2b-14：官方预警独立 QWeather 专属 host/凭据/许可/gzip 并发有界和多前驱撤回图；真实源有许可才能启用。中性通知及点击解锁独立 consent、实际 Shell 点验。
- [ ] E2b-15：严格许可的历史事实快照与成员明确绑定。缓存中临时 model forecast 不当历史观测；当前不配置真实留存。备份/恢复/导出须另有许可，不恢复授权。
