# P5 M5–M7 顺序整合候选：实际纯合同与双父验收证据（2026-12-29）

## 精确对象、范围与安全边界

候选源码 `a5e5df7c5fa2a2dc0cf866a10722c80744fa2e09`（tree `9f3094a62a53dbb4941486350107f9cc3afcf159`），远端独立预备分支 `integration/p5-m567-after-m14-20261229`。准确双父：

- 先合 M1–M4 的 PR #19 预期源码 `3a028883af3fdcb542fd90e47a155d7b21e8b132`；
- 最终 M5–M7 真实合成源 `04839a3816beec38eb2b6aa1155c7b641fc55c7a`（产品 80098c9、b860c3e；相对这两源的17/10份差异全属测试、夹具或文档）。

共同祖先 `61d85c9e00d6d6ca2195e1b7c4d89f40ac4df446`。GitHub 实际 compare 双方向均 ahead/behind0：相对于第一父205文件，恰冻结 M567侧原205（41份P5文档、132份Android路径、30份p0、两历史台账）；相对第二父38文件，恰D6/第一批侧原38。两侧重叠仅 AGENTS/PROGRESS 且相对共同祖先仅有插入，两个完整历史逐行都是合并文本子序列。直接读取冻结侧203/203、第一父独有36/36文件的完整Git blob SHA逐一一致，两份合并文档2/2回读一致；合计241项原路径及重叠记录，零缺、零新增业务路径。原compare对 p0/hc05e/check.py 的行数呈现有漂移，但实读精确Git blob相等。未改变 .github、旧R0、桌面生产/运动等相对第一父的任何非目标路径，未引入红灯CI#18或独立其它代码。默认普通Android构建不开实验，真实BLE/M5生产许可保持关闭。

## 本次独立云端实际结果

测试仅使用候选精确Git blob及锁定公开依赖；无Android SDK、Gradle APK、Windows、用户手机/真实健康资料/凭据。传输大文件首次受进程参数长度限制；一轮终端大输入也未获执行，改为小批次独立源复制后最终100/100输入 hash-object 通过；首次未成功的是传输而非测试，未修改仓库源码、依赖或断言。编译器 JDK21 的 Kotlin 2.0.21、JVM target17，JUnit4.13.2，Jackson2.18.6，实际30共享合同源/测试、7 M6Care源/测试、23 M7核心及复用文件，锁定Maven13/13；JVM编译与真实测试各 exit0。结果表：

|门禁|实际结果|
|---|---|
|R0 `p0/verify_mobile_contract.py`|exit0: IANA2026f、schema、10共存投影、26非法批、18原始JSON+5wire、7序列/30试次|
|共享Kotlin合同（含旧M1–M4及新增日步数/睡眠/凭证窗）|46/46，实际15 JUnit类|
|M6CareLab 三个纯JVM类|20/20，非Android native/UI计数|
|M7 seven original + detached GattIngress/SubscriptionLifecycle/AttemptDriver + ExperimentRevocations|118/118（含另外单独运行的7/7撤权；不重复计数），仅纯JVM；未重新执行真实SDK36 stub层3项、BLE射频或连接|
|M5 SDK时间/身份可比较证据|5/5，真实HcSdkEvidence.kt + 独立JUnit|
|M5 内存SQLite对冻结实际账本DDL/SQL|5/5 cloud_sql_probe +12/12 current_sdk_sql_probe；不是实际Android SQLCipher|
|前台入场拒绝与M5HC无return@key|3/3，含原D8结构负控；非本次实际DEX编译|
|APK权限报告与aapt精确绑定|5/5，纯mock/伪制品负控；非真实aapt运行|
|M6前台诊断受限输出与无额外业务写入|7/7|
|M5最终冷SDK host guard-only|7/7，真实脚本纯断言，无SDK授权|
|M4 PKI helper|3/3|
|合成认证XML readiness|4/4|

