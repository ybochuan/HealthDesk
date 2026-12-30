# M6 普通域联合验机准备

候选 `candidate/m6-ordinary-native`，冻结父 `73ab12170a05726531eb3572b20aec8b077dde5b`，Android tree `75f2bd7c366ecf2e91d64a82c09ffc418b43467a`。仅文档、清单和脱机检查。**两种页大小原生均未跑，APK、签名、仪器发现数均未验。** 本目录只给以后已授权的独立合成环境使用。

## 先对版本与环境

在仓库根执行以下检查。使用完整 Git 历史与干净检出，日志写仓库外。Python 不用 -O，以保留旧围栏断言。

```bash
J=docs/quality/m6-ordinary-native
bash "$J/tools.sh"
bash "$J/verify.sh"
```

- [changes.tsv](changes.tsv) 逐批给出父、候选、路径、修改前后和最终 Git blob。新增文件旧值全零。九批 252 次路径变化，合并去重 210 个路径，其中 Android 74 个。最后 10 项是 C4 纯合同，Android 树完全相同。共享文件按 frozen_blob 核对，禁止混拼中间版本。
- [pins.tsv](pins.tsv) 补列实际 M6 源、默认 noM6、构建锁和关键共用文件等 141 项。[methods.tsv](methods.tsv) 是 src/m6Test 的 16 类 30 个 @Test，含行号、blob 和完整 selector。普通 9、共用 1、另行前台 1、排除 19。常规 src/androidTest 还会同时编入，不能据 30 推定整个 APK 的测试总数。
- [tools.txt](tools.txt) 对应 tools.sh exit 0，仅探测成功。云端只有 Java 21 运行时，未找到 javac 或 JDK 17、Android 36 android.jar、Build Tools 36.0.0、adb、Gradle 8.11.1 分发和模块缓存。仓库有 Wrapper、锁和校验元数据。未调用 Gradle，未下载。宿主 Kotlin jar 不能补齐 Android 工具链。
- [verify.txt](verify.txt) 对应 verify.sh exit 0。清单重算一致，解析器合成输入 5/5、旧九组 fence.py 各 exit 0、p0/test_android_ci_gate.py 34/34。旧 C4 批量围栏只接受原目录，另在父提交干净副本运行 `python -B docs/quality/06c4-batch-local/fence.py` exit 0。初次本地 clone 硬链接跨盘 exit 128，改用 `git clone --local --no-hardlinks --no-checkout . "$tmpdir/review"` 后 checkout --detach 冻结父成功。未应用 batch.patch。未重跑业务 JVM、TS 或真实 Android。

## 仅离线编译的最短路径

仅当本机已有锁定分发、JDK 17、SDK 和完整缓存，且机器已断网或明确禁止出网时运行。Wrapper 在 Gradle 处理 --offline 之前可能自行下载，缺分发就停止。仓库 gradlew 为 100644，用 sh 调用。以下为待执行命令，未验证任务图。

```bash
(cd mobile/android && sh gradlew --offline --no-daemon --dependency-verification=strict \
  -Pandroid.builder.sdkDownload=false -Porg.gradle.java.installations.auto-download=false \
  -Pm6Lab=true :m6CareLab:test :app:compileDebugKotlin :app:compileDebugJavaWithJavac \
  :app:compileDebugAndroidTestKotlin :app:compileDebugAndroidTestJavaWithJavac)
```

settings.gradle:8 中 m6CareLab=true 只包含模块。app/build.gradle:10–36,76–106,115–117 中 m6Lab=true 选中互斥 Debug，release 禁用，输出 app/build/m6Lab。AGP 8.9.2、Kotlin 2.0.21、compile/min/target 36，arm64-v8a 与 x86_64。debug 合入 src/m6Lab/kotlin、res 和 :m6CareLab，androidTest 增加 src/m6Test/kotlin。关闭时 main 选 src/noM6，NoMeasurements 空实现。没有 M6 flavor。不得混入其他实验或常规包。检查任务实际执行和 XML，跳过、NO-SOURCE、缓存及未运行须分列。

## 每个 API 36 页大小各一次

