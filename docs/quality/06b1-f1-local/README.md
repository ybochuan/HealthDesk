# 06b1 F1 · 普通成员本机用药候选

冻结父提交 `82bbc8e7229e8d1dbb9c54568364e2d34082f494`，独立分支 `candidate/06b1-f1-local`。按主线两份 P5-M6 ordinary-domain 计划做无外链切片。保留默认关闭的现有 M6 Debug 门（仅显式 m6Lab=true，未增加第二开关），沿用原 .m6 实验包身份，不能覆盖任何已有用户安装。没有日用构建、权限、通知、后台、库存、发送、同步或 schema 变化。回退可切回父提交，原日志格式保留。

## 现状与裁决

- 核对 e3dda44005c646de84ce3b97c2f81bba03f8d4f4 的 COUNT-SEMANTICS、只读投影与测试。冻结父与该候选的 Care 核心、CareStore、medication.rs、alerts.rs 和 medication.ts 无差异。沿用计数结论、校验过的依赖清单与合成夹具搭建方式。没有合并旧分支或沿用其通过数字。其 101 项可写场景仅描述旧路径，旧日志仍可读。
- 桌面 medication.rs 按单条记录版本，medication.ts 以历史投影当前值；手机使用 CareBook.revisions.size 和单记录最后 operation 双校验。Settings 与 Receipt 影响的事件序号、提醒 generation 和授权 epoch 均不充当业务版本。无跨端版本转换。
- alerts.rs 计全部定义。新增本机写入校验先复用旧 reducer，后核非作废 DosePlan 头（停用、过期仍计），超 100 的新增、编辑和恢复拒 input.invalid，作废可释放额度。旧超限日志回放、普通事实写入保留。CareStore 原 Room 事务内核验并插入，前后核 live，重试沿原 operation 返回原 CareVersion，内容冲突拒绝。未加第二账本或提醒回执。授权仍走 MemberGate.experiment 和租约 commit。
- 记录页与 FollowPanel 并列。计划与无关联普通用药分开，手填日期、分钟、时区与偏移，默认未知，明确确认；更正、作废、恢复须理由。现有频率、起止、停药原因与备注更正时保留，暂不提供其编辑。无时区旧事实可读，更正需人工补充有效时区。历史含关联的整条链不在此视图展示。无反应入口、计划转事实、归因、提醒、药柜或测试问答。冲突或提交结果不明清空表单并要求重读，不自动重发。

## 合成证据

从仓库根执行。Kotlin 2.0.21/JVM 17 与 JUnit 4.13.2 的 10 个 Maven Central jar 已按 kotlin-lock.tsv 及 Gradle metadata 核验，未纳入仓库。

|命令|退出码及结果|
|---|---|
|bash /tmp/run06（临时直接编译 m6CareLab/src 并运行下述四类，首轮测试 save 直调原 append）|1，22 项仅第 101 项未拒绝，见 red.txt。旧冲突与回放直接 GREEN|
|bash /tmp/run06（save 及 CareStore 接入 appendForLocalWrite 后增加投影和 DST 两例）|0，24/24，见 green.txt|
|M6_KOTLIN_DEPS=/tmp/deps bash docs/quality/06b1-f1-local/check.sh|0，复跑 CareContractTest、CareJournalTest、FollowWorkspaceTest、M6MedicationContractTest 共 20 旧 + 4 新|
|python p0/verify_mobile_contract.py|0，10 投影、26 非法批、18 原始 JSON、5 wire、7 序列 30 次尝试|
|python p0/verify_p5_plan.py|0，50 任务|
|node --experimental-strip-types --test p1/web/tests/medication.test.mjs|0，4/4|
|python -m unittest discover -s p0 -p test_android_ci_gate.py|0，34/34 策略单测|
|python docs/quality/06b1-f1-local/fence.py|0，冻结默认源、M6 门、27×2 资源与存储接线静态检查|
|bash /tmp/ui06（临时签名替身，非 Android）|初次及复查 1，委托属性签名不匹配；替身改用扩展 getValue/setValue 和显式 remember 返回类型后 0。仅宿主状态冒烟，覆盖新增计划、缺偏移拒绝、手工未知与更正、作废恢复、冲突及返回清理。临时替身不作为可复跑验收门|

## 仍待验证

无 Cargo 和 Android SDK，Rust 仅源码复核。未执行 Android Gradle、真实 Compose、Room/SQLCipher、MemberGate、备份、真机、4K/16K、远端 CI 或旧候选仪器测试。新增 M6MedicationNativeTest 1 项为待编译待执行源码，合成 live 回调不能证明真实授权。下一步先独立审查，另获设备授权后在空白隔离环境验证合成事务回滚、回执重试、重开、锁屏撤权及切换成员、UI 与旧 M6 回归；反应与跨端对齐另排。当前无产品通过结论。