上述 **235项不重复的JUnit/Python/内存SQLite测试全部通过**（JVM 189、其他46），R0 独立计数，不复算7个撤权。另读实源静态断言六个默认false的显式 opt-in 全互斥、M7实验须同时依赖M7Lab、两release分支禁用、普通无实验源集和M4离线空入口、Android compile/target/min SDK36、M6/M7/HC依赖仅 debug、脱离Gatt模块未纳入Gradle、普通源码仅 USE_BIOMETRIC、M4仅实验 INTERNET/ACCESS_NETWORK_STATE/NEARBY_WIFI_DEVICES、M5HC仅三READ、cleartext/backup禁用：均Pass。此非最终manifest合并、APK实际权限、故障注入硬件或跨端行为。

命令说明（各自已实际执行，普通Gradle原始严格离线门禁仍另行）：
```sh
python -B p0/verify_mobile_contract.py
for t in test_m567_foreground_claim_source.py test_apk_candidate_permissions.py test_m6_follow_diagnostics.py test_android_auth.py test_m4_enroll.py; do python -B -m unittest discover -s p0 -p "$t" -v; done
python -B -m unittest discover -s p0/hc05e -p test_hc_final_ui_grant_probe.py -v
python -B p0/hc05e/cloud_sql_probe.py mobile/android/app/src/m5Lab/kotlin/org/healthdesk/preview/HcLedger.kt
python -B p0/hc05e/current_sdk_sql_probe.py mobile/android/app/src/m5Lab/kotlin/org/healthdesk/preview/HcLedger.kt
# 实际使用候选元数据下校验的 Maven jars/JVM17 编译，不用 Android SDK。
# 共享合同固定在 mobile/android/contract cwd（R3 desktopGolden 相对路径）；
# 共享资源 p0/fixtures/mobile-ingest-r0 与桌面 p1/core/src/ingest_contract/m3.json 均精确 blob。
# M7 为 m7PlatformContract/verify.py 的第一阶段共11 JUnit类；无 Android stub 第二阶段。
```

## 后续实际门禁与交接

