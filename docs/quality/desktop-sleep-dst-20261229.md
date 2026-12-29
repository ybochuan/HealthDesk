# 桌面睡眠手录夏令时（独立候选）

冻结 main f50aacf25121cc007ac95fa923b6a50aa2444809。原 model.offsetFor 对 2026-11-01 America/New_York 01:30 默认 -240，而现有 episode.offsets 提供-240/-300；夜间23:30到01:30两个可能的真实时长120/180min。原 SleepPage.vue 的手录直接采用默认分支，确认存在语义缺口；不从设备导入重写历史。

候选仅三前端文件：复用现有 offsetFor 与 offsets 对每个端点选择，春季不存在时间拒绝，旧记录仅改备注不改原始时点/zone/offset；同一真实本地zone旧端点若明确选择另一个有效offset方可纠正，不同历史zone不自动改写。两个端点独立选择，变化清除旧选择，展示详情及版本偏移；native/CSV/storage/同步不改。Node24.24实测 sleep.test.mjs 2/2（既有春季和新增回拨/跨夜/无效日/历史保留及显式纠正），原脚本缺helper预期RED；**Vue完整构建及页面未验证**，云端 npm ci 多个锁定依赖下载报告损坏而停止，不绕过完整性。下一步在独立Windows/本地锁定前端依赖用正常 build、完整测试和聚焦UI验证（含回拨两端选择、重置、备注保留）。不合main、不触发远端CI。

其他桌面审查：报告采用Desk会话级owner处理脱离页面回执，睡眠/用药使用页面live标识，导航期间完成事务可能漏刷新是待合成UI复现风险，未证实；普通周期账本未纳入总日历，是功能/隐私设计项，默认不显示、不混入私密域。Windows备份文件sync及MoveFileExW WRITE_THROUGH存在，目录sync_dir no-op需明确断电耐久性边界；不盲改恢复代码。药物事实与提醒独立、报告原文range/flag保持原语义。
