# P5 ARM64 真机隔离补验记录（2026-12-28）

## 范围及结论

M1/M2、M4、M6 已完成可离线合成的 **ARM64 物理设备基础补验 33/33**，及独立官方自有 View UI 2/2，外加此前独立的 M5 真机准备 **54/54**（不同应用、分支和测试分母，不合并冒称完整 P5）。本次手机为 PLP120、Android 17/API37、ARM64、4096 字节页。compile/min/target SDK 均为 36；不把 API37 说成 API36、16KB 物理验收。实体正式发行、真实资料、真实权限与实际跨机网络仍未授权/未验。

基准：M0/M1/M2 `e0ff3f4e5cd9b7c3a6e9a60f8117d46d5a5fb2c3`；M4 `61d85c9e00d6d6ca2195e1b7c4d89f40ac4df446`；M5 05d `29f98dd8ee3e8e79ac86fa1b01cd2f15cfa986f9`、readiness `019ad4218528ce0d0c3e1d728ecaa478542c1d6f`；M6-06a `ae4386b8ff78a2f88af8c60bf5ce7836894a8dd3`。本工作树从 06a 后继创建，验证该后继共用实现，不声称旧冻结 APK 分别实测。M5 独立真机准备仍以 readiness 分支为准，本轮不把 05d 和 M6 整合。

## 安装隔离、安全与构建

- 独立 Debug 属性 `-Pp5Device=true`，build/p5Device、package `org.healthdesk.preview.p5device.m6`、test `.test`，ARM64-only，保留原生 DEVICE_CREDENTIAL、30 秒硬件密钥策略、lease；Release 禁用、其他实验属性互斥；普通包另构建并实物检查权限/DEX。主应用只允许普通 USE_BIOMETRIC 与本包动态接收器签名权限；没有网络、HC、BLE、传感器、外部存储权限。测试包的 AndroidX REORDER_TASKS 为正常 test-only 权限。排除 WindowTest/TransferTest；RecoveryTest 明确拒绝本物理包的 media-* 分支。实际从未导出到共享目录、改变系统设置或做真实权限查询。
- 安装前确认指定单一 PLP120、精确两个包均不存在。两包初次 install -t（无 -g/-r）；用户后来明确授权仅更新本轮独立 .test，经每次精确已装 SHA 与同签名验证用 -r -t 更新它。APP APK 从未覆盖，原日用 APK、真实资料、密钥、其他包/账号均不接触。应用自身 allowBackup=false，所有测试数据库只在自己的随机合成私有根。两次由用户本人在系统提示中手动正常设备认证，未征集、注入或读取 PIN。
- 严格离线 Gradle single worker，Kotlin 37/37，初次新测试参数编译错误后用既有 InstrumentationRegistry API 修正；两套包 assembleDebug/AndroidTest/lintDebug 到位，lint 0 errors/7 既有 warnings。aapt/DEX/ARM64 ELF（SQLCipher、sodium、JNA）检查和 zipalign -c -P 16 4 通过；ZIP 静态对齐不等于实体16KB加载。原普通包负控成功、没有 Release 打包任务、互斥开关按预期拒绝。
- signer SHA256 `1c25b930bef7ffc3e2a55bb0983ee74921858b5dd6bba3246494ce9923ce9673`（既有本地 debug 测试签名，非正式发布）。
- **APP**，实际安装及反复独立读回 SHA256 `10c523f75e4776ddee080a17d17f4aef39cc2bb3f88730bed1c22c9af2d67d7d`。记录的各测试 APK 对应：
  - 初始 `cb071b5dc2a35d514cd56474ada2b446d9b877e7a610bcdce743db407c7f3c9f`，27/29（两个旧 Espresso UI 失败），独立27/27；6项认证组初次5/6（测试回调错误，非业务）
  - 修正的原生验收包 `8343a2b6690b145c5a716e655abafc1219bacd4d9113ebb90634ae978966d751`，最终原生27/27 + 真实认证6/6。原生组日志 `.p0/p5device-native-final.log`（9.852s）和 `.p0/p5device-native-auth-green.log`（8.637s）；分别没有忽略假过或计入未跑测试。
  - 官方 UI 独立测试尝试 `0359fbc62a64dcfebca2a426f3d3e6dffcba38ce3f6e421caeb7064e5343d2d8`、`3569c1b8bde3fd214c8608f6deb3adc3aa45e52b1c9b7b42d45fa8926a30155d`。上述为保留的两轮失败构件。最终 test-only 最近可点击祖先匹配修订 APK SHA256 `095e2dc33a670e2652838f73a1a23fa7f5cb839399208cb15cf344a724fb59df`，真实设备 2/2 UI 通过（16.556s），补上本物理包媒体拒绝；不改变上一轮认证测试或 APP。不同测试 APK 不混淆为同一构件的完整全绿。