| 独立记录 | 4096 | 16384 |
|---|---|---|
| 已批准隔离合成目标、AVD 名、SDK、ABI、真实 PAGE_SIZE、系统版本 | 待验 | 待验 |
| 候选 SHA、app/test APK SHA-256、签名和证书一致性、目标包及 runner、原生库对齐 | 待验 | 待验 |
| 普通 9 + Care 1，逐方法状态、原始输出和 adb exit | 未跑 | 未跑 |
| A/B/A、撤权、重开、非空拒绝、无跨域和草稿泄漏 | 未跑 | 未跑 |
| 另行复查前台，运行标记和独立证据 | 未跑 | 未跑，先核脚本目标限制 |

仅在已获准且已准备好的专用合成安装执行。先核同一构建的两包和目标，不借用旧签名或旧页大小结论。不得在用户设备或存有档案的实例上执行。以下命令不含建包、启动、安装、清库、授权、解锁或连接其他目标的步骤。S 是已核名合成 emulator 序号，ADB 是本地 adb 路径。先人工核对预检输出，缺项、串包、非模拟器、页大小不符均停止。

```bash
"$ADB" -s "$S" emu avd name
"$ADB" -s "$S" shell getprop ro.kernel.qemu
"$ADB" -s "$S" shell getprop ro.build.version.sdk
"$ADB" -s "$S" shell getprop ro.product.cpu.abi
"$ADB" -s "$S" shell getconf PAGE_SIZE
"$ADB" -s "$S" shell pm list instrumentation org.healthdesk.preview.m6
```

应为 qemu=1、SDK=36、该轮 4096 或 16384。预期 runner 为 org.healthdesk.preview.m6.test/androidx.test.runner.AndroidJUnitRunner，target 为 org.healthdesk.preview.m6，测试类包名仍是 org.healthdesk.preview。确认新鲜系统认证，保留原超时。LOG 是仓库外本轮唯一新文件。仅在以上核对通过后，使用 Bash 单独执行下段。

```bash
(
  set -euC
  : "${S:?}" "${ADB:?}" "${LOG:?}"
  J=docs/quality/m6-ordinary-native
  python -B "$J/audit.py"
  methods=$(python -B "$J/results.py")
  test -n "$methods"
  "$ADB" -s "$S" shell am instrument -w -r -e class "$methods" \
    org.healthdesk.preview.m6.test/androidx.test.runner.AndroidJUnitRunner >"$LOG" 2>&1
  python -B "$J/results.py" "$LOG"
)
```

记录子 shell 退出码。adb 非零立即停，保留原始失败。解析器按原始文本严格核对 10 个方法各有一次 1→0 状态、numtests、JUnit 总数及最终 -1。拒绝缺失、额外、重复、忽略或崩溃。解析器只用自造状态文本单测，实际 runner 输出格式若不同必须人工审查，不能凭末行 OK 放行。它不验证安装身份、页大小、授权或日志来源。禁止以整个包或旧 verify_m6_sleep_native.py 的 notClass 代跑，旧排除表未列 M6FollowForegroundTest。

## 10 个方法的判定表

各条均从 org.healthdesk.preview 包选择。前 9 项使用 MemberStore.attach 加随机 ID 和密钥、合成数据及 @After 自有文件清理，绕开真实成员选择流程。第 10 项旧夹具未见相同清理，仅可在一次性环境运行，不能清理其他成员。回调第二次拒绝只覆盖代码路径，不能证明系统撤权。

| 域 | 类与方法 | 必核断言 |
|---|---|---|
| B1 | M6MedicationNativeTest#planLimitAndManualReceiptSurviveReopen | 100 项后拒第 101 项计划，晚锁后仍 100，手录回执幂等、冲突，重开 101 事件且提醒关闭。仅 A，跨成员另验 |
| C1 | M6CycleNativeTest#ordinaryMemberReopenRollbackAndIsolation | 开放周期、补结束、作废恢复共 4 版，跨成员拒绝，原始日期不变 |
| C2a | M6OralNativeTest#ordinaryOralRowsRollbackAndReopenInTheirOwnSpace | 秒数 null→0，四版、来源、拒错成员 |
| C2b-A | M6OralNativeTest#standaloneClinicalAndCareShareOneHistory | 同一条护理→牙位→review→作废恢复，五版，无牙位档案拒绝，不写就诊 |
| C4 | M6LifeNativeTest#memberLocalHistoryAndLateLockRollback | 首写和后续回滚，0.000000→未知，停用保留 4 事件、默认隐藏。无批量 |
| C3a | M6MealNativeTest#templateAndMealRollbackIsolationAndNoWaterWrite | 模板固定 v1，旧版拒新餐，原量 0.00，六事件，生活指标无写入 |
| D1a | M6EpisodeNativeTest#episodeRollbackIsolationAndArchiveReplay | DST 重叠偏移、缩短冲突，归档隐藏，重开恢复原症状 |
| D0 | M6ReportNativeTest#sessionOnlyNoPersistenceOrCrossMemberReview | 晚锁不发布，确认、重复拒绝、作废，A/B 隔离，重开文档 ID 更新且无历史 |
| D1b-A | M6EncounterNativeTest#encounterIsolationAndIndependentFollow | 就诊四版，原文保留，独立 FollowPlan 无 link/completion，病程无写入 |
| 共用 | M6CareNativeTest#memberJournalReopenIsolationRollbackAndOriginalOperation | 首次 DDL 与写入同回滚，修订回滚，A/B 来源、旧操作和重开两版 |

