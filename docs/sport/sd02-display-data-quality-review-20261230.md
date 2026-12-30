# SD02 运动工作台显示与数据口径专项复核
2026-12-30 · 独立只读业务审查 · 不涉及 T04-A2 或权限/恢复实现

基线 `54b833d8ba77e6592e0d4b80c6def1b74d419627`，对照 main `82bbc8e7229e8d1dbb9c54568364e2d34082f494`。已核查下列 11 个显示、统计、导出和既有测试文件 Git blob，两树 11/11 一致。未运行应用、Vue 构建、Windows、Android、真实设备、导入或写入，静态发现与纯时间/单位算例不视为实机验收。T04-A2 保持暂停，不改变业务库、同步、权限、回执或主线。

## 现有正确设计（保留）

- `p1/web/src/activity.ts:79–98` 与 `activity-overview.ts:48–60`：运动时长按记录日界分段，次数、距离、运动步数按开始日聚合；运动步数独立于全天步数。既有 `activity.test.mjs` 首项有周日23:45→周一00:30 合成样本，周日 15 分钟/1次/3.04km/4200步，周一30分钟/0次/无距离步数；`messages.ts:356` 已有中英统计口径说明。上述是现有测试断言，非本轮新运行。
- `activity-overview.test.mjs` 检验已记录零与未记录 null，`ActivityOverview.vue:53` 用 — 显示缺失值，数值0照常显示；此语义不得因未来新增曲线改变。
- `tcx.ts:21–50,108–113` 明确区分活动秒数（圈时间之和）、含间歇时间跨度（按统计分钟投影）、原始米与统计舍入米，`TcxPreview.vue:173–183` 显示原始值和统计时段；`messages.ts:309,324` 已有中英含间歇说明。维持现有 TCX 行为，不作统一字段的无依据重命名。

## 本轮发现及下一步（按优先级）

| 优先级 | 源码位置 / 现状 | 建议与验收 |
| --- | --- | --- |
| P1 | ActivityPage.vue:87–89、model.ts:57–60；修改新的起止时间以宿主 Date 得到单个 UTC 偏移，旧时间未修改则保留原对象。详情 ActivityPage:141–142 只显示 zone，无单独 offset。 | 对夏令时重复墙钟时刻，应显式区分两个合法 UTC 偏移；缺失时刻不能保存，未修改的历史端点保持原数据。显示实际记录偏移（如 UTC−04:00）。该项为源码静态问题，Windows 页面尚未实机复现。 |
| P1（未来接线条件） | activity.ts:6–7、ActivityPage:134、ordinary_export/temporal.rs:13–15 仅支持已有 manual/TCX 语义；导入来源布尔量目前映射为 TCX。 | 新 FIT/GPX 的来源必须有显式展示类型，不能沿用 TCX 标签或把未知来源冒充手录；普通旧 manual/TCX 行保持现状。新格式未接线前不开放相关按钮，不以设计稿或 A1 测试当已支持。 |
| P2 | ActivityOverview.vue:75、78–79、109 与 messages.ts:45 采用“本周步数/Weekly steps”标题，实际只汇总运动记录；数字行虽有运动步数标签，但标题仍可能被理解为全天。未记录距离显示“— km”。 | 概览标题明确“本周运动步数 / Weekly exercise steps”，在周概览复用现有 sportRule 短说明；无记录显示 — 并避免把缺失解释为0；真实零显示0。保持圆环分母为本周已记录总量，不把它误标为目标完成率。 |
| P1（未来曲线） | fixtures/sport-contract/v1/base.facts 的独立原始合成样本：CYCLING 1796083200000→1796083259000 ms，active 56500 ms，distance 123456 cm，HR缺失、120 bpm、POWER 0 W。 | 在只读详情明示活动时间、总经过时间、间歇；原事实单位与显示换算并列，曲线断开缺失点、保留真实零点。不要用总时长代替活动时长、将空心率变0、或将步数缺失猜成0。未来实现应从真实公用运动事实接口取得这些值，而不是写进普通 Activity 的旧字段。 |

### 独立算例（本轮实际 V8 / Intl 计算，不代表应用运行）

- America/New_York：2026-10-31 23:30 GMT−4 = 2026-11-01 03:30Z；2026-11-01 01:30 同时对应 05:30Z(GMT−4) 和 06:30Z(GMT−5)。同一墙钟终点可得到120或180分钟，必须避免默选后把其他结果当错误。
- 合成 FIT 原字段推导：经过59.000秒、活动56.500秒、间歇2.500秒、123456cm = 1234.56m = 1.23456km；若普通周概览以三位小数呈现约1.235km，原事实仍应保留精确值；无 HR 两个缺失/零语义不能混。

## 后续 UI 独立验收重点

1. 现有手动录入和 TCX：零/空距离步数、跨午夜/跨周、双时区偏移、作废后旧统计、深浅主题/中英文/小窗口。
2. 未来精确运动只读卡片（专门批准接线后）：来源名称、采集方式、原单位与换算、开始/结束及 UTC 偏移、活动/经过/间歇、完整样本与缺失标记、圈/时间序列、多指标同一时刻、不足一分钟不夸大表现。
3. 导出应与当前详情来源和显示数量一致，旧版 manual/TCX 逐项回归；还未启用的其他来源显示能力未就绪，不通过 UI 暗示已连接。
4. Windows WebView2 真机通过前，不标记 UI 完成；Android/桌面各独立程序只在后续已有数据合同范围对齐，不因本轮静态审查触及同步或存储。

## 冻结源码核对

- `p1/web/src/ActivityPage.vue`：`6b1271d6d8da0f167a9128f21dd6868ad5ea8cff`（main 一致）
- `p1/web/src/ActivityOverview.vue`：`af249b640f7abc9fff24df1892f33fbad57d147a`（main 一致）
- `p1/web/src/activity.ts`：`faebfe5a1f3536150a5bda0915ebb77606b464f1`（main 一致）
- `p1/web/src/activity-overview.ts`：`f2e13f517c5eb05183aeec60c2e9c5e5b76621f2`（main 一致）
- `p1/web/src/TcxPreview.vue`：`795efa604c5d1eea2cd190a57730793c23b3915a`（main 一致）
- `p1/web/src/tcx.ts`：`4945c22795bbd62e981830294f89aee7a0024964`（main 一致）
- `p1/web/src/model.ts`：`9223c23d9d8a7ed616c0608e21be5245b87febc0`（main 一致）
- `p1/web/src/messages.ts`：`0fa0cb501395763519c9beda51588ecd4c5a1262`（main 一致）
- `p1/core/src/ordinary_export/temporal.rs`：`879fd914dc75c23f2d9cba68630917c8a4d502a3`（main 一致）
- `p1/web/tests/activity.test.mjs`：`cd9c586386288ebb6f13a78208320522a6e98083`（main 一致）
- `p1/web/tests/activity-overview.test.mjs`：`c6f2dfd3f0d49892e74360fae12832f90293d414`（main 一致）

结论：现有跨周、主来源、空值/零值、TCX 舍入设计值得保留；新运动格式的来源标识与真实时间/单位展示需要明确独立验收。本轮仅业务显示质量文档，无代码改动、未运行新的自动化回归、无正式发布。