## 分阶段证据

| 阶段 | 本次物理设备通过/证据 | 尚未验或不可替代 |
|---|---|---|
| M0 | API37 ARM64实际安装、自有主 Activity 冷启动479/405/418/332ms、原生 so 加载；SDK36 构件、ABI/签名/ZIP证据 | API36 物理、16KB物理、实际OEM多样性、正式签名/AAB |
| M1 | StorageTest1（实际SQLCipher/隔离/损坏保留），HdmbTest1；真实用户分别建立合成A、B且两份发布文件保留；PhysicalDeviceTest 的硬件密钥测试通过（实际AES wrap不可导出，securityLevel 为 TEE 或 StrongBox、仅设备凭据、30秒及真实重开）；TransactionTest2（6断点和快照恢复）、低空间注入1 | 真实磁盘耗尽、物理断电、实际跨厂商/卸载恢复、其他硬件认证方式、真实物理折叠、人工TalkBack、旧API37 Espresso全量UI |
| M2 | WeightTest4（精密原值/修订/时间/加密v1迁移等）、HomeLayoutTest2、M1M2IntegrationTest3（非空v2→v3、原空备份不静默省略目标域、事务撤权回滚），A/B随机私有加密合成数据 | 实际非空HDMB完整恢复、实际真机完整业务前台交互/生命周期/分屏/预测返回/辅助听辨（仅锁页与合成组件两项通过独立官方UI） |
| M3 | 桌面已冻结证据不重复跑，不新增桌面结论 | 桌面与实体手机正式联调 |
| M4 | OutboxTest9 在实体 SQLCipher 原批、重开、结果未确认/回执、撤权、代次、重绑定/范围拒绝；37 Kotlin合同在本机主机通过 | 实体双机LAN/mTLS、真实证书/相机二维码、网络切换/丢包/在途撤权；未开启网络 |
| M5 | 此前 019ad42 独立 ARM64 readiness 54/54，API37扩展22/platform manager present/步数能力 present；只检查公开平台能力与固定合成逻辑 | 真实Jetpack HC SDK、显式逐类授权、真实读取/变化/聚合/真实厂商来源；未启动05e |
| M6 | M6MeasureTest6（体温/脉搏/血糖/血压原值和修订、日期/场景/隔离）、M6SleepTest2（跨DST、左闭右开、重叠、醒来日及手录存储回归），现有M6 API36 AVD完整前台既有证据保留 | 真机完整M6前台、真实折叠、多台OEM、实体16KB、未交付运动/尺寸等，不启动 |

第一轮真实授权测试 6/1 失败是新测试误把合法 reopen 的 BEFORE_ROOM checkpoint 当新建（MemberStore.open 原码不变）；改为断言仅 BEFORE_ROOM 且严禁 publication 后实际第二次真实认证 6/6。原失败日志完整保留。用户看到“闪退”时，单包 Android exit-info 证实 00:04:02/00:04:11 均 reason=USER REQUESTED, subreason=FORCE STOP, status 0，分别 due to start instr/finished inst，非 CRASH/ANR；随后真机重开成功。不是对其他应用的诊断。A/B合成空间不删除。

