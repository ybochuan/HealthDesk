# Q-B 桌面质量修补候选：首批问题闭环与验证

候选源码 `2fc7026656e221c64862b21159761dfc57c772e8`（tree `ded4e80365f3e3bcf96414dc85145d4674c07339`），基线 `fb20490`。独立候选分支 [feat/qb-desktop-quality-20261226](https://github.com/ybochuan/HealthDesk/tree/feat/qb-desktop-quality-20261226)。原 15 项 Q-A 加本机观测 Q1-04，共 16 项。

| 问题 ID | 修补与证据 |
|---|---|
| Q1-01/02/03 | 6157b80：日历对比度、类别可分辨记号和可访问名、医学参考字号统一；真实 Chromium RED 14 项失败 → GREEN 26 断言，原参考 6 组合格 |
| Q1-04（新增） | abaeffd：auth 外框/客户区物理尺寸独立、按 frame 约束工作区、DWM 后有界补偿；仅 main 本地只读 inner-size ACL；窗口测试 22/22，包括狭窄区、100/125/150%、代次、回返/隐藏状态；真实本机回环另见本机证据 |
| QA-Q2-01/02/03、Q3-F01/F06 | ce738b5：概览唯一入口且保留摘要，提醒首读/刷新失败状态和共享在途门槛，诊断焦点，固定提醒设置动作名称；9/9 定向，2/2 双语主题真实 Vue 浏览器 |
| Q3-F02/F03/F04/F05 | ac7c921：区分认证字段反馈、家庭备份枚举失败/真空、复制失败/迟到、错误码目录空态；19+6 RED 断言，4 个双语回归组通过 |
| Q5-01/02/03 | c16a662：报告提交由当前成员会话承接（代次+token+alive），限制 500 行新增，记录自然日内按实际结束时间稳定排序；10/10 Chromium（含 ABA、499→500）及 4 排序单测 |

本地五提交先合成候选树 b7fc63a，GitHub 私有分支通过精确 tree 构造并核验一致。集成 **393/393 前端、vue-tsc + Vite build、104 / 26 错误目录、11/11 套隔离 Chromium 脚本**（q1-a-visual、qb-reminder-actions、q5-reports、family-backup、settings-support、window-shell、access-lifecycle、medical-reference、medical-reference-focus、v2-interaction-polish、modal-keyboard 12 组合）通过；Windows 候选也复跑完整 393/393、构建与 E0 85 项冻结检查/5 负控。Chromium 使用真实 Vue 组件与 synthetic IPC，不等同物理 Windows/原生授权验收。

## 审查状态和边界

以上为发现项修补及合成回归通过，非全 Q1–Q8 的 48 条闭环。实际 Windows 测试和首次失败/重测证据见 [本机账本](qa-local-windows-evidence.md)。不更改生产联网/私密权限门槛、不使用真实供应商或健康档；签名、真正锁屏/休眠/横幅、隔离 VM 等门槛单列。Q4/Q6/Q7/Q8 及其余适用子项尚待完整冻结/验收，不给最终评分或商用上线结论。


本机 150% DPI 真实阅读窗回环与 ACL 定向以及 7 组实际 WebView2 正向/隐私/恢复均通过。Q7 交叉测量提示返回焦点中位数开销，保留精确数据并另作后续优化，不声称全量质量通过。5 套新/扩展回归已加入常设 CI 脚本，静态解析通过；未运行远端新增 CI。
