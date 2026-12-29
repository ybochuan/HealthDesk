# 桌面记录成功回执脱页审查（独立合成诊断）
基线 main f50aacf25121cc007ac95fa923b6a50aa2444809。检查 SleepPage/MedicationPage/SleepImport/Desk/App 五个精确 Git blob；诊断脚本仅提取冻结源码三条写入函数，移除类型注解，在 Node 模拟异步返回。没有实际 Vue、IPC、授权、持久化、路由或 native 执行；不绕过实际界面限制，不触发生产操作。

```bash
node p1/web/tests/detached-record-receipt-audit.mjs
```
2026-12-29 19:50 UTC+8，独立云端 Node24.24 六个合成场景实际运行、退出0。三条命令各一次合成成功回执（2事件）：
|入口|保持挂载：parent update/事件数|强制卸载：parent update/事件数|
|---|---|---|
|睡眠手录 save_sleep|1/2|0/1|
|用药记录 save_medication|1/2|0/1|
|睡眠文件 change_sleep_sources|1/2|0/1|

源码层：SleepPage/MedicationPage 在 native await 后检查 live；SleepImport 用 generation 检查并在清理时撤销。Desk 持有原事件数组并用于日历投影，因此被卸载时可能漏掉成功回执。**不是已证明可由普通用户触发的缺陷**；忙碌对话框禁止遮罩关闭、close() 拒绝忙时关闭，真实可达性待证。保留原所有锁、member/token/generation及安全门。诊断脚本不是默认CI门，也不要求以后继续漏掉回执；源变化时拒绝运行并需要重新审查。

下一步使用锁定依赖和实际浏览器：扩展 q4-record-routine.browser.cjs 的延迟合成 IPC（确认模拟保存实际前进）、参考 q5-reports.browser.cjs 的 session lock/ABA/member-switch/return-while-pending。分别尝试正常侧栏、返回、通知定位、窗口动作；记录实际可达与拒绝。如无法合法离页，不改产品；如可达，沿现有 Desk 报告 owner 模式上移回执所有权，child 仅处理本页呈现，保持 token/stamp/member 检查、同域互斥及全量账本旧响应防覆盖，再 RED/GREEN 与全量 Vue/Windows 回归。睡眠 DST 候选9b7a5f0 独立，本诊断基线不可混用。