## API37 自动 UI 证据和测试工具兼容修订

旧实际两项 DesignTest 在此设备失败，精确异常 `java.lang.NoSuchMethodException: android.hardware.input.InputManager.getInstance []`，调用链 AndroidX Espresso input injector；不代表业务逻辑失败，不把它们算作通过。原 `.p0/p5device-native-noauth.log` 29/2 保留。冻结 API36 AVD 上原套件独立证据不变。

尝试官方 [AccessibilityNodeInfo.setQueryFromAppProcessEnabled(View,boolean)](https://developer.android.com/reference/android/view/accessibility/AccessibilityNodeInfo#setQueryFromAppProcessEnabled(android.view.View,%20boolean)) API34+，仅查询/执行自有 Activity 的 View provider、无系统辅助服务、无全局输入注入、无其他应用/密码信息；不新增依赖。真机测试确实到达文本 SetText、滑块 SetProgress 与40轮渲染标记/原值/选择后，最终 Toggle 点击找不到匹配 CLICK；锁页能力按钮也未完成，两轮 12.869s、28.889s。两轮初始整例 2/2 未通过，`.p0/p5device-own-ui-red.log`、`.p0/p5device-own-ui-final.log`。不能拿部分子步骤替代整例，也不能宣称真实物理折叠已验。最终定位是 Compose 的准确文字子节点和实际 Click 可在不同语义层；只用已确认的本应用文字、至多5层自己的最近可点击祖先，拒绝不匹配包名或无对应 action，不寻找其他窗口或任意替代控件。保留两轮 RED（.p0/p5device-own-ui-red.log、.p0/p5device-own-ui-scroll-red.log），最终 2/2 GREEN（.p0/p5device-own-ui-ancestor.log 16.556s）：实际锁页能力面板展开及刷新、能力授权状态；真实文本和进度动作、40轮每一轮渲染标记、受控字号/合成折痕、原值与选择保持、详情选点/关闭，并断言缺测详情消失。原 Espresso 隐藏API不兼容未通过，不删除其既有用例，独立采用受支持 API 的等价场景证据。APP SHA 原样读回，测试结束再次真实启动 326ms。没有再请求用户凭据；没有任何真实健康数据、实际物理折叠或 TalkBack 人工验收。

## 复跑边界

离线：`:contract:test`、`-Pp5Device=true :app:assembleDebug :app:assembleDebugAndroidTest :app:lintDebug`，然后 `python p0/verify_p5_device_apk.py --aapt <SDK>/build-tools/36.0.0/aapt.exe`、zipalign及apksigner。只允许在明确指定的隔离真机/模拟设备确认同包、签名、私有测试数据及获准后安装；禁止通用运行所有 instrumentation 目标。只选 exact 测试清单：无凭据组 PhysicalDeviceTest#exactIsolatedScope、StorageTest、HdmbTest、WeightTest、HomeLayoutTest、M1M2IntegrationTest#v2NonemptyWeightsAndDraftSurviveV3HomeMigration、OutboxTest、M6MeasureTest、M6SleepTest，共27；真正由用户本人完成系统设备凭据后才允许 PhysicalDeviceTest#actualCredentialBoundWrapperIsHardwareBacked、TransactionTest、RecoveryTest#lowSpacePreservesPublishedSnapshot、M1M2IntegrationTest#oldEmptySnapshotNeverSilentlyOmitsNewDomainsOrOverwritesSource、M1M2IntegrationTest#revokedAfterDomainMutationRollsBackBothDomainsAndAllowsExactRetry，共6。禁止自动填PIN/伪造TOKEN；未获实际系统凭据直接标未验。

全部源码、日志和未验清单保留独立工作树；真实设备测试包只留用于用户的合成验收。未推送或合并 main、未改日用版和其他冻结分支、未启动真实HC/M7。