## 共用手验与兼容阻塞

1. 只在普通合成记录页进入。MeasurementUi.kt:207 的入口条件为 date==null。A 对每域录入一条可区分的合成标记，取消一次未保存草稿。锁定切换到 B，以独立授权确认看不到 A，再写 B 标记。回到 A 核对原值、版本、无 B 标记或残留草稿。D0 每次关闭成员后预期新样例。全程不进入 06f，不查私密表或文件，不将普通记录发布到共享日历、通知、库存、媒体或网络。
2. 单独在授权隔离环境核 MemberGate.experiment(epoch) 的 foreground、deviceReady、authority.active 和 lease.commit。每种写入在提交前撤权，核对无新增行、无迟到成功、无跨成员 UI。区分已提交后锁定与提交前撤权，重开看历史，不能仅凭 UI 消失判回滚。无法稳定控制时序时记录未验。另做进程重开，attach(create=false) 只证明同一测试关闭再打开的预期。
3. MemberDatabase.java 为 Room v6，MemberStore.kt:270 使用 TRUNCATE、SQLCipher cipher_version 和成员校验。下表均在首次写入创建实验表，单条上限为编码字节。MemberStore.kt:95 verifyEmptyScope 按表名白名单拒绝实验表，**即使所有事实作废或表为空仍拒绝**，另查原有 occupancy。debug/Snapshot.kt:51 在创建前调用，预期 restore.schemaUnsupported。夹具直接测 guard，未验完整备份或恢复。LocalTransfer 仅空快照。不得以清表、跳过检查或旧包覆盖验证。非空恢复、M8 迁移及回退保全另验。
4. 复查旧前台仅 M6FollowForegroundTest#authenticatedFollowPlanRetainsHistoryWithoutRecordingAResult。需要英文合成 A、m6FollowForeground=yes、每次新 32 位小写十六进制 m6FollowRun、真实系统认证、主机 marker 及本轮 proof。仅符合既有专用环境时使用 `python p0/verify_m6_foreground.py --adb "$ADB" --serial "$S" --follow`。它复用 verify_m6_06e.py 的既有合成凭据前置和 verify_m4_foreground.py 的 HealthDesk_API36_M4 名称限制。其他 AVD 尤其 16KB 若不匹配则阻塞，不能更名绕过。缺标记可能 assume 跳过。其余新增面板没有对应独立 Compose 仪器方法。

| 表 | 编解码 v1 | 字节 |
|---|---|---:|
| m6_care_event | CareJournalCodec，B1 与独立复查，另限 1024 事件及 16 MiB | 262144 |
| m6_cycle_event | CycleEvent | 16384 |
| m6_oral_event | OralEvent | 16384 |
| m6_life_event | LifeCodec | 8192 |
| m6_meals_event | MealCodec | 49152 |
| m6_episodes_event | EpisodeCodec | 8192 |
| m6_encounters_event | EncounterCodec | 65536 |

- C2b-A 与 C2a 共表。OralEvent.kt:46 按 key 查唯一枚举，063291c0 的旧集合不含 profile、symptom、cleaning、checkup、treatment、review。任一新 key 写入后旧版可能整本加载失败。v1 未变不保证旧读，禁止降级覆盖。review 为原文照录。
- C4 仍是全域 expected、单 reading。批量格式、旧版拒写、容量和非空回退尚未批准，C3b 仍关。
- D0 ReportSession.current 仅随打开成员存活，授权检查后发布，无报告表或原件。D1b-A 复用 FollowPanel。CareStore.facts 目前对外部引用仅解析同成员最新有效测量修订。病程、报告、就诊及用药跨域权威未建立，D1b-B 与报告完成复查保持关闭。
