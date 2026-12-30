# SD02 普通运动墙钟时间修正计划
父 c50af8659219dac94ffee8c91243370829c1fc23。仅 ActivityPage 与独立活动端点 helper/测试；不改 model、sleep、activity 统计、同步及 FIT。
1. 以冻结 ActivityPage 原 moment 逻辑在 TZ=America/New_York 复现重复 01:30 默选、显式后偏移不生效、缺失时间拒绝；验证现有 dailyTime clock 和 utcLabel。
2. 新的 activity-time.ts 复用 clock(localZone) 解析新/改动端点；同一历史墙钟优先保留完整旧 Moment；能确认原时区重叠且原偏移有效时才提供可明确变更的偏移选择，旅行/旧时区不可验证仍保留。非法或重复未选择 fail closed。
3. ActivityPage 两端选择器、清除随字段改变的旧选择，保存解析为同一 helper；详情显示已存 UTC offset。保持 midnights 原分支、统计/数据模型和其他页不变。
4. Node24 测试真实 helper 和既有 activity/overview/sleep；仅云端合成数据。Vue/Windows 未执行即标0，不合主线。

## 实际工程结果（2026-12-30）

- 冻结 ActivityPage.vue 6b1271d6d8da0f167a9128f21dd6868ad5ea8cff，原 review ad8d2a9d5443cbeefddd84270f7b84818b9c3226；messages.ts 0fa0cb501395763519c9beda51588ecd4c5a1262；Desk.vue 1da6d270658b541ca146a17cfb342df329ff888c。复用现有 dailyTime.ts clock/localZone/utcLabel，现有 d3Offset/activityTime/badDate 中英文标签；不改 model.ts、sleep.ts、activity.ts 或其他业务页面。
- Node v24.24.0（指定云端，只读）。以冻结 ActivityPage 的旧 moment 函数原样抽取，薄适配为单选基线执行目标测试；RED 3/6通过、3/6断言失败 exit 1（重复时钟仅一候选、历史重复时钟没有另一选择、变更后的重复时钟没有另一选择）；早期未strip TypeScript 的语法错误不计测试结果。新实际 activity-time.ts GREEN 6/6 exit 0。纽约 2026-11-01 01:30 [-240,-300] 对前夜23:30分别为120/180分钟；缺失的春季02:30与非法日期/时间拒绝；历史原对象保留、明确改偏移和新端点旧选择拒绝；已记录偏移格式得到验证。旧 activity 3/3、activity-overview 6/6、sleep 1/1 合计10/10 exit 0（包含跨午夜、23小时春日、周聚合、零/缺失）。
- 实际执行方式：旧 RED 使用 Node stdin + stripTypeScriptTypes 后内存 data module（原函数旁薄适配）；GREEN 和旧套件使用 Node -e + module.registerHooks 白名单内存模块（本地虚拟 file URL；冻结源码不改；对 .ts 使用 stripTypeScriptTypes，测试 .mjs 原样载入）。第一次大 heredoc 因只读无法创建临时文件，未运行该次测试，后以 -e 运行通过；没有写任何磁盘、没有改变权限。相关冻结源码及测试18个Git blob如下。无真实记录/数据库访问。
- 未运行 Vue/Vite/TS 编译（依赖不可用）、真实 DOM 及 Windows WebView2、全量 npm test、原生 Rust 回归（均0）；仅新 helper 及旧独立模型测试通过，不宣布页面已验收。手工原时间未变时仍保留既有 midnights，改日期仍使用旧 boundaries/offsetFor；极少见跨时区/午夜自身重叠或缺失的保存合法性继续由已有原生校验限制，本次不扩大统计/跨时区语义修复。用户明确裁定前不合主线、不运行日用、不改 T04-A2/FIT、权限与同步，不触发远端CI。

## 模块白名单
- `p1/web/tests/activity.test.mjs` `cd9c586386288ebb6f13a78208320522a6e98083`
- `p1/web/tests/activity-overview.test.mjs` `c6f2dfd3f0d49892e74360fae12832f90293d414`
- `p1/web/tests/sleep.test.mjs` `f1dee550818e2fb647672e56b964a79964f8b844`
- `p1/web/src/dailyTime.ts` `0d1ead3bd4ed56e8a3710801701bff9fbd876350`
- `p1/web/src/model.ts` `9223c23d9d8a7ed616c0608e21be5245b87febc0`
- `p1/web/src/sleep.ts` `f2f65e48c95cfe5e28f7bdd7a1843c4809951d90`
- `p1/web/src/activity-overview.ts` `f2e13f517c5eb05183aeec60c2e9c5e5b76621f2`
- `p1/web/src/activity.ts` `faebfe5a1f3536150a5bda0915ebb77606b464f1`
- `p1/web/src/calendar.ts` `20a46f64da5d18ef9d01967a55afd9f0145b7f9a`
- `p1/web/src/visit.ts` `3267bba29c9b61536aee24364919e18d81f241a2`
- `p1/web/src/medication.ts` `61973ba9ad930332fc8557d0d8db56ba19eac37d`
- `p1/web/src/encounter.ts` `ec49b7985dd22b946b8bf588b2a18d91cba4cd52`
- `p1/web/src/episode.ts` `9cdba067cefb72d095566a32f79c4a9f2daa9ce4`
- `p1/web/src/routine.ts` `651d3466d069b529bbfd9aaa6e99566c62c45267`
- `p1/web/src/reports.ts` `976c1ea8f91b733b4f4fe66ef3b39a528296c797`
- `p1/web/src/follow.ts` `3fb2abd5e4369d758f11cf25ffad1fd870184e69`
- `p1/web/src/agenda.ts` `2bc6917ca898867a3c52a2629ab93a8013a52787`
- `p1/web/src/labHeaders.ts` `8bae16c00edef02ddfbf18bb34db65789d3c6e45`
