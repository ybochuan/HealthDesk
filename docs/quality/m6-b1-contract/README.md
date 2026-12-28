# M6 06b1 合成照护事实对账与门禁（2026-12-29）

承接[普通成员剩余专题方案](../../P5-M6-ordinary-domain-delivery-plan-20261229.md)。本目录为**独立 test-only 合同证据**，不添加新的账本，不重写现有 CareStore/CareJournal/CareBook，不装配进 app、Rust 或任何现有 sourceSet。停止在独立合同阶段，待 M5/M6/M7 正式合并后再从实际主线复查并单独批准宿主接线。没有生产写库、药柜、通知、授权/同步能力变更。

## 冻结源

- Desktop main `f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88`；Android `73f7559f20fea5a2fbc9ec20189d11f1312f6fd0`。实际 TypeScript `medication.ts` 61973ba9ad930332fc8557d0d8db56ba19eac37d、`encounter.ts` ec49b7985dd22b946b8bf588b2a18d91cba4cd52、`episode.ts` 9cdba067cefb72d095566a32f79c4a9f2daa9ce4、`follow.ts` 3fb2abd5e4369d758f11cf25ffad1fd870184e69 在两树一致，共4实际 TS 文件直接 import。
- Android 实编 `CareTasks.kt` d9ac92ac76bf259c126256a3a6234dd0645b25ba、`CareJournal.kt` 92a3784ef127187ff258df84c80d45948b0a7597、`CareReminders.kt` 714bdd360e248ab7070f503db14310d7ca0d4cfb、`FollowWorkspace.kt` e88811acef30d2c9b3230528f0961a5f08589d62、`LeaseArbiter.kt` 3a45f8d272556f737d41c7eefbf66bf31cae28f4，另实际旧 JUnit 3类。完整12个 blob 锁在 check.sh。基线与实际编译输入逐一 git hash-object；使用已冻结 verification-metadata.xml 的10个 jar SHA256，执行 Kotlin2.0.21/JDK21.0.13，目标 JVM17；Node24.24。没有新依赖，不改基线文件。
- 静态对照（未编译这些原生源码）：`p1/core/src/medication.rs` 0d4dcb4437114ec61774f7b413cd268922d42522、`alerts.rs` 87c5cecf9a32152f07ab4cbb85a3946373e2f408；`mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/CareStore.kt` e5eb42ff2c605c8327604682d5cb6c7b0e9d66c2，`app/src/main/kotlin/org/healthdesk/preview/MemberGate.kt` 9d0b71bd8bbb5b74486df4b4368c09cd5464a96f。

## 实际运行与保留的负证据

| 证据 | 结果和边界 |
|---|---|
| 9个共享合成序列 | 桌面真实 `medications()/medLinks()` 9/9、手机真实 CareJournal/CareJournalCodec/CareBook +只读投影 9/9；每步 codec 回读恢复。双方投影字节 `cmp` 相同，SHA256 **cf1f8f0ebe461ebefccc7da881a3911e04fc513e8ff18a4e97428bf12f009ef7**。计划/前台回执不进入桌面实际用药投影；实际用药仍需独立事件；原剂量字符串/未知、否、是与源时刻、复用本地 DST 重叠偏移，反应独立、作废/恢复、历史源关系保留。共享测试只比较事实投影，桌面 native validator 未执行。 |
| 8个新增 Kotlin 边界/差异检查 | 8/8，其中7个实际拒绝/隔离/代次/复查边界和1个容量差异的明确观察（通过该诊断断言不等于跨端容量达标）。真实 `LeaseArbiter` 纯排序：撤权先于 commit → 旧 A/B/A ticket 零新事件；当前 B 保留照护代录来源；前台=false/单调到期 → 拦截；合法 commit 后 revoke 保留之前事实，旧 delivery 需受 native gate 拦截。真实 CareJournal 拒错 source、错误 replay、外部 encounter 缺原生证明；保留旧失效关联但不能新增。实际本机存储/OS/权限不是该纯夹具。 |
| 故意旧桌面计数误用 RED | 在实际 Android journal 含一个用药事实、后有另一计划时，拿桌面该药物的 per-record expected=1 直接提交 Android，真实拒绝 `record.revisionConflict`、exit1，stack CareBook.apply:104/CareJournal.append:46；stderr SHA256 **cb364123c6f706c58c45098b631e82813fa1869c1634ab190456abf72c878682**。这是**预期失败负控**，不是宣称修了生产问题。正常脚本使用实际 Android journal-wide CAS + parent，重新核对事实有效版本。 |
| 原有 M6 纯回归 | 实际 `CareContractTest` 13、`CareJournalTest` 4、`FollowWorkspaceTest` 3，JUnit20/20。最终 check.sh 整体 exit0、可重复、仅独占临时编译产物。 |

