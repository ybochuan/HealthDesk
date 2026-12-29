# H9-A 单体重 ADD 原生只读验收准备 · test APK overlay

冻结产品基线 f50aacf25121cc007ac95fa923b6a50aa2444809（V2.1 e5eac8c071facbe85e1a98a7d0f0c65a64e65a7e）；沿用 H9 独立证据 6f4a0a2306521e2f672ab6f0882a88e61808dc32 的 24/24 SQLite 原行准备，不重算旧分母。现有 H9-A V01–V05 仍 NOT_RUN；这批是测试 APK overlay 源码及严格 staging preflight，不是实际验收完成或新功能代码。

## 本次真实完成

- 直接锁定 25 个源文件 Git blob，包含 Room v6 entity/DAO、原生 WeightRepository/DailyWeight/MemberStore/MemberGate/Outbox、实际 LeaseArbiter、现有 WeightTest/OutboxTest/M1M2IntegrationTest、原 Gradle 配置/依赖锁；全部字节与 GitHub 固定源确认一致。
- 8 个原生 JUnit 方法已编写，准备进入现有普通 Debug androidTest（没有新增 sourceSet、依赖、产品 DAO、IPC 或 schema）。不使用反射、第二生产仓、设备或真实数据。并未编译或执行这些方法。
- 本机 Python 3 preflight 9/9，覆盖真源哈希、改/缺/链接拒绝、方法清单、非固定基线、非 detached、有未提交/未跟踪修改拒绝、隔离暂存只添加一个 androidTest 的实证。暂存机械测试在本地合成 git checkout，仅对 BASE 常量替换为其合成 commit，25 个原源哈希检查照常生效；不是在真实产品 checkout 运行完整构建。见 evidence.txt。
- 本云机 javac/Kotlin compiler/Gradle/SDK36/KVM 不可用；Java 运行时 21 不是冻结开发 JDK17。实际 APK、原生编译、真实 SQLCipher/Room 和 4KB/16KB 当前均 **0/8**，不能冒充通过。早期的 24/24 不加入此分母。

## 方法及风险覆盖

| 原向量 | 方法（待实跑） | 验证意图 |
|---|---|---|
| V01 | fullSingleAddOriginalRowAndDistinctIdentity | 用实际 MemberStore.attach 新建合成库、WeightRepository 写单 ADD，关闭生产类句柄后用原 native Room + PreservingHelper 打开同一合成库，真实 DAO record/revision/history/operation 一致取原记录、修订、operation UUID、原命令 digest、source/space、原值、单位/scale、minute/zone/offset 和 savedAt；不声称这些是 OD1 wire 或跨恢复稳定 origin |
| V02 | localValidButOutsideCommonDomainNeverBecomesWitness | native 支持的前导零/零/超过 1000kg 原值仍留本机，无只读候选；实际共同域语义不得凭 test helper 的局部判断确认 |
| V03 | wrongMemberDelegateAndStaleLeaseNoWitness | synthetic Scope A/B/错 space，实际 LeaseArbiter 的过期/撤权/失焦及迟到结果遮断；不是 MemberGate 真机认证或实际用户授权 |
| V04 | minutePrecisionAndExplicitDstFoldRemainDistinct; unprovedZoneAndOverflowingUtcYearStayLocal | native WeightFields 对 fold 无显式偏移/gap 拒绝，明确 fold 两种偏移间隔 60 分钟，原分钟不伪称实测秒；UTC year=0/非已证明 IANA zone 留本地 |
| V05 | correctionAndPendingDraftNeverFlatten | 纠正、作废-恢复及编辑中的 draft 排除，保原 history 数量，不扁平化 |
| V05/06 | cancelledLegacyRowIsNotNewSyncPermission; unknownAndPendingLegacyRowsRequireOriginalReview | 用现有旧 Outbox 本机方法构造合成 CANCELLED、PENDING、UNKNOWN（不读取或发送 task.bytes，无 socket/网络、无真实收据）；CANCELLED 时真实 blocked=false 仍保持排除，原 old row 不被改写，不创新身份/发送 |

原 DAO 的真实查询放在同一个 Room read-observation 事务；两个仅 test APK 的 EXISTS 查询检查同成员编辑和旧同记录 outbox 历史。向量只在随机 h9-proof- 根合成测试中用已知 key 访问，测试退出清理自己的临时根，不打开现有成员或真实档案。候选 witness DTO 只是内部测试观察；真实原 digest 输入是命令+draft 等，不可当作原字节/原事实摘要。禁止把合成 owner/space 当作生产或跨恢复身份。

**重要门禁**：这里直接调用 MemberStore.attach 仅用于合成 fixture，因此没有真正系统凭据与 MemberGate 前台 owner/epoch 证明。合成 LeaseArbiter 仅帮助检验测试观察的前后护栏。本轮不能覆盖 F1 中真正 MemberGate 端到端 lease、原完整授权、非空归档/T08、来源 lineage、双端实际一致事务和真实回执；仍需按 V2.1 明确批准和实测。零源事实可伪造、零授权提升、零正式生产接线。

## 在后续获批的隔离环境复跑

先准备**独立干净、detached HEAD 正好为 f50aacf…** 的主线候选 checkout，不要对用户日用 checkout 或正在开发的分支运行。将本目录置于该 checkout 外。preflight 自动拒绝普通分支、改动、已占用目标、不符源码等，只添加一个未跟踪 androidTest 源文件。

    python3 preflight.py --snapshot /path/to/source-snapshot
    python3 test_preflight.py --snapshot /path/to/source-snapshot
    python3 preflight.py --stage /path/to/detached-synthetic-checkout

在 staged checkout/mobile/android 用冻结 Gradle wrapper 8.11.1 / JDK17 / API36.0 build tools 36.0.0，按原严格依赖锁、验证元数据和日用隔离要求复验（无实验属性）：

    ./gradlew --offline --dependency-verification strict :app:assembleDebug :app:assembleDebugAndroidTest

APK SHA256、签名、DEX（必须仅 test APK 含 H9NativeReadProofTest）、依赖锁、源码状态核对；Windows 用对应 gradlew.bat。不以编译替代 native。只有隔离 AVD/物理环境被明确批准、实际 device serial/SDK36/页面 4096/16384 与 16K 非兼容模式确认、无真实用户数据后，运行该测试类的原生 8 方法；每种页大小独立保存方法数、失败、命令退出码、APK 哈希和真实主机环境。此处没有执行、没有将任何 APK 安装到用户设备，更没有发起实际连接或读取健康源。后续另安排 MemberGate UI / T08 / H9-B/C/D 收据测试，不能据本源行测试宣称 OD1 以双端完成。预检和脚本不触发 CI、不修改 main。
