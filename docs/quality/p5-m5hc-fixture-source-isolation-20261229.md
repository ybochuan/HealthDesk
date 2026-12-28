# M5HC 合成夹具真实 app/test 来源隔离修复（2026-12-29）

## 一、真实 RED 和判定边界

本独立产品修复候选父为 PR20 精确 `2352bd011de9ce7bcd2713e4cd856ca9ee56db54` / tree `1e0e55f63069f9c9b7c6d61e480bf706502deaf9`（来自原 M567 b34 与 CI 主线 f5 的整合），不是 main 策略修复。当前 PR20 未修改，原 CI 不重跑。正式构建之前需另行审核/合入可信 CI policy 对应新精确 profile。新候选没有实际 Gradle APK、真机、AVD、真实健康数据或实际 SDK 读取测试，均未声明已过。

- [PR20 run3 `52362588866`](https://github.com/ybochuan/HealthDesk/actions/runs/52362588866)，head 2352bd，base `f5d10138c05d48da6768c974a9eb23e71c717dda`，运行 merge `ba2fc9f8d61d47d5219ab7b192baef59ff8b64f6`，计划 m567 八模式。M5HC job `161958187314` 的实际严格 locked `-Pm5Hc=true :app:assembleDebug :app:assembleDebugAndroidTest :app:lintDebug` 5m23s exit0，lint40警告、0 fatal/error；离线任务列表13s exit0（不是第二次离线APK构建）。实际在 `a=inspect_apk(...app...)` 进入原可信 DEX 检查时 `ValueError: unexpected candidate DEX marker: SyntheticHcProvider`，不是测试APK检查或编译失败。此前 app aapt、签名、ZIP/native步骤无反报错，但失败证据未完成全部检查，不能宣称这次 APK 整体通过。
- 真实失败 artifact `18078292870`，独立实际下载13,689B，CRC无错，SHA256 `767b80106f14082d94315e42266298883aa59d358a6fd1fbc73db9ad38b0a270`，内含两原Gradle日志、Lint XML和 `evidence.json`（SHA `44a989dc89651b652e96af4d3bee1b8800370f063e5340f3147a26adadc2e401`），两原命令日志及Lint SHA皆实读匹配；**没有app/test APK文件、签名/DEX完整清单或APK SHA**。完整私有解码 job 日志 SHA256 `a7af3bf16ecbaa6eb77e1b1192ef3bf4af3a5d206739491fc34193450314c7e2`；原RED不可覆盖。本文不将任何其它mode、旧APK或新构建冒充这一失败构件。
- 真实源码旧 `app/build.gradle` `6672f8224cf8a4e9f0b04e46099b92a039fde6ee` 在 HC debug 同时选 `m5Lab/kotlin`。旧 `HcAuthority.kt` `d3dd276557014d28222af8c38e240f64d2c52b8a` 明确声明 `SyntheticHcProvider`（L37）及合成闭环 `HcAuthority.publishSource` 直接 `provider as? SyntheticHcProvider`，`HcLabController`/`PageFeed`/三个合成 Feed 和收集事务函数也在共享路径。因此是**真实夹具源集进入 app 的边界错误**，不是把实际SDK误当marker；不能仅把它列入允许或关闭DEX检查。旧产品 verifier `f20622abc2caab8c2d0dc1febfc39ab81b3a4288` 反而要求 HcAuthority 作为app必要类，未禁止SyntheticHcProvider/Feed/Controller，旧模拟ZIP负控实证可误接受这些描述符（非真实APK，日志 SHA `6bb5f13af5da5ac5fea8e470abfff8e57487eb06d80521cc190fbc5a0854c0de`）。
- 冻结 `b860c3e`、`04839a3`、本run3 merge 的 `build.gradle`、HcAuthority、HcLabController、HcPages、HcEntry、HcPlatform、旧HC verifier 七个Git blob完全相同，故是旧隔离盲点，不是此次引入新真实健康数据功能。历史 [M5 16K合成原实证](https://github.com/ybochuan/HealthDesk/blob/e933502f65ebec8bc7bbac87933fc58e85b4a083/docs/P5-M5-final-16K-SDK-guard-only-green-evidence-20261228.md) 只对应 b860 app `615b07d02764ac61e08b069580b7be5a7777d1d1b78e53b50bf61039d2ae261f` 与04839 test `b295465de26cc9bda3bc0e779a75716afc16bd3e74cafbd72ddd1a26485b90d2`（同签 `383e6028f52b970ba0308c3377861bf816a30cc01b96a093f510a7a2fc6b02f4`）；是真实合成数据的授权/撤权/SDK验收，不是新 run3 APK 或此次隔离无夹具证明。
- 真实 M5HC 的 `HcEntry/HcPlatform` 只调用实际SDK授权、MemberGate与HcFactFence/实际sourceStore管线；现有 `HcLabController`构造另有 `.m5`、API36、合成设备守卫，没有可证的HC UI入口调用它。审查了29个精确候选M5文件、另38个实际改动的其它app Kotlin文件无合成类/collector调用。因此此实证是**构件夹具隔离不足**，不宣称已观察到真实越权、数据伪造或用户健康资料泄漏。

## 二、最小真实源码来源隔离

现有源集没有同时属于 M5 synthetic/readiness app 与 M5HC AndroidTest、又不属于 M5HC app 的目录。只把夹具移到既有 `m5Synthetic` 将让 HC 的原 `m5Test` 四类实际测试缺失；在test另写第二套同名、安全逻辑不同的夹具或删除原测试都不接受。新建一个单一 `m5Fixture/kotlin`，精确只加下面两条（非依赖/lock修改）：

- `if (m5Lab || m5Readiness)` 下 `sourceSets.debug.java.srcDir 'src/m5Fixture/kotlin'`。
- `if (m5Hc)` 下 `sourceSets.androidTest.java.srcDir 'src/m5Fixture/kotlin'`。

新 `app/build.gradle` 精确 Git blob `e1d2fd5cf794fdad53813adb948369a6dc84e172`，原 blob `6672f8224cf8a4e9f0b04e46099b92a039fde6ee`，只+2行，反向删除两行逐字恢复。普通、M4、M6、M7及所有实验互斥、ABI、release关闭策略、包名、Gradle lock/完整verification metadata `437527ed19fadd5661ad0f4e363d32507d924443`、真实HC原AndroidManifest/入口/映射/SDK/owner授权/Room与HcLedger、4原m5Test与6原HC测试源码均原封不动。

五个旧 `m5Lab` 文件沿声明边界拆分（保留其原共享前缀与移动段，原始文件可逐字重组）：

| 新单份夹具源文件 | 原样迁移 | 新 blob |
|---|---|---|
| `m5Fixture/HcFixtureAuthority.kt` | HcPermission/HcSnapshot/HcProvider/SyntheticHcProvider/整个HcAuthority与Request/Permit、CAS及同步fence（包括具体 `provider as? SyntheticHcProvider` 和双校验），真实HC不依赖；不引入新可扩展信任接口 | `807c6ceddb2c22e7a48fca46d282d0dc8f3e98b5` |
| `m5Fixture/HcFixturePages.kt` | 原PageFeed、完整 `collectSource` + lease.commit/具体授权/事务落库顺序，字节保持 | `b4ea56fa5c69c5bb36bc247a35f6278d1963079c` |
| `m5Fixture/HcFixtureWeight.kt` | WeightFeed、syntheticWeightFeed、collectWeight | `900b4d9d7aba3754e24e62768e1075663300188f` |
| `m5Fixture/HcFixtureSleep.kt` | SleepFeed、syntheticSleepFeed、collectSleep | `4baaa76bebb9086f48eed282c0b61b883397fa32` |
| `m5Fixture/HcFixtureSteps.kt` | StepsFeed、syntheticStepsFeed、collectSteps | `63826bc7dece4c532d554c2530cf44115db4604e` |

`HcLabController.kt` 整文件迁到既有 `m5Synthetic`，原 blob `0f7f241cf697497d40c4d517f5d670cc92e6c8b6` 完全不变，原HcLabEntry仍原位置原逻辑。真正共享 `m5Lab/HcAuthority.kt` 仅 HcKind/Availability/Access/Owner/Device/Projection/Window（保留旧文件名供已有纯验证提取HcKind，不再拥有HcAuthority类）；`HcPages.kt` 仅 HcFact/SdkIdentity/Prepared/Progress/Cursor/Rebuild；`HcWeight`/`HcSleep`/`HcSteps` 共享原事实DTO和原分析/窗口/来源语义。不粗暴禁止历史来源标签（例如 shared `fixture.aggregate` 常量保留原模型，真实HcPlatform固定实际来源，合成读写器/生成器已不进HC app）。无复制两套账本、无扩大可达合成授权、无修改真实SDK层。

## 三、可证实新构件必须过的门禁

产品已有 `p0/verify_m567_hc_apk.py` 继续真实 `aapt` 从准确app读取原5项只读权限、package/SDK；新增必传 `--test-apk`，保持测试权限 allowlist、runner/target及两件APK前后字节哈希。单独读取标准 DEX class_defs，**引用字符串不算类定义**：

- HC app 必有真实定义 HcPlatform/HcKind/HcOwner/HcProjection/HcLedger/HcWeight/HcSleep/HcSteps 和 Health Connect SDK；禁止所有具体合成 authority/provider/permission/snapshot/permit与生成嵌套类引用、PageFeed/WeightFeed/SleepFeed/StepsFeed、新旧具体 fixture top-level facade、HcLabController/HcScenario/HcLabEntryKt、唯一 `syntheticWeightFeed`/`syntheticSleepFeed`/`syntheticStepsFeed`，保留原其它候选禁项。禁止 `collectSource` 的确切新旧文件facade而非全APK裸通用方法名字串。
- HC AndroidTest 必有合成五源具体 class_defs 及四原 HcAuthorityTest/HcWeightTest/HcSleepTest/HcStepsTest，以及原6个真实HC测试类；共享 app model 可被引用、不能重复定义；合成UI/Controller不得进入HC test。测试仅为实验，真实业务默认无真实健康许可。
- 原普通/M4/M5 synthetic/readiness/M6/M7 APK guard 不改；在可信 policy 更新后 M5 synthetic/readiness 仍要求原合成 class/测试正向；所有非HC mode 不出现实际SDK，普通/日用默认隔离。新profile只能在已独立审查的 main policy 生效后承接，不能以PR20自己修改信任判定或降级旧profile绕过原红灯。正当顺序是新可信 base policy（旧M14主线两mode仍应可验证）通过并获批合入，再正常同步PR20至新base与本产品修复，实际八mode+合同+aggregate下一轮同一源构件成功；不重跑旧2352失败SHA，不为单class移出而删四旧测试。

## 四、当前已实际验证（无新的构建或设备声明）

| 项目 | 实证 |
|---|---|
| 文件边界 | 29份相关实际M5源逐Git blob与 head/merge一致，另38份实际其它改动app Kotlin扫描没有夹具引用。每个移动主体逐字等于原源；源拆分/重组摘要 SHA `8f5cbfda944c287ce5095e84c69b6cae39f80a7236adef6f0963d8f9c09db771`；17代码路径候选变更hash清单 SHA `555124672ce9c10462937a934f88ba0f5019e676485874696ad720d20896bb09`。 |
| 静态新来源边界 | 新4/4通过；同一新测试针对原精确源失败18 subtest + 1缺失fixture错误，日志分别 `d68dd2c8f7eb510ac24323197251530ac1647185eb43100fe8c3c42de92114d3`、`6bd4245738416c13dacc96ddad5e955647946584037258db9f76d66386659d45`；无实际设备行为宣称。 |
| APK verifier纯负控 | 实际7/7通过（含原权限/原错误包/旧文本不绑定/原OID隔离、多个类定义/仅引用、旧测试漏项、目标/权限拒绝），日志 `b7ede9ebe42393105c9d72d5193eaeb00be8663649f306d08d6ebecdc1bcff3d`。新解析器对已下载PR21 run2旧ordinary/M4四真实 APK只读解析真实 DEX class_defs（12499/2472、12599/2477），MainActivity和StorageTest确实定义，日志 `8225c96fa174ecfe86816580cb0b330cddf49db9dc05a4cadde73e38b83a570a`。此不是本HC新APK。 |
| Kotlin/术语/原模型 | 15个原锁定公开JVM/AndroidX AAR/固定AOSP API36类型jar实际SHA匹配，依赖证据 SHA `031d99a0e7a3e720987b8ec8dd54d18da8e7c825ac353c3619086a8dac6217f9`。JDK21 target17、Kotlin2.0.21，依原`check_current_sdk_projection.py`真实 19/19 JUnit；SQLite probes 5/5+12/12；不含任何fixture的shared+HC真实SDK源针对原精确公有类型jar编译PASS。另将相同新单fixture五文件与原非运行时shell/合成authority 11原JUnit实际编译/11/11，原Room/Member shell只作类型声明，不是Android、SQLCipher运行、或实际数据源。最终重连后执行exit0真实日志 SHA `97e0a88aca18a4828910ea25ff42ac1aca7a0d871553b6c6d336c1beefd5e1f3`。保留首次类型runner旧shell漏`measurementDecimal`的真实RED（19+17已经绿；SHA `c3b96994ac983f5bf5a431b6b201b69c85725a76d8127c24eb93716482710607`），仅从原DailyWeight.kt精确提取现有顶层声明修复shell，不改生产或失败判据；期间云机断线一次无可用执行输出，不作为绿，重连并确认原文件/锁依赖保存后再执行取得上述完整结果。 |

原文件内容经实际Git SHA检查，未编译新Gradle APK，未运行原3个SQLCipher原生ledger测试（历史19项实际模拟器只绑定历史构件）、未运行真实Health Connect系统授权或4K/16K新候选、无真机和真实资料。实际JNI/ELF/签名/ZIP、真实AndroidTest class_defs及正常UI/资料撤权、M8发布仍须在独立后续门禁中验证。静态合成、JVM和类型编译不是实际新APK或 Android数据访问成功。

复核入口：`python3 -B -m unittest discover -s p0 -p test_hc_fixture_isolation_source.py -v`、`python3 -B -m unittest discover -s p0 -p test_apk_candidate_permissions.py -v`、原 `p0/hc05e/check_current_sdk_projection.py` 用其已冻结参数（包含固定AOSP API36及原Gradle锁15公开类型件）从独立目录执行。实际新APK后必须用 `python -B p0/verify_m567_hc_apk.py --aapt <正品SDK工具> --apk <新app> --test-apk <同构建新AndroidTest>`。真正CI还须可信base已审查更新与完整八mode，不单用本产品脚本替代它。