## 不得跨过的三处承接差异

1. **版本维度不能混用（P0）**。桌面 `medication.rs::validate` 对每个 record 的 version 由该记录操作累积（create 0→1, correct expected=当前该record）, `save_medication` operation 去重。手机 `CareBook.apply` 的 expected 是整个 CareBook 的 record-event 数（跨用药、计划、复查等），另要求 parent==该record上次 operation；CareJournal settings/receipt 还另有 generation 与 receipt expected，不使业务 record counter 增长。**不得把这两个 expected、reminder generation、来源代次或 native lease epoch 直接转换/覆盖**。未来 wire 应保留稳定各端 record/source identity、各端原操作/版本和手机本地 journal CAS，跨端只使用已冻结确切事实版本并在各端交易独立验证；无可靠映射则保持待核。此候选使用纯别名比较投影，只是语义测试，不是生产 ID 映射。
2. **容量差异（P0，未修）**。真实纯 Android CareJournal 接受101个 active DosePlan，实际 ReminderRules 对同一合成日投影101行；桌面 `alerts.rs::Alerts.validate` 明确 `rules.len()>100` 拒，且业务提醒总窗口受28日限制。正式统一准入前必须冻结共享容量与历史/停用规则，100边界成功、101明确受控拒绝或 review、原旧历史/已记录计划/已知回执全保留，不能静默截断、逐出、无声禁用或错当已服药。Native CareStore 还有 MAX_EVENTS=1024 与 16 MiB 的独立约束，不用它替代跨端计划限制。桌面 DST 不存在局部时刻没有调度 occurrence；Android 当前 snapshot 保留 null deadline（既有纯测试语义）但不能 ATTEMPT。UI 可显式解释不存在时刻，不能转换成实际用药或系统通知；真实 Rust调度实测未做。
3. **跨域 link 与来源权威（P0，仍关闭）**。MedicationFact 允许 EPISODE/SYMPTOM/ENCOUNTER/MEDICATION 的 typed 关联，同行 CareStore.facts() 只认当前空间实际 ManualStore 的 MEASUREMENT 版本。因 MedicationFact 本身不允 MEASUREMENT 作为用药外链，当前外部病程/症状/就诊均不可新增；MEDICATION 关系沿 CareBook 自己核验有效头（不得由调用方构造 proof 取代）。历史失效引用保持历史、不可用于新 link。仅 native 真的同成员对象完成并权威查版后另开；固定源由 Slot.A→SELF_MANUAL、Slot.B→CAREGIVER_MANUAL 决定，来源不能由 UI 传入/自报，纯 reducer 不能提供跨端权限。CareStore 真实事务和 MemberGate.scoped 前后拦截仍需原生验收。

## 后续最小宿主接续（M567 合并后再做）

1. 候选只复用真实 CareController.change / CareStore / MemberGate.experiment，保留 m6_care_event，不建另一用药账本、不把提醒确认写成 MedicationFact。先登记 per-record projection 和本地 journal CAS 不混合的双端事实字典；未知/不适须独立保留，不推医学因果。
2. 先真实本机合成 A(B caregiver)/B/A 原生授权 → 有效本机记录与历史回读 → 同人有效用药反应 → 手工修订、作废/恢复 → 无外部权威时 UI 受控不可链接；撤权在事务前零写，事务后仅保留已合法提交而旧 UI 无投递。确认计划、前台单纯回执、实际服药三条独立。既有复查/睡眠/运动和默认禁用门禁回归；原生日志/锁页无药名。
3. 容量/P0 原生测试并独立审议兼容策略；以后加入实测可用的病程/症状/就诊来源再做新 link；非空 HDMB、正式 APK 升级、跨端 07d 及真实授权须独立阶段。库存/批次/家庭共享、后台/平台通知、网络发送/R0/私密均不改不启。当前 06b1 只是纯业务模型审查、尚无实际 UI/成员库/设备真机/跨端入账/备份证据，不能标完成。

## 复跑

从冻结分支根目录使用已存在且通过锁校验的依赖：
```sh
M6_KOTLIN_DEPS=/path/to/verified-jars bash docs/quality/m6-b1-contract/check.sh
```

可选第一个参数为独立 source root；本次云端实跑逐一拉取精确源码 blob 到隔离临时目录，整套验证先核12个文件与10依赖 SHA，再看到预期负控、17个新检查、9个真实TS投影、字节一致、20旧回归。禁止通过改产品代码或跳过锁强行让脚本过；本目录与产品源码没有依赖反向关系。
