# HealthDesk M6 F1 · 06b1 现有 CareStore 原生承接候选（仅测试）

2026-12-29｜产品冻结 `cae76e58754a0efd96514ecf2ce5a293b0126c17`：PR20已合；既有run5 11/11仅覆盖已合构件，不是本次新增测试成绩。后续main f50aacf仅PROGRESS追加文档，**独立候选以cae为父**。统一总纲 dbf92bee、普通七域234b591、F0 B1 e8da/4b06f9c等历史证据不改。本轮F1承接准备仍受T08与真实宿主门禁限制。

## 已落地范围

- **只新增真实test-only路径** `mobile/android/app/src/m6Test/kotlin/org/healthdesk/preview/` 的 B1ReadOnlyTypes.kt、B1ReadOnlyWorkspace.kt、M6B1NativeCandidateTest.kt（3个计划原生仪器用例）；其他复跑、锁和签名类型检查均在本docs目录。现有 app/build.gradle e1d2fd5 明确 `-Pm6Lab=true` 才加入m6Lab debug、m6Test androidTest，普通main走noM6，实验release禁用。未改app/contract/m6CareLab生产源、Room v6/DDL/依赖/权限/普通UI、通知、药柜、外链或出站；不开新production入口、不主线/PR/CI。
- 冻结当前精确20源blob（source-lock）：CareStore e5eb42f（CareController同文件）、MemberGate 9d0b71、MemberStore 1c0ea3c、MemberDatabase.java b1a47cc(version6)、CareTasks/CareBook d9ac92a、CareJournal/Codec 92a3784、LeaseArbiter 3a45f8d、真实M6CareNativeTest 2401d26等。现有CareStore复用本地成员Room/SQLCipher及opt-in m6_care_event机制，读不建立表；source由真实Slot派生SELF_MANUAL/CAREGIVER_MANUAL（操作来源，不是临床确认）。本次没有新的DDL、schema或真实数据迁移。
- 测试专用B1ReadOnlyWorkspace只读现有CareJournal，按原记录ID找真实历史和head，分开MedicationFact.MEDICATION、REACTION、DosePlan；保存原CareVersion、原操作ID/source、文本剂量/备注/日期/offset等。反应无剂量/依从性；仅当前未void的真实药物事实显式UNKNOWN/YES/NO为对应计数，计划启用/当日应办/任何receipt都不成为已服药。原本机CareMoment已是typed Instant，不宣称可保存所有外源UTC词法；OD1原始来源另核。
- **100/101仅桌面候选兼容性**：真实桌面Alerts.rules.len≤100（停用也计）。现有手机CareBook能保存101个当前DosePlan定义；投影按非void当前定义、启用、当天计划、归档分别计数；100合适、101显式REVIEW_REQUIRED，不改变已有手机允许行为、不截断/删历史/自动禁用、无通知/药柜/出站。void/restore只改可见状态，历史保留。
- 实际CareStore.facts只能核已有Measurement作为复查证明；当前MedicationFact的外链EPISODE/SYMPTOM/ENCOUNTER无native权威，尝试解析应拒。候选遇未证外链历史整视图拒绝，不strip后冒充完整。既有同成员MEDICATION→REACTION内部原链接由CareBook核当前头；实际药物void后旧反应关联可按原引用保留（不删除/修复/续权），原反应独立事实仍在但展示关联“暂不可用”；新增指向void目标拒，原药物恢复后按原ID查看，不按名称重绑。本轮未批准真实外链。
- **精确计数订正** [COUNT-SEMANTICS.md](COUNT-SEMANTICS.md)：Android `CareEdit.expected` 是 **CareBook.revisions.size（全业务CareValue版本）**，不是 CareJournal.events.size（Record+Settings+Receipt）、单记录history、generation或提醒receipt CAS；原record head operation独立。真实OFF配置独立事件：careRev=1/allEvents=2/generation=3，以2作CareEdit.expected实际拒、以1通过。此前F0“全journal expected”文档原样保留，此处追加澄清，不静默修改。桌面仍per-record source/target版本另映射、未来同步待验。

## 只读UI/最小接口承接草图（不是实际UI、Compose或IPC）

```
┌  用药与反应         仅本机 · 当前已验证成员 ┐
│ 用药事实 [1]    不适反应 [1]    用药计划 [101] │
│ FACT 原名称、原剂量、原记录时间/来源、显式未知   │
│      原历史 / 暂不可用关联（不显示他人标签）    │
│ REACTION 原描述与原来源、可核药物关联 → 仅查看  │
│ PLAN 当前定义101（含停用）/桌面容量100：待核    │
│      已启用50 · 当日计划50 · 归档历史保留       │
│ 不将计划/提醒显示为已服，不出现实际系统通知      │
└ 无权限/失焦/换成员：清空视图，不缓存迟到响应 ┘
```

数字/数据仅合成例。未来审批后的最小读取形态沿现有CareController.view(deliver)/MemberGate.experiment(epoch)：native worker用**当前**OpenMember.spaceId读取CareStore，再映射只读投影；交付前仍走既有native foreground/deviceReady/epoch检查，不由renderer自报member、事实或授权。不另开写入口，未来明确授权的UI只用现有CareController.change、lease.commit和CareStore transaction，先以真实当前CareBook大小及record原head operation重新核，不从source展示版本造CAS。本轮不加UI连线/写按钮或权限，通知/OD1/生产发送不启用。