- [本轮最新进度](../../PROGRESS.md) 已将 [23:54历史快照ceb69a3](https://github.com/ybochuan/HealthDesk/blob/ceb69a398f359482f55db7cf95a7eea5b2f13167/PROGRESS.md) 中 04839a3 未推状态更新为此次远端读取；原证据仍不可变。真实合成 M5 [e933502](https://github.com/ybochuan/HealthDesk/blob/e933502f65ebec8bc7bbac87933fc58e85b4a083/docs/P5-M5-final-16K-SDK-guard-only-green-evidence-20261228.md)、M6 [8500bf5](https://github.com/ybochuan/HealthDesk/blob/8500bf5c31fa6f425ed3ea74ff8c2928c5993139/docs/P5-M6-最终组合16KB原生前台锁屏验收.md)、M7 [aa120c9](https://github.com/ybochuan/HealthDesk/blob/aa120c9380e7b4fbcafbffa6455239611c7e29a6/docs/P5-M7-final-16KB-synthetic-acceptance-20261228.md) 都只绑定各自当时App/Test/Writer与真实专用AVD；不能当本候选APK/CI已过。最终M6/M7 4KB补页、原计划未实施能力、实体手机/厂商数据、真实BLE/逐域同步及发行依旧待验。
- 原预备分支创建后按该精确 SHA查询 push、pull_request、workflow_dispatch 三类 Actions 均0；没有创建/推动正式PR的ref，没有改main或PR#19、没有构建日用或调用Codex。正常不含skip-ci的单证据提交对象供负责人等待PR#19全绿且实际main源码树匹配，再核精确diff，按普通CI一次正式PR走完整门禁，不得用本预备分支skip、纯测试或旧APK绕过。
- HDMB 2/2 是先前第一父 [纯合同9bd3952](https://github.com/ybochuan/HealthDesk/blob/9bd3952e07e913da2de11ba51020b0a106c1a12d/docs/quality/p5-m1-m4-pure-contract-evidence-20261228.md) 的真实空域合成历史，未在此次新候选重新执行（非空备份/升级保留、实体SQLCipher恢复独立）。Android SDK/Gradle严格 offline、真实 aapt/签名/DEX/ZIP16、普通/M4/M5/M6/M7各受影响实跑及主线Windows/完整CI、真正设备授权仍需对应门禁；其它独立CI修复、统一数据/桌面运动、M8不在本提交。

## 实际输入可复查摘要

Git blob SHA1 逐路径在云端真实文件上重新计算100/100，无缺。包含纯合同输入、编译/权限配置与4个R0文档等；未执行其中实机/HDMB入口不计为运行测试。原验证元数据 blob `1411e81e73806521eac80ff8fa50aea078fd52b7`，13个实际 Maven JAR SHA256 均命中该原锁定摘要。

|JAR|SHA256|
|---|---|
|annotations-13.0.jar|`ace2a10dc8e2d5fd34925ecac03e4988b2c0f851650c94b8cef49ba1bd111478`|
|hamcrest-core-1.3.jar|`66fdef91e9739348df7a096aa384a5685f4e875584cce89386a7a47251c4d8e9`|
|jackson-annotations-2.18.6.jar|`face5c37bee1f0768f5f198d077fc29d163becca95de9e0f13962c84d1047662`|
|jackson-core-2.18.6.jar|`e7e1bfa50f0a79db37e6aa37db111cf03aebf4a484b359d21127ab43ab2398c6`|
|jackson-databind-2.18.6.jar|`45d124736ea29dc374171fc1a8a9958e0f44407c1e0aae0297d8eee267fb592e`|
|junit-4.13.2.jar|`8e495b634469d64fb8acfa3495a065cbacc8a0fff55ce1e31007be4c16dc57d3`|
|kotlin-compiler-embeddable-2.0.21.jar|`9fa8cdd1de0dccffe154c997d423ec6b5f53cd6d9177e3a77a9b0de03fb1bc81`|
|kotlin-daemon-embeddable-2.0.21.jar|`b1a0a73c5022f8dd05a638c6b76b2bd7361818a1f3860ff2644133b1dd2bdb03`|
|kotlin-reflect-1.6.10.jar|`3277ac102ae17aad10a55abec75ff5696c8d109790396434b496e75087854203`|
|kotlin-script-runtime-2.0.21.jar|`9c111f8d08ade455566272d561921adc2b2cb6b7a4ccee38d9829c5e3a1ca6a3`|
|kotlin-stdlib-2.0.21.jar|`f31cc53f105a7e48c093683bbd5437561d1233920513774b470805641bedbc09`|
|kotlinx-coroutines-core-jvm-1.6.4.jar|`c24c8bb27bb320c4a93871501a7e5e0c61607638907b197aef675513d4c820be`|
|trove4j-1.0.20200330.jar|`c5fd725bffab51846bf3c77db1383c60aaaebfe1b7fe2f00d23fe1b7df0a439d`|

|实际复制并校验文件|Git blob SHA1|
|---|---|
| `mobile/android/app/build.gradle` | `6672f8224cf8a4e9f0b04e46099b92a039fde6ee` |
| `mobile/android/app/gradle.lockfile` | `e7dca7b0debbd22a42f23f49a34426e4f4057300` |
| `mobile/android/app/src/m4Lab/AndroidManifest.xml` | `16b93a612f4dc15ab1cfd587969c168abe3bd621` |
| `mobile/android/app/src/m4Lab/kotlin/org/healthdesk/preview/M4Entry.kt` | `4f5a3944a31595c42f0db33b49a08c289bfcae66` |
| `mobile/android/app/src/m5Hc/kotlin/org/healthdesk/preview/HcEntry.kt` | `8dc1d84da84a7748ed28264d6416a790b356813a` |
| `mobile/android/app/src/m5Hc/kotlin/org/healthdesk/preview/HcSdkEvidence.kt` | `1177b4f79b8fc134b9a190b492c2f18d24ecc22e` |
| `mobile/android/app/src/m5Lab/kotlin/org/healthdesk/preview/HcLedger.kt` | `f81c530d956033913c4669d80b254f10557b5242` |
| `mobile/android/app/src/m5Synthetic/kotlin/org/healthdesk/preview/HcLabEntry.kt` | `0c92a09f86a130965235e16f1b5f9218a95b4122` |
| `mobile/android/app/src/m6Test/kotlin/org/healthdesk/preview/M6FollowForegroundTest.kt` | `4035bc2d506c650fd7718858fa2869fc95c43522` |
| `mobile/android/app/src/m7NativeTest/kotlin/org/healthdesk/preview/ExperimentRevocationsTest.kt` | `9803cf00abf4dd5fea8d6e977fb2137bcfb5a9b2` |
| `mobile/android/app/src/main/AndroidManifest.xml` | `87c3f4ca00c18fb1fbe5c99232feb84a1a3e3f17` |
| `mobile/android/app/src/main/kotlin/org/healthdesk/preview/ExperimentRevocations.kt` | `51a725ec829bec07744e11afeb8c763dfc8d634a` |
| `mobile/android/app/src/main/kotlin/org/healthdesk/preview/MemberGate.kt` | `9d0b71bd8bbb5b74486df4b4368c09cd5464a96f` |
| `mobile/android/app/src/main/res/xml/backup.xml` | `3e88e57ac9a2871a1b121cb3837b4cc26bce7062` |
| `mobile/android/app/src/main/res/xml/extraction.xml` | `60bc9b63b3325932e0b80bff57178c07b14f3f49` |
| `mobile/android/app/src/offline/kotlin/org/healthdesk/preview/M4Entry.kt` | `c701355f397a059e13f3bb1c21057ea3c1d59892` |
| `mobile/android/contract/gradle.lockfile` | `836625a126406855ebfb099b434e41c1d727f3eb` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/CredentialWindow.kt` | `f528098325034b0b16c107248809e18f5ce8165d` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/DailyStepRules.kt` | `cb3d8b5f86d6ab4d1a3ff2545a87c3b1969cb937` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/ErrorCatalog.kt` | `fe19f299015a0040b678b56cfe2de96b27835159` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Failures.kt` | `85daf4ff87197bf361d89e98a3cb67c7b8a771ab` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/LeaseArbiter.kt` | `3a45f8d272556f737d41c7eefbf66bf31cae28f4` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/ManualBatch.kt` | `8ff1069e282ae962c65a5587d4691d0ed1b486eb` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/OneShotConsent.kt` | `2224ae7c426e0c69fb2694245b25834ce6095379` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/PairRecoveryWindow.kt` | `b7b4b2e8808a1c466be46f38504560f0a0fe3bee` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Panes.kt` | `eea9fc6e3f93bda7c37503d6cf75d06f89a236b8` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/R3Codec.kt` | `7e3ab5474ce2d7214288adf313d4650acfc018d3` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/R3Json.kt` | `17f4412c1958c4f8bd15dff665bc4b7697bee1e6` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Regions.kt` | `cff52ea6d522b6e82252f84a25ed1e0a18c36990` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Scope.kt` | `c8e175cefe4e94f62d73f210fb4ed8c30bf12293` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/SleepRules.kt` | `f300163ade6e19504f7361d06a469bff1c62e8ba` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Weight.kt` | `3f971719746dde1ac565666ffec98e896cea3e65` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/ConsentTest.kt` | `daf8f43a08f3264cb2bb1b213b91070270b68dc7` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/CredentialWindowTest.kt` | `937657fe88ccc012b1a7517cb4758c7f43023745` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/DailyStepRulesTest.kt` | `fdf2f7cd1013c4162fd76f97aabbaad67679f386` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/FailureTest.kt` | `c415c17cd36f3c0ae0263b9f41d099b032c3e0d9` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/LeaseTest.kt` | `39cc37b2deec1ce53700ceac8dab7326404fec73` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/PairRecoveryTest.kt` | `bfef29983803ce5f14fbbaa810180b81d3c47ce5` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/PanesTest.kt` | `6084e1cd273407e355b427718a9d927cc9c935cc` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/R3CodecTest.kt` | `b647710136ca5323a3be74cc630cc8f1e23eed92` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/RegionsTest.kt` | `16436996bf7b30cb1889981c6ac247972bc493f7` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/ScopeTest.kt` | `1b74993e8a4a22715eff4d5d8e160737433366b9` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/SharedVectorsTest.kt` | `99cfdf83fbc53e31b33a843af810ffd8e63acf4f` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/SleepOverlapTest.kt` | `7008a0bf639442984032d4f85fdb6376ee71043b` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/SleepRulesTest.kt` | `a0a2f15eee452263b041102bcb0517cefc87b9dd` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/SleepVectorsTest.kt` | `b3c28fd00c79dc4c453b40e4e83458e7d296060a` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/WeightTest.kt` | `8184bf20388acf30a65af560c43a74ccb091c8fe` |
| `mobile/android/gradle/libs.versions.toml` | `cc4ea4cf19e9832e49a592d6e776d26ba15f770b` |
| `mobile/android/gradle/verification-metadata.xml` | `1411e81e73806521eac80ff8fa50aea078fd52b7` |
| `mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareJournal.kt` | `92a3784ef127187ff258df84c80d45948b0a7597` |
| `mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareReminders.kt` | `714bdd360e248ab7070f503db14310d7ca0d4cfb` |
| `mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareTasks.kt` | `d9ac92ac76bf259c126256a3a6234dd0645b25ba` |
| `mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/FollowWorkspace.kt` | `e88811acef30d2c9b3230528f0961a5f08589d62` |
| `mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/CareContractTest.kt` | `1075db26537411957de5fdecf212f1d7ffed7735` |
| `mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/CareJournalTest.kt` | `2aa1daa84e8bca5b1f3f75151fe5121f63f9283f` |
| `mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/FollowWorkspaceTest.kt` | `f15ff2d84673935adae72c20ab1697bc80d158d0` |
| `mobile/android/m7Lab/src/main/kotlin/org/healthdesk/ble/FixtureNativeBridge.kt` | `dd24998bec4b6f25ebb2d553bddaebe49575d178` |
| `mobile/android/m7Lab/src/main/kotlin/org/healthdesk/ble/NativeCallbackBinding.kt` | `cb81e43556a162547e0bdd2775dbaf3075a1d033` |
| `mobile/android/m7Lab/src/main/kotlin/org/healthdesk/ble/NativeFixtureSession.kt` | `d4dcb0f688afbc10dbf4ebe1f45ab630899ce71a` |
| `mobile/android/m7Lab/src/main/kotlin/org/healthdesk/ble/ProcessBleOwner.kt` | `be4da966ab36484f4fb52a5daacd50c20758888a` |
| `mobile/android/m7Lab/src/main/kotlin/org/healthdesk/ble/SigMeasurement.kt` | `e52fbab9fe74dcfa27e0bd5258826b130db3afa8` |
| `mobile/android/m7Lab/src/main/kotlin/org/healthdesk/ble/SyntheticBle.kt` | `889778c76a5d765e60a5dca4d699e56c9cac3ccc` |
| `mobile/android/m7Lab/src/main/kotlin/org/healthdesk/ble/SyntheticBleAdapter.kt` | `a64c20ba3acd4b87015d2ea8d54d7c3b3f2a0c92` |
| `mobile/android/m7Lab/src/test/kotlin/org/healthdesk/ble/FixtureNativeBridgeTest.kt` | `f61a6b137159a726f38a10546619eb6881314340` |
| `mobile/android/m7Lab/src/test/kotlin/org/healthdesk/ble/NativeCallbackBindingTest.kt` | `341fc1f40f4a08659b06ce167a7bf87bb7bdc866` |
| `mobile/android/m7Lab/src/test/kotlin/org/healthdesk/ble/NativeFixtureSessionTest.kt` | `8108e9fa7062eb676052c2dd68c71f7f0a989e93` |
| `mobile/android/m7Lab/src/test/kotlin/org/healthdesk/ble/ProcessBleOwnerTest.kt` | `ef68d40b75e27d809612a10f10604ea1f95a9595` |
| `mobile/android/m7Lab/src/test/kotlin/org/healthdesk/ble/SigMeasurementTest.kt` | `8f8ade723042ff0da79247263d1b0bd47fab5b90` |
| `mobile/android/m7Lab/src/test/kotlin/org/healthdesk/ble/SyntheticBleAdapterTest.kt` | `216d9f76823cf6ff74621a54748dc311e93fde66` |
| `mobile/android/m7Lab/src/test/kotlin/org/healthdesk/ble/SyntheticBleTest.kt` | `d9df3bc1aff44a86c11e81f96a07706a2fcd928f` |
| `mobile/android/m7PlatformContract/core/org/healthdesk/ble/AttemptDriver.kt` | `39b31e6ff64690f11024266768716b3998ccc938` |
| `mobile/android/m7PlatformContract/core/org/healthdesk/ble/GattIngress.kt` | `6599bfd94555fe67f028412724024d00251a7ef6` |
| `mobile/android/m7PlatformContract/core/org/healthdesk/ble/SubscriptionLifecycle.kt` | `9abd63311e2317d402c61ccd0836f81a72832c5c` |
| `mobile/android/m7PlatformContract/test/org/healthdesk/ble/AttemptDriverTest.kt` | `79cb8139789d8d838475e3584d834544433d2081` |
| `mobile/android/m7PlatformContract/test/org/healthdesk/ble/GattIngressTest.kt` | `bddf5c8deabe4d68f92fcdcb1ff8af14f7a02b97` |
| `mobile/android/m7PlatformContract/test/org/healthdesk/ble/SubscriptionLifecycleTest.kt` | `4150b32b3470f21316a7774b18ddf41d8824cbfa` |
| `mobile/android/settings.gradle` | `a5ac20f03cf1f20c7b83d13bde516f33d5545256` |
| `p0/apk_candidate_permissions.py` | `953f93dcd1eef364adb8be9d451d9106c92217f9` |
| `p0/fixtures/mobile-ingest-r0/batch.schema.json` | `6bce316a1600508a7b586d0a099bd542eb53ce9c` |
| `p0/fixtures/mobile-ingest-r0/golden.json` | `732228d33493815de40c9112391ab5bccb0013a1` |
| `p0/fixtures/mobile-ingest-r0/raw-cases.json` | `93b740de871721b184d75d0b6403ac9d49a90923` |
| `p0/fixtures/mobile-ingest-r0/scenarios.json` | `78d7d239933ddb48e37f2c9bc4185019ec700fb5` |
| `p0/hc05e/HcSdkEvidenceJvmTest.kt` | `199ab155527a941a8d7d8519a0c3e0590fb8a1ef` |
| `p0/hc05e/cloud_sql_probe.py` | `8db8e789167cb70311ad158df2ddbfcbd4b74e9d` |
| `p0/hc05e/current_sdk_sql_probe.py` | `7581cbdcff6e850ea2d95d3b8bc04a661d671d3b` |
| `p0/hc05e/hc_final_ui_grant_probe.py` | `e841b632ae46c3f7e0982c6afcc45b2251e9561b` |
| `p0/hc05e/test_hc_final_ui_grant_probe.py` | `abeefb8365563b2c434e9da8c1c4be6c62fc6d67` |
| `p0/m4_enroll.py` | `84ce8efbde19655ac2476f107eff02cdf368da48` |
| `p0/test_android_auth.py` | `8886077519451f215f6f2cd2424faa911a55328b` |
| `p0/test_apk_candidate_permissions.py` | `bf9d15ba2e8b2234724637f9d05741380168d726` |
| `p0/test_m4_enroll.py` | `09e65dd3d8371c87c726bbcfb2bee664bac0de46` |
| `p0/test_m567_foreground_claim_source.py` | `e7523f3d077cc3542dcf0f230e9a2f5a1e67dfd5` |
| `p0/test_m6_follow_diagnostics.py` | `22ac420fa2b01d1dffa25b8190a3969692218eb7` |
| `p0/verify_android_auth.py` | `b6481354b00c171c405b52d8e46a848f671b56eb` |
| `p0/verify_hdmb_m0.py` | `b4a9054964318c4aa95d00596071f0a6bfaefcc3` |
| `p0/verify_m567_hc_apk.py` | `f20622abc2caab8c2d0dc1febfc39ab81b3a4288` |
| `p0/verify_m5_apks.py` | `b8ae4863a8a49866e0e4644a62c971936b8a9a38` |
| `p0/verify_m6_follow_diagnostics.py` | `19c8a13775b8f1af7ce5c46a835b82b11a3f56e6` |
| `p0/verify_mobile_contract.py` | `b3190af5ef35592c2341c137f654dc4f355b5d35` |
| `p1/core/src/ingest_contract/m3.json` | `1caa333675bee44106eca6df18c139752120af94` |
