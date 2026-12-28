# M5 05e U1 正常授权的独立冷机验收（2026-12-28）

## 结论与边界

**U1 单次真实 4KB 官方 API36 合成冷验收 GREEN：原始 mode=all 1/1。** 两个旧冷 AVD 的 aggregate gap=2 RED 保留。新观察为：通过官方 Health Connect 权限 UI 正常授权后，在第一次 seed 以前，Activity 的 App sources 中明确显示 Synthetic HC 05e fixture 为第 1 个源；全程不调整优先级。原冻结 APK 原测试首次运行即通过，不补零、不重启、不重复执行、不使用 pm grant/revoke。该对照强烈支持旧 shell grant 跳过 priority-list 注册的夹具机制假设，符合 [AOSP CTS 权限优先级测试](https://android.googlesource.com/platform/packages/modules/HealthFitness/+/8d79b9403cee11fdd9d2bea173adff0edb6bec13/tests/cts/src/android/healthconnect/cts/HealthPermissionCategoryPriorityTests.java) 与 [AndroidX 说明](https://android.googlesource.com/platform/frameworks/support/+/8a8a2c465a76980b5aeaa9153e57f8aedd9a40cc)。历史两个冷 AVD 当时未保存公开 priority-list UI，因此不宣称对每个旧 RED 已完成直接根因证明。没有产品源码变更，不关闭跨机、16KB 真实 SDK、生产授权、真机或 R0 发送门禁。

## 固定对象和环境

- 原产品／测试冻结：b7f422619aef3fff37c2aed776514a12c32821ea；独立一次性脚本：d580c7b1bc740087e0d03311c00dd4e208df1492（Windows checkout 为 CRLF，脚本 SHA256 ae13aa40d2a68092026eaa77a3b80c752c93b55a8d8d1e11b1148d8623a7118b；Git tree 未改）。
- 官方标准系统镜像 system-images;android-36;google_apis;x86_64 rev7、extension17；独立新 AVD HD05eUiGrantSynthetic，emulator-5588，sdk_gphone64_x86_64/ranchu/x86_64，实测 PAGE_SIZE=4096。
- 同一 boot ID 097ad7ae-d891-4834-b696-0ae85d53e46d，UTC 日 2026-12-28，飞行模式=1，Wi-Fi/蜂窝禁用；仅独立新合成设备，安装前没有 HealthDesk 包。未接触真手机、用户健康记录、真实账号、R0 或网络业务。
- 原冻结 APK SHA256 （安装前、预检、测试前后均一致；apksigner 验证通过）：

|包|SHA256|
|---|---|
|org.healthdesk.preview.m5hc|d1c12b7b1744a8549b0867c87f37c8ddbeee131d3a0707020d517bbb19d3c7fc|
|org.healthdesk.preview.m5hc.test|474ba526b9a7347cbaa6b8ae815558f621a7049061cd3dba816d097c02a1f42e|
|org.healthdesk.synthetic.hc05e|3aba131860c46cc6692f8fdf969e79ed03a6a37c8a3812050fecdb37d2346561|

Reader/test 同 signer c405ac6d126d271b558bab42533564a4ddd94204c577d26ff00a927d727389bd，writer signer f595aaf153f53615b5dcef3e6743902f34326806b3586e6620a4f967b7c7dc59。原三包未重新构建。

## 公开 UI 与原生验收实际步骤

由公开系统 ACTION_MANAGE_HEALTH_PERMISSIONS 指定合成 package，再通过公开触摸界面逐项操作。首次引导 Get started 后：
1. Synthetic HC 05e fixture 仅 Sleep、Steps、Weight 三项 Allowed to write，分别启用并确认全开；HealthDesk · Preview 仅上述三项 Allowed to read，分别启用并确认全开。
2. 系统 Settings > Security & privacy > Privacy controls > Health Connect > Manage data > Data sources and priority > Activity。尚未 seed 时，公开界面 App sources 明确显示 “1st in the list Synthetic HC 05e fixture”，记录 priority-before=present，不调整列表。
3. 执行 d580c7b 冻结脚本 run --priority-before present --confirm-only-synthetic-normal-ui-grants，唯一一次原 HcEmulatorTest#platformRoundTrip mode=all。严格状态序列 1/0，OK (1 test)，INSTRUMENTATION_CODE -1，所用时 6.328s，exit 0。仅 initial/delta 两个设计内阶段的 frozen writer 各执行一次且返回 fixture=initial-ok / fixture=delta-ok；前后 APK、boot、UTC 日、飞行模式相同。
4. 回到同一系统公开 UI，Activity Data totals 显示 December 27 的 1,234 steps，Synthetic HC 05e fixture 仍是第 1 源；Data and access > Steps > Entries > Yesterday 显示同源 1,234 steps 条目和汇总。仅合成数据在截图中，未访问平台数据库。两个合成 app 的实际系统权限通过 Remove all 公共确认分别撤销，三个开关均全关闭，保存截图。只关闭该独立 AVD；adb devices 为空，无 emulator/qemu 进程。资源释放后 D=70.49 GiB、RAM=20.81 GiB。

### 旧测试原样仍约束

- 三种类型授权 READY；seed 以前数据为空。体重初次 105 条、至少3页；初始中断/第二页中断后续走原游标恢复。睡眠1条及 28,800,000ms。
- 步数没有记录的5日与真实记录的2日严格区分，原 stepAggregateGaps=0 断言首次通过；两日仍因原判定 source-incomplete 挂起审核（steps.active=0、review=2、stepIncompleteSources=2）。持久证据只保留原字面0与1234，绝不是把 gap 补0，也不得发布为有效日步数。
- Delta 体重104 active、1删除；较早版本 raw 62001、当前63001、来源 org.healthdesk.synthetic.hc05e、墓碑、sleep一致、失效租约后读取失败；SQLCipher 原 verifyEvidence 证明3源终态游标、原2条step segment、无手录体重记录、无 weight_outbox。纯 test 专用 lease 不是生产授权。没有额外执行 denied/revoked mode，只是最后公共 UI 撤权观察。

## 原始证据固定

仅本机独立合成证据目录 D:/HealthDesk-worktrees/p5-m5-ui-grant-20261228/.p0/u1-evidence；不将二进制/APK 或运行数据纳入仓库。以下 SHA256 对照实际文件：

|文件|SHA256|
|---|---|
|preflight.json|15e2a2d1adb9432547fc033cd9227b1a0f9e0fc81fd39ba3efcda49d2ef683e1|
|run-started.json|3e31496bf011dac92928dd9806c67d4ede2506c76d20ff2daae1e3a10656946e|
|cold-all.log|d0f99c29c2557235938b9054c6b7f7ef83a1af74512a2b32d561efe09daf3ccf|
|result.json|d71e01d76f3336853f93834bc51cc17f4813e77a70f14a2bff4fd492d1588983|
|seed-initial.log|c4f48f7949c816de25d9e8601e59c7ca68d0be52d6a0c0765a63a84da6c481d8|
|seed-delta.log|b38657d9e45183453b628a5cb8d20e2da13309d40d85a9d918301d71f2e5ce95|
|writer-permissions.png|aef73f74ac84531a18632d03863de4c9e179b3897b683373c5a167b3ef5f1c74|
|reader-permissions.png|1d93c40442b20bbb035aa8221b9750e9cf3ebbe17accb24b203e56d20eb3f2e3|
|activity-sources-before.png|5952040ae7542cb3cda91d25e76d20a2c913cb750184b1bc10acc52fd5c6f9e4|
|activity-sources-after.png|e6da6c047639d75b0e6aab640a18607e1f6542ee1a5f6905266e39cbe1e9e581|
|writer-steps-entries.png|7b63804d915932bfa0f9cd6ac051475ecf5470da88ad1b6f425d21af8b51ee2f|
|reader-revoked.png|920a61f301efb11ae099902dbf38d1e3bb56dc74eca34fe2f8cce51f002708e8|
|writer-revoked.png|7608f0057dc089afc1230d67481a7e3c13ae998f263be763d0ef2bd1f6771b8e|

## 余下门禁（不得因 U1 降低）

本次确认正常公开 UI 授权在独立冷机可注册来源并让原 SDK 聚合门禁通过。以后应改进测试夹具（独立变更，真实公共 UI 授权 + 只读见证），再做另一全新同版官方4KB冷机对照、正式16KB原生兼容及最新组合版真实 SDK 验证，不重复此 U1。保持源状态零/缺失/不完整、授权/锁/成员/游标、来源和真实时间/offset严格区分。M5 新只读事实桥/统一来源承接、真机许可及业务发送门禁另行验收；不把旧测试冻结的通过冒充新产品构件或生产功能通过。