## 新原生test source（3个预备仪器用例，均未跑）

| 用例 | 预计真正覆盖的既有Android路径（未验） |
|---|---|
| existingCareStoreFactsPlansAndRevisionCountsReopen | 原有MemberStore.attach随机新合成A空间及实际CareStore/Room SQLCipher；药物、反应、计划分离，OFF配置/计数、同op幂等、错expected/parent、撤权后事务rollback、内部关系/void/restore、关闭重开原值；现有verifyEmptyScope非空拒界。 |
| plan100And101NeverTruncateOrBecomeDoseFacts | 合成A库保存100（含停用）+1，候选待核不截断/误标已服，作废与恢复历史；只读不写、关闭重开保留101/103记录事件，通知OFF。 |
| actualStoreAndLeaseArbiterIsolationExternalProofRefusal | 合成独立A/B加密空间＋实际LeaseArbiter ordering，旧ticket、A/B/A、错space、new epoch、未证外链/错member拒，A自身/B介护来源、未授权read不交付。**不是实际 Android MemberGate/凭据/前台交付测试**。 |

测试类只生成自己随机UUID空间与32字节随机key，关闭后只清理具体合成文件名及已知WAL/SHM/journal边文件，不扫/删真实成员文件。未执行这些用例，无新数据库实际创建。成功合成操作将触达既有CareStore懒建表路径，不新增schema。现有verifyEmptyScope仍排除含m6_care_event的非空库，候选断言该拒绝，不承诺T08。

## 实际云端实证与边界

- 云端重启后重新取当前Gradle完全锁定的10个官方Kotlin/JUnit JAR，各SHA256核实际cae完整verification metadata（437527e），无新版本/业务依赖。20实际源blob与20/20静态接口/围栏检查核对。
- **真实JVM新70/70**：实际CareTasks/CareJournal/Codec/CareReminders/FollowWorkspace/LeaseArbiter原源码编译；固定拒绝RED70中32失败 exit1（stderr SHA256 `1665d39b7374384fc8c9037c60dd14af06b23db56637026e8a9aa1e3a91b9b99`），实现后GREEN70/70 exit0（stdout SHA256 `01d0c5a8b0fc99c01df49ba440c9ed063ab7a86d4b964519287e50895abca87d`）。测试真实业务CAS、codec/历史、计划/反应/100+101/缺失关系、实际LeaseArbiter A/B/A及撤权顺序；后者只是纯权限排序原语，非真OS。原cae CareContractTest/CareJournalTest/FollowWorkspaceTest **20/20**回归单列历史，不重复计入新原生或用户验收。
- 3条instrumentation源测试以真实Care模型+真实JUnit、锁定app接口及完全不可执行签名声明完成 **Kotlin源类型检查一次**，jar class存在。声明仅本docs独立编译，不进入app/Android测试包、不运行其JUnit、不发布二进制。静态20/20和这一类型检查**不是实际Android Gradle compile/APK/SQLCipher/原生权限通过**。
- 云端无Android SDK36/adb/AVD，**本轮新3原生测试未跑（0/3），真实Android Gradle构建未做**；不套主线run5或旧M6结果。真实MemberGate正常系统认证/4KB/16KB noncompat、窗口失焦/撤权、真实原生保存与T08非空保全待验，功能目前不进普通用户版。
- 回放：`bash check.sh <cae-product-source-root> [candidate-m6Test-dir]`，M6_KOTLIN_DEPS 指已SHA核的锁定JAR；jar-sources.tsv记录官方Maven入口，runner使用已下载文件、无网络。固定RED/GREEN、旧JUnit统计、静态签名、非执行仪器type-check均实际重复执行。日志见evidence。

## 下一门禁（待批准，不启动）

1. 保持独立m6Lab候选，不改主线/日用；待真实非空T08及root审批，实际Android API36专用4KB与16KB AVD统一冻结app/test APK：`./gradlew -Pm6Lab=true --offline --dependency-verification=strict :app:assembleDebug :app:assembleDebugAndroidTest`（只计划，未在云运行），严格依赖、真实aapt、签名、pageSize/noCompat；实际targeted M6B1NativeCandidateTest 3/3与旧全组合回归，以构件hash封存，不接实体/原成员数据库。
2. 再真实普通系统credential+当前MemberGate/CareController只读交付，A/B/A、锁屏/后台、迟到结果与实际事务rollback（不注入虚假前台/OS许可），原生原值保存/归档与非空加密备份恢复/旧版拒写之后才继续本机真实产品UI。无通知、自动确认、药柜/远端外链/OD1，capacity仅候选核查。
3. M5/M6/M7合主线不自动解除各真实边界。与桌面每记录CAS/源版本/真实关系、明确方向另走既定统一规范，本轮不改D6/R0/M4/M7或生产业务库。

**F1 B1目前为已有业务宿主的test-only承接候选；真实SQLCipher仪器3条、app/Gradle/UI及T08均未验，生产仍关闭。**
