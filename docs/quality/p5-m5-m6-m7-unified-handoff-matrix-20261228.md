# P5 M5/M6/M7 与统一数据接入：冻结交接和验收矩阵（2026-12-28）

本文件仅为接续计划/历史证据索引。以 D6 已合主线 `f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88` 为桌面基线；不合产品、不启动 CI、不安装日用或手机、不实际授予健康权限。桌面端、采集端、手机端各自独立程序；统一的是指标语义、来源及跨端交换契约，不是共享进程/数据库或强制依赖手机。已有 M4/R3 传输是另一个受授权的候选，不能把新类型强塞旧 R0 v1。

## 1. 精确来源图与证据等级

表内“原生”是冻结合成 AVD/真实 Android 组件检查，**不是 OPPO 物理手机或实际用户健康数据**。“合同”是独立测试结果，不是原生数据库/业务接线。“报告”是已有归档/本机责任人报告；本次通过 GitHub 比较、blob 与文档核对，未重新执行其历史构件。构建前必须冻结 SHA/tree、干净工作树、实际锁和设备；文档提交不可冒充构建 SHA。

|工作线|冻结源码及证据版本|状态和已有证据|不得记作通过|
|---|---|---|---|
|桌面 D6/main|[`f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88`](https://github.com/ybochuan/HealthDesk/commit/f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88)|已合并；既有本地 R2 更新主流程证据，旧 CI #29 已自动启动（后续状态另查）|最终档案/全 C01–C14、日用版发布不自动完成|
|CI 单独候选|[`1b9a9371e78053f53569437070b75efff8af13e7`](https://github.com/ybochuan/HealthDesk/commit/1b9a9371e78053f53569437070b75efff8af13e7)，branch audit/ci-d6-integration-20261228|真实双父 main + 111fd9e；24/24 CI blob、31/31 D6 blob 不变；25 Node +11 Python、actionlint 0|五路 Windows 真 CI、首次冷/温缓存效果、branch protection；未合主线|
|M5 05e 合成读入与来源事实|[`caf9db2fbd6cb42bbdd024fd7a339b3506f54e7a`](https://github.com/ybochuan/HealthDesk/commit/caf9db2fbd6cb42bbdd024fd7a339b3506f54e7a)，tree 9701a0e1d4b96fc6d0fc21306a3f58e4ec38824b；文档 [`af7856560ec042333b2ff927b57d9047380e72b2`](https://github.com/ybochuan/HealthDesk/blob/af7856560ec042333b2ff927b57d9047380e72b2/docs/P5-M5-05e-原生验收准备.md)|实际锁定 Windows/Gradle/API36 构建；contract46/46；16KB 原生 19/19 拆为 SQLCipher 5、形状映射9、边界5；原5/5机型 guard RED及修正证据保留；app APK 未变|实际授权 SDK 读/撤权前台闭环、当前源的 4KB 新原生、OEM/实际 app；冷 HC 聚合仍 RED|
|M5 冷态原失败|[`811a5ea966c6f6ea411ba64431e8391298058ef8`](https://github.com/ybochuan/HealthDesk/blob/811a5ea966c6f6ea411ba64431e8391298058ef8/docs/P5-M5-05e-HC-aggregate-cold-diagnostic.md)|从 b7f4226 单独分叉：两独立冷 4KB AVD seeded gate RED(expected 0, actual 2)，实际原步数分段可见而默认及按来源 aggregate 均缺结果；重启后恢复但因果未知|不降级为真实0，不用原始分段补值、不盲重试/重复 seed、不用历史暖机成功关闭冷失败|
|M6 06b 复查计划|[`6fc317e512c7eab8d0af5f49c79202b406e9a40c`](https://github.com/ybochuan/HealthDesk/commit/6fc317e512c7eab8d0af5f49c79202b406e9a40c)；文档 [`83846709369a57129a4820b83d23bd95a80135f6`](https://github.com/ybochuan/HealthDesk/blob/83846709369a57129a4820b83d23bd95a80135f6/docs/P5-M6-06b-前台复查双页本地验收.md)|实机归档：严格离线81/81 tasks、Care20/20、contract37/37、lint0 error/7 warnings；4KB与16KB非兼容各 SQLCipher 3/3、前台凭据+UI 1/1、重启A/B/A 3/3；默认 APK guard 通过且未安装。证据 SHA 8384670（曾误抄 d838467，远端查无此对象）|系统熄屏/恢复（补验未到测试）、分屏/双语全覆盖、折叠实体、压力/备份恢复；作息、真实通知、复查凭证选择及06b1用药未完成；不接真实外源或自动完成|
|M7 原生合成实验|[`fbbf9dd2287abab738f7daa1d753c7da5decef42`](https://github.com/ybochuan/HealthDesk/commit/fbbf9dd2287abab738f7daa1d753c7da5decef42)，测试工具 [`35062130249b53031faa77a3e5585caaa6ee3400`](https://github.com/ybochuan/HealthDesk/commit/35062130249b53031faa77a3e5585caaa6ee3400)|原归档 JVM63/63（冻结原53+十项），本机新报告两页各 ExperimentRevocations 4/4、UI 5/5；16KB 非兼容 / API36 / app-test SHA回读和签名一致。16KB JSON SHA256 `82dfdf3fa8bc1531b813d049d612421aab5d4396a46a978730fef12b3650e7d7`，两个日志前缀 a065feb7、eb791863。此处仅责任人本机报告，未从远端取得该日志；3506213 工具自身 guard 仍固定独立4KB，不能拿它直接跑16KB或把报告当仓库可再现证据|真实 BLE 连接、数据读取、权限、设备绑定与写库/上传不开放；先独立归档16KB专用脚本/完整日志 SHA、构件/clean tree，需时做可复验差异而非重跑已通过的两页|
|M7 隔离平台实际 SDK 类型|[`c09f31fdcba16e0a6f4e9c61a1c0d2a5cfb80812`](https://github.com/ybochuan/HealthDesk/blob/c09f31fdcba16e0a6f4e9c61a1c0d2a5cfb80812/docs/P5-M7-native-activation-api36-blocked-20261228.md)|从 fbbf9dd 再4提交；115/115 JVM、3/3 SDK stub/API36 检查、实际 SDK36 类型编译；真实 startSelected/Evidence 私有，availability UNAVAILABLE_NO_ATTEMPT_BOUND_LINK_PROOF；没有生产 Gradle 接线|官方 API36.0 无同一 GATT client/代次可验证加密证据，广播/bond不代替；不得靠猜测、隐藏 API、改 SDK 基线或接口合成打开真 BLE|
|统一来源底座|[`7a7bc09a9b31ee5997414bc3c2fae41c40139647`](https://github.com/ybochuan/HealthDesk/blob/7a7bc09a9b31ee5997414bc3c2fae41c40139647/mobile/health-source/UnifiedQualityReview.md)，branch fix/p5-unified-source-quality-20261228|standalone `mobile/health-source`；18/18 fixture SHA、34条 PASS 日志（不是34个测试）、原JUnit76/76、R0原 oracle；来源票据、去重、闭日、文件 proof、异常处理合成 RED/GREEN|实际 SDK/Provider、原生账本/owner、持久增量、撤权、文件选择/格式全量和手机桌面展示。华为/OPPO/荣耀/行者/iGPSPORT 等仍 UNAVAILABLE 或 PLANNED|
|统一跨端 P1/P2 六类型合同|[`10150133290f2c69fe38ac3abed83a0539ee2b26`](https://github.com/ybochuan/HealthDesk/blob/10150133290f2c69fe38ac3abed83a0539ee2b26/contracts/health-exchange-p2/COMBINED.md)，branch test/p5-typed-health-contract-six-types-20261228|P2a 血压、血氧、体脂 Kotlin/Rust各107；P2b 体温、心率、血糖各126；P1各92、P1b Kotlin17/Rust5；R0 10投影/26非法/18 JSON+5wire/7序列30次；实际源只合同|不等于 U01–U07 已接 App，不改变 R0 v1；无从真实设备到桌面加密存储的闭环，不把 ACCEPT 当生产上传|

## 2. 实际拓扑：不得把并行候选当成连续版本

GitHub Compare 得到的共同祖先（精确前缀对应上述冻结 SHA）；与 D6 main 相比 Android 三线都是从 `b3d07cb6f022f2642bcf07cb300dd4a16141f0b5` 分叉；完整 D6/CI 仍在桌面线路，未自动吸收移动侧。

```text
b3d07cb [旧 M3 主干]
├─ 60c81e0 → D6 主线 f0fdf66 → CI 整合候选 1b9a937
│  ├─ 独立统一来源 7a7bc09 (mobile/health-source)
│  └─ 独立跨端合同 1015013 (contracts/health-exchange-p1/p2)
└─ 47ec203 [M6 与 M5/M7 的共同祖先]
   ├─ … → M6 6fc317e → 8384670 (仅证据)
   └─ 29f98dd [M5/M7 的共同祖先]
      ├─ … → b7f4226
      │  ├─ 811a5ea (冷 SDK 诊断)
      │  └─ … → caf9db2 → af78565 (仅证据)
      └─ … → fbbf9dd
         ├─ 3506213 (仅4KB测试工具)
         └─ … → c09f31f (隔离 SDK 平台合同，保持关闭)
```

`47ec203b61bc5f7a11e1b763213d8e7602a13fb1`；`29f98dd8ee3e8e79ac86fa1b01cd2f15cfa986f9`。示意省略中间多父历史：实际 compare 已分别核对 M5证据→M6证据分叉（19/17）、M5证据→M7 UI分叉（10/7）、M6证据→M7 UI分叉（19/14）。`af78565` 和 `8384670` 均恰好比各自被测源码多1个纯文档提交，`3506213` 比 fbbf9dd 多1个 Python 工具，`c09f31f` 比它多4个独立平台提交（平台目录 + 4文档），并非互相包含。统一来源与六类型合同从 60c81e0 分叉，路径差异无交集；来源与 CI 仅 PROGRESS 重叠，六类型与 CI 无交集。

### P0：整合时明确保护的重叠文件

|共享文件/集合|远端实际情况|必须满足|
|---|---|---|
|mobile/android/app/build.gradle|M5/M6/M7 三个不同 blob（e422ad1 / 13c02b9 / 05102fa），分别只有各自新实验和老M4/M5；M6/M7 不含 M5Hc 完整候选声明|选择完整组合，不可整文件覆盖；所有 M4/M5Lab/M5Readiness/M5Hc/M6Lab/M7NativeLab 主动互斥；M7NativeLab 必须有 m7Lab；实验 flags 不生成 release；各自 suffix、构件目录、source set、manifest 与 lock 独立；普通仅 app+contract，不合并多个实验入一个APK|
|settings.gradle + gradle/verification-metadata.xml + libs.versions.toml|M6 加条件 m6CareLab；M7 加 m7Lab；M5 新 HC 专用锁、不同 version/verification blob；M6/M7 verification 同一 blob|逐依赖来源、checksum、锁与实际配置核对；不能将 m5Hc 锁错用于其他配置，不能凭 union 后报解析成功算可信；未知依赖严格拒绝，不放宽离线验证|
|MainActivity.kt/MemberGate.kt|M6/M7 各自 MainActivity 内容不同；M5/M6 MemberGate 相同 7245612，M7 改成08efbc4（独占实验槽）|保留 M6 前台入口、M7 no-op/实验入口和现有 M5/M4 语义；重点测 legacy 取消/替换/null、撤销锁外清理、独占 owner、旧 token/late callbacks、紧急锁/离前台；绝不能让候选撤权操作复活旧授权|
|M5旧 HcAuthority/HcLedger/HcPages/HcSteps + DailyStepRules/测试|M5/M7 从共同祖先部分继承老采集业务，而这些文件不同 blob；SleepRules、SleepOverlapTest、SleepRulesTest 三线一致|保留 caf9db2 的新来源事实、墓碑、闭日缺口、版本/游标、授权围栏；旧共有睡眠合同只保留一套；合并前做原语义回归，不能把 M7 的较旧采集覆盖回去|
|p0/verify_m5_apks.py 及专用 harness|三线 blob 不同；M6 版增加 m6Lab 与 Follow 检查，M5/M7 旧版本只普通/M4/M5Lab|统一验收清单需覆盖 ordinary、M4、M5Lab、M5Readiness、M5Hc、M6Lab、M7NativeLab；专用模式分别核对允许权限、禁入类/资源、包后缀与 SDK，而非一律放宽；M7 16KB脚本仍待归档|
|PROGRESS.md、AGENTS.md、阶段总表|Android各候选有各自历史增补，新 D6 还有限制；统一来源及CI也补 PROGRESS|保留历史与用户边界；旧验收分母不改；逐项明确当前候选/主线；冲突必须人工语义复核|
|mobile/health-source 与 contracts 及 m7PlatformContract|独立文件树，无生产同一 Gradle/运行依赖|先合成对账，代码不得直接启用真实读取；正式接线必须明确 source facts、类型/原单位/原时间/质量和撤权/回执映射，不引入新平行账本|

## 3. 可执行门禁矩阵（按依赖顺序，避免重复）

执行人从相应冻结 SHA 独立 checkout；只用用户已授权的本机合成空间，真实数据导入、系统权限、物理设备接入另行确认。首次准备合并完整 Android 候选 **必定是新源码**：旧证据可定位问题、不能转记为合并树已绿。只有源 SHA、tree、依赖锁和 APK/test SHA（含签名、设备身份、page size、实际用例和退出码）全部一致时可复用同一证据；任何缺失或重叠文件变化重新验证受影响 lane。资源受限就按顺序，不开启任意串行冲突的重型构建。

|ID/优先|触发条件/输入|实施与通过口径|
|---|---|---|
|H0/P0（云端，先做）|新合并候选生成|冻结树；Git 比较双方祖先、列路径差异及重叠修复；明确 Android source set、锁、manifest、默认权限、产物目录；拒绝脏树。三线共享文件变化要跑实际对应合同；不测试未改变的历史构件来冒充新源码。CI 目前保持独立 1b9a937|
|H1/P0（云端）|来源、协议、mapping、共享合同变化|在冻结六类候选执行 `bash contracts/health-exchange-p2/check-combined.sh`；依其 COMBINED.md 设置已校验 KOTLIN_DEPS、FROZEN_BRIDGE_ROOT、必要 R0_ORACLE_ROOT 和独立 CARGO_TARGET_DIR。P2a107×2/P2b126×2、P1 92×2、P1b17+5、R0 全量均不能缺，所有生产发送固定 false。统一来源依原 check.sh 及固定依赖执行，验证 fixture SHA 与全部 BoundariesKt 及既有历史回归。合并树先核对引用的 b7f4226 Scope/Sleep/DailyStep 与 intended native 版本，禁止将旧 standalone 测试称新 Gradle 依赖已通过。无需 Windows、AVD|
|H2/P0（云端可先做）|平台合同或 M7 shared auth 更新|在 c09f31f 路线按原 `python mobile/android/m7PlatformContract/verify.py --deps <冻结依赖> --android-jar <锁定官方API36.jar>`；115+3 必过，实际 class private start 与 UNAVAILABLE。新增 owner/撤权合同独立 JVM，禁止无可信加密证明开 BLE。不在这里跑物理蓝牙或重新测已知 SDK缺失|
|H3/P0（Windows，等本机计划）|H0完成的新 Android 合并树|共用一次普通 `projects :app:assembleDebug`，严格 offline / dependency-verification strict / max-workers1 / no-build-cache / JDK17/API36，核对默认无候选模块、权限、构件、源及链接。各实验分别构建对应 locked Debug/AndroidTest，不混产物或锁；记录 APK+test 签名/安装回读；实验 release 任务拒绝。M6 独立 guard `python p0/verify_m5_apks.py --mode m6Lab --aapt <aapt>` 为历史实际入口；先扩展整合版 guard 覆盖全部隔离变体。跨 lane 的普通构建只需一次，不要无谓分别编三次|
|H4/P0 M5（Windows/AVD，阻塞保持独立）|05e scope、HC SDK、HcPages、账本或 shared auth 变化|严格 `-Pm5Hc=true :app:assembleDebug :app:assembleDebugAndroidTest :contract:test`，执行新事实三类 HcCurrentNativeLedgerTest/HcCurrentFactTest/HcFactFenceTest，19项逐类，不把合成 JSON 当真实 SDK。另保留原 05e fresh/seeded/denied/revoked、回补、墓碑和两次真实权限核对；专用全新冷 AVD 各4KB/16KB。冷 seeded 任何 gap 仍 RED，保留原诊断。若已通过合同和数据库，可并行 M6/M7，不等冷 gap 认识根因；不得启真实 SDK自动同步|
|H5/P0 M6（Windows/AVD）|06b 前台/存储、MemberGate、MainActivity 或 Gradle 变化|严格 `-Pm6Lab=true :m6CareLab:test :contract:test :app:assembleDebug :app:assembleDebugAndroidTest :app:lintDebug`；执行 `python p0/verify_m6_foreground.py --follow --adb <adb> --serial <已认定专用模拟器>`；M6CareNativeTest + M6FollowForegroundTest，4/16K各3+1，再重启A/B/A三检查。原已通过冻结合约不重复；新增实际熄屏/恢复/分屏/双语和外源引用拒绝，成员切换/撤权不共享数据。没有独立复测真实证据不能“完成”|
|H6/P0 M7（Windows/AVD；只合成）|MemberGate/MainActivity、M7Native/Gradle/模块变化|严格 `-Pm7Lab=true :m7Lab:test :contract:test`，`-Pm7NativeLab=true -Pm7Lab=true :app:assembleDebug :app:assembleDebugAndroidTest :app:lintDebug`。原实验撤权4/4 + UI5/5双页冻结证据保留；新整合树验证原成员 gate、撤权/延迟/异常封闭、错flag与默认权限缺席。先固定真实16KB harness、保留所有 identity guard；只允许明确专用 AVD，拒绝测试真实手机/无线蓝牙、不测真实配件|
|H7/P1 桌面（单轮 CI，后于静态审查）|CI整合 PR准备合并|一次真实五路：web-contract, rust-default, candidate-isolated, candidate-p4, release-verify，聚合 verify。Linux快速反馈不能替代；PR 绑定目标基线/merge SHA，检查各lane全部success/query，而不是旧main #29绿即算。发布标签完整Release与签名、清单/原始证据另验。此CI只覆盖桌面及其合同、不能充当上面 Android 合并验收；不为每个小文档或阶段不断手工重启五路|
|H8/P1 统一来源原生桥（后续专项）|H4/H5/H6 各独立保守门禁+H1；用户另批准具体真实采集授权|由独立原生 owner/加密账本提供稳定 subject/issuer/origin/id/revision、严格权限代次、游标/删除；UNKNOWN冻结精确对账；文件 bytes proof、真实格式和范围。不同 source 的同日/重叠事实不得累加或猜去重；原时间/原单位/原值和标准化层共存；无真实权限/证明一律 deny/unavailable。M6 只引用经验证存在且同成员、当前代次的独立测量/报告，不自行创建完成事实|
|H9/P1 端间对齐（后续专项）|H8 合格的新真实类型映射与授权；现有 M4/R3 合同|明确新协议版本能力协商、同版本两端契约、持久回执与失败恢复；真实本机及隔离手机/采集端独立程序，成员/账号作用域、撤权、重复与取消断连；桌面接收端与手机不同 DB。不扩 R0 v1；未验证类型默认不交换。H1 synthetic ACCEPT 不代表 H9生产合格|
|H10/P2 厂商/实体|每一家有官方渠道、账号同意、设备/地区/模型/OS审核及具体授权|当前国行OPPO Find N6、荣耀体脂秤（型号待用户确认）优先以官方兼容路径；保留既有华为健康配对，不重置设备；Apple Watch 使用频率降低，以可授权导入为主。OPPO中国版不假设等同国际 OHealth；行者/iGPSPORT先合法 FIT/TCX/GPX/官方导出。不做私有库、猜协议或不经授权上传。M7真实 BLE 在API36 proof缺失继续关闭，可独立推进其它明确许可路线|

### 验收执行纪律

1. 所有新测试只在相应独立候选中。沿用原 RED 及原通过分母；发现异常先定位根因，不跳过、不重标旧结果、不调低测试范围给绿灯。
2. 实施分两个交接批：先站得住独立原生 Android 与共享安全围栏（H0–H6），允许 M5 冷 SDK 与 M7 真实证明两个禁用功能明确保留；再做 H8/H9 统一管理桥接。D6/CI H7 可并行但不争占本机验收资源。统一来源及合同研究无需手机。
3. 全量合并前显式建立当前冻结树与源证据清单，确认 M5/M6/M7 同一主干的 `build.gradle`、`settings.gradle`、`MemberGate`、普通 APK 安全隔离、各独立验收结果；不允许因原来三分支各自绿而直接合入共同候选。桌面 main 保持 D6 产品信任与安装边界。
4. 对合并后的共享代码、实际被构建源和与历史完全不同的依赖保持新门禁；对完全不变的独立合同和 hash 已绑定构件引用原证据，无需反复执行同样的历史 build。任何未证的物理/原生/实际网络状态统一标“待验”，不混算日志行数或用例类型。


## 4. 23:08 后的结项复核补记（截至 2026-12-28 23:16:30 UTC+08:00）

**结论：可以冻结和交接本轮合成开发成果；不得把原规范的 M5/M6/M7 全范围、最新组合的原生验收或生产同步写为已完成。** 23:08 请求后按原 H0–H10 门禁定义复核。第1–3节保留原基线、历史失败与验收口径；其中涉及“当前”或“仍 RED”的叙述是该节记录时的状态，今晚新增证据从以下附表读取。与新冻结源码/构件不同的成功也仅保留为原版本证据。本附录只核对 GitHub 源码、冻结文档、负责人回报以及已有 CI 结果，未复跑 AVD、Windows、SQLCipher 或真实 SDK；不触发 CI 或交付。

### 4.1 最新版本、范围与证据区分

|对象|精确版本和核实内容|
|---|---|
|最终本轮 Android 冻结源|[`b860c3ea875f04a6625ca531ddfe22666f43a3bf`](https://github.com/ybochuan/HealthDesk/commit/b860c3ea875f04a6625ca531ddfe22666f43a3bf)，责任人报告 tree `0c348deace0292fcbea0868861bece63fd28c27c`。源 `87c3493` 合成 `80098c9` 与 `6219fac`，真实双父；本次远端 compare 证实 b860c3e 相对87c3493 ahead1/behind0，只增加 M5 test/Seed/guard/runner/说明7文件；对比产品父80098c9 ahead3/behind0，13个变化全在 M5/M6 test、p0 验收工具/文档，未换产品源码/Gradle/锁。**这是源冻结，不是该 SHA 已原生通过。**|
|统一来源新质量组合|[`f86611719c006665aa76f2d3c4000604153ae2de`](https://github.com/ybochuan/HealthDesk/blob/f86611719c006665aa76f2d3c4000604153ae2de/mobile/health-source/CombinedQualityReview.md)：原冻结12文件两支精确合成；109源blob/12jar校验；组合 V1 JVM37/37、M5冻结SQL探针12/12、M7→来源→P1/P2 8/8；两编译入口各34组输出不重复计68项；冻结 P1 Kotlin92、P2a107、P2b126和R0 oracle绿。Rust本轮未重跑；App/SDK接线未做。V1 UTC_ONLY、OFFSET_ONLY、IANA_AND_OFFSET 是结构证据不是授权，不补时区或把接收时间变测量时间。|
|六类型双语言冻结|[`1015013`](https://github.com/ybochuan/HealthDesk/blob/10150133290f2c69fe38ac3abed83a0539ee2b26/contracts/health-exchange-p2/COMBINED.md)：P2a Kotlin/Rust 各107、P2b各126、P1各92、P1b 17+5、旧R0全部实过，新增512B/2MiB/4096序列界限。P2a 4–9位UTC小数仅授权范围内 REVIEW；P2b 拒绝，不放宽，正式准入均三位毫秒。原单位、原decimal text、null/零、样本与序列/运动Session来源分开；生产发送固定false。|
|桌面只读承接|[`882d548`](https://github.com/ybochuan/HealthDesk/blob/882d548e14ddd4b3031a0cf38870a38db00dc416/contracts/health-exchange-p2/desktop-handoff/README.md)：7个冻结实际R0/R2 decoder、投影源码/夹具，旧6个+实际新拒绝4个+合成只读对账7个 Rust test，17/17。旧R0手录体重只允许 native device policy，新类型/未知版本/伪造scope/混合非法批整拒。真实R3/原生SQLCipher/同步未运行。|
|桌面最小原子承接|[`ed4adf0`](https://github.com/ybochuan/HealthDesk/blob/ed4adf0199c2ce5ae9242f03644d8a9e0f3437cc/contracts/health-exchange-p2/desktop-handoff/atomic-review/README.md)：对照真实 f0fdf66 的8个源码blob，SQLite3.55.0 两个 :memory: 合成库13/13；真实trigger ABORT/4故障阶段/一次授权stable partition跨gen/restore不恢复票据或grant。故意前移commit的独立mutation负控失败，证明能捕获错误事务顺序。**非真实 native、非SQLCipher、非产品ACK**。R2先账号reserve后成员commit跨库并非原子，残留reserve只能保护原目标、不能视为收据。|
|桌面 CI 与 M8 独立|主线仍 `f0fdf66`。PR18/run #30 [52310355969](https://github.com/ybochuan/HealthDesk/actions/runs/52310355969) 已实际完成失败：快检、web-contract、rust-default、candidate-isolated、candidate-p4 success，release-verify/verify failure。Release实际672通过、3失败、4忽略；独立 test-only `1f2d874` profile oracle27/27不等于Windows完整Release。M8负责人本地预验收 `484cd1a` 报告（本次远端未取到该commit）：9历史/current Debug app、54/54 ELF+ZIP16对齐，80098 ordinary 缺失、同包 versionCode=3且signer不一、无合法升级对；这些是静态预检非安装/升级。|

### 4.2 同一 H0–H10 当前结项门禁（非重编号）

机器可读快照：[p5-m567-closeout-status-20261228.json](p5-m567-closeout-status-20261228.json)。本表的“冻结合同绿”不表示相应生产功能开启；“历史构件绿”只属于列明的原SHA和签名；未获当前结果的门禁明确保持待验。下列入口沿用第3节的安全操作规程、专用合成环境与单worker；不要自行打开正在被验机代理独占的 AVD。

|原门禁|当前状态、实际晚间增量|下一步精确入口/通过条件|
|---|---|---|
|H0/P0 源整合|**源组成已冻，构件配对待验。** cf7d6b旧真实7/7正配置、15/15双flag拒绝、3/3错配置保留；87c3493 JVM撤权7/7、claim Python3/3、APK审计5/5、M6诊断7/7。b860c3e最终M5测试追加仅7文件，Python5/5、实际API36 Kotlin类型编译、JVM14/14，与App无产品差异。|在 b860c3e 实际工作树确认 commit/tree、clean/锁/SDK、产品与test独立SHA；由本机负责验受影响lane；`p0/verify_m567_configuration_logs.py` 配实际 Gradle task list 和退出码证据、`test_m567_foreground_claim_source.py`；普通和M4/M5Lab/M5Readiness/M5HC/M6/M7 mutually exclusive、候选release关闭，M7Native必须有m7Lab。对不变构件可按完全字节+签名证明复用，不用历史SHA冒充新构件。|
|H1/P0 共享合同|**独立冻结合同绿。** 1015013和f866117证据见4.1；Rust完整冻结双语言与f866本轮JVM不要混计。|合同变动才复跑`contracts/health-exchange-p2/check-combined.sh`、`python mobile/health-source/check-combined-quality.py --deps <冻结jar目录>`，严格原manifest/样本/权限窗/原值/版本/字节对账。当前Android引用还须实际 P2 source adapter+原生同成员契约接线；这属于H8/H9，不提高生产发送。|
|H2/P0 M7平台/共享授权|**平台合同绿，实际BLE禁止启动。** c09f31f 115 JVM+3 API36 类型/guard；新源claim撤权7/7；f866桥8/8。|冻结 `mobile/android/m7PlatformContract/verify.py --deps <锁定依赖> --android-jar <官方冻结jar>` 及新版共享 auth；`DetachedM7GattCallback` exact client/service/characteristic/attempt实例、source time+stable identity，API36缺可信 attempt-bound加密证明继续 `UNAVAILABLE_NO_ATTEMPT_BOUND_LINK_PROOF`。不得用 bond、广播、隐藏 API或合成信号代替；新APK撤权原生测试在H6。|
|H3/P0 APK|**多轮局部真实构建，最终组合受影响构件待核。** cf7d6b原四模式严格构建125 JVM，b1eda五lane实际strict/aapt（M5HC D8红），80098 M5HC修复真实65任务/官方aapt及签名通过；其app `d128501bff0147a80500376b527226eb6e982f065a957ef1c5c78e4720b467d2`、test `603b67fae0fc9773d709f3f04c6db2cf2b8212a8a58386581f056aba97e01ac4` 属原产品父而非 b860c3e新test。|按H0一次普通 strict build，分别构建必要 app/test，官方aapt读取APK本身：`p0/verify_m5_apks.py --mode <实际隔离变体> --aapt …`、`p0/verify_m567_hc_apk.py --aapt … --apk …`、`p0/verify_m5_readiness_apk.py`。核验SDK36/版本/签名、DEX、导出组件/权限、源隔离、候选release禁用、新冻结两个测试构件；普通当前版本缺失不借用其它签名的APK。真实安装回读属于H4–H6。|
|H4/P0 M5|**旧真实SDK冷成功一次，最终构件验收待做。** [U1法](https://github.com/ybochuan/HealthDesk/blob/fa9a3758ddeb101a30a49ec6a5fd0c4037d793af/docs/P5-M5-05e-HC-U1-cold-evidence-20261228.md) b7f4226旧构件在官方冷4KB正常UI授权，writer源首次可见、mode=all1/1、gap0；105→104+墓碑，原0/1234仍2 source-incomplete REVIEW（active=0），不代发值；两次旧pm-grant冷RED保留，夹具优先级注册假设有较强对照但不声称每个旧根因已证。caf9db2/旧cf7的16KB原生19/19是合成事实/SQLCipher，不是实际SDK读完成。|b860c3e新专用 `p0/hc05e/hc_final_ui_grant_probe.py --adb … --serial <named> --manifest <actual source-bound JSON> --evidence <NEW> preflight`；分别 HD05eFinal4K/HD05eFinal16K 官方API36 rev7、16K非compat精确状态。正常公开系统UI授权并观察writer priority-before=present再独立一次 `run --priority-before present --confirm-only-synthetic-normal-ui-grants`；新reader/test同签，4KB原writer，16KB通过`p0/hc05e/build.ps1`独立真实编译/签名writer。每端initial/delta各一次，保留原SDK及撤权，禁止pm grant、重复seed、填0或重排来源；另外按H4原三类 `HcCurrentNativeLedgerTest/HcCurrentFactTest/HcFactFenceTest` 当前受影响19个事实门禁。详 [final guard](https://github.com/ybochuan/HealthDesk/blob/b860c3ea875f04a6625ca531ddfe22666f43a3bf/docs/P5-M567-final-M5-SDK-cold-guard-20261228.md)。|
|H5/P0 M6|**原合成业务证据保留，最新两页待验。** 06e 四测量、06a睡眠/运动尺寸原各自冻结通过，dp/双语/分屏亦有独立旧证；cf7 16KB native17/17、前台RED。b1eda app与6219fac新test同签，443/443产品编译条目相同，真实冷4KB正常OS解锁+成员认证、1个JUnit前台通过、32/32诊断阶段（非32测试），四次Save各一次；旧失败不回填，不宣称业务界面锁屏耐受。|b860c3e最终 app/test冻结后运行 `-Pm6Lab=true :m6CareLab:test :contract:test :app:assembleDebug :app:assembleDebugAndroidTest :app:lintDebug`；4/16KB实际受影响 `M6CareNativeTest/M6MeasureTest/M6MotionTest/M6SleepTest` 和 `p0/verify_m6_foreground.py --follow --adb … --serial …` 32阶段及原1项断言、A/B/A、业务界面真正熄屏/锁→授权B空/A原数据保留；分屏/双语按受影响范围实证；既有合成PIN经真实系统UI，不额外Save/延时放宽、不抄历史的17或1。06b作息/提醒其它部分、06b1等未开发项单列。|
|H6/P0 M7|**合成解码/授权/隔离候选，最新两页待验。** cf7的16KB原撤权4/4+前台5/5是责任人精确构件报告；87c3493新JVM7/7，最新原生未完成；真实GATT不可用不等于业务设备接入。|b860c3e `-Pm7Lab=true :m7Lab:test :contract:test`、`-Pm7NativeLab=true -Pm7Lab=true :app:assembleDebug :app:assembleDebugAndroidTest :app:lintDebug`；专用4KB/16KB每页最新 `ExperimentRevocationsTest` 7（前4+新3）和5前台原生项，设备名/页/非compat/签名/回读严格；旧3506213脚本固定4K；独立新验机脚本 [6f41b29](https://github.com/ybochuan/HealthDesk/blob/6f41b292ce846b64938a1e43e0f95cc62663f7dd/p0/verify_m7_final_fixture.py) 已冻结，纯Python入场5/5，实际待验；按当前负责人专用4/16K身份、签名及回读执行，不替代旧脚本原证，拒绝真手机/真实无线电。07a实物F5、07b双桌面、07c体重业务同步、07d逐域都不能以合成结项替代。|
|H7/P1 桌面 CI|**RED。** [PR18 run #30](https://github.com/ybochuan/HealthDesk/actions/runs/52310355969)，四业务lane+快检绿，release-verify失败于真实zero-feature Release lib，672 pass/3 fail/4 ignored，聚合verify失败正确；`1f2d874` 修正debug正向夹具profile并增加Release拒绝负控，独立oracle 8组27/27，未跑完整Windows Release。|团队批准新候选后才完整跑五路+verify；实际Release lib/links/OCR/provenance/隔离WebView2 smoke不缺，保持默认关闭业务feature。**本工作不另启CI、不将oracle当真实门禁通过。**|
|H8/P1 来源→原生|**待实现/验收。** f866和P2合成语义过；真实App/设备不得仅凭测试标签授予权限。|按`mobile/health-source/src/main/kotlin/SourceTimeEvidenceV1.kt`、HcSdkEvidence/HcLedger/HcFacts/Owner gate和 P2b 明确真实来源承接接口，先建立逐类型 native 可验证 authority/issuer/origin/source instance/外部id+client/revision/原UTC+offset+zone/quality、授权范围/撤权/墓碑/增量游标；保留M7未可信设备时间与接收时刻差别、HRS RR和接触信息、离散血糖/CGM、运动连续样本独立。M6手录、复查不自动从外源生成完成事实。真机权限与模型另审。|
|H9/P1 跨端|**新类型未接真实端对端入库。** 882d548实际桌面旧R0拒绝新类型并测只读预览+17/17；ed4adf0 SQLite内存13/13是真引擎事务非真实SQLCipher。旧M4真实双设备LAN、M7业务同步未全验。|两侧应先建立各自独立持久 typed 事实与回执；新 wire版本能力协商、未知版本拒绝、receipt绑定 member/account/source/binding/generation，事实identity跨合法换代稳定，源修订不可猜，确认后单次消费跨generation。按`contracts/health-exchange-p2/desktop-handoff/check.sh`及`atomic-review/check.sh`作为前置，正式 native Accounts/MemberGate → typed staging → 原生同成员 SQLCipher transaction + durable receipts/恢复另实现。R2 route reservation只是持久意图不是ACK；锁后/撤权后提交若已发生，UNKNOWN并另授权对账；restore只保留历史不恢复绑定。实体LAN、断线/重放/撤权/取消/成员切换及两端读回核对通过后，才能逐范围开关。不得扩旧R0 v1或共享数据库；原协议仅原三类及专门手录体重路径。|
|H10/P2 厂商/实体|**按许可/证据逐家，仍关闭。** 当前国行OPPO/荣耀体脂秤及行者/iGPSPORT作为专项，实际权限和数据未取得；M7 BLE安全证明仍缺。|按原 H10 型号/固件/地区/SDK/官方文档与用户实际授权核验；荣耀旧配对保留，Apple导入保留，国行OPPO不得假设国际Health Connect兼容；行者/iGPSPORT合法FIT/TCX/GPX/官方导出优先。真实权限、原始数据、同步/撤权、非健康业务分类、真实必要实测与许可均需按范围独立验证。|

### 4.3 三端承接不可偷换

- **采集端**独立 adapter/capabilities/owner，负责合法源、时钟证据、质量与原始事实；未知或撤权时不可交付。即使未来是独立程序或 BLE/File/SDK路径，也不迫使经过手机。H8 尚欠真实源授权接线。
- **手机端**为独立 Android 程序，负责自身 member SQLCipher/操作revision/日志/授权/取消和明确本机显示。M5系统数据、M6手录及照护、M7 BLE各自入口/事实不互写，禁止低质量输入补值及跨源简单累加。没有新跨端授权则“仅本机”；不以候选 owner/合成时间或版本当真事实。
- **桌面端**为独立 Windows程序，能够单独读文件/手录和管理已有数据；正式迁移新增 typed表/独立review而不强塞旧 Entry/R0。账号/principal/member/device binding各自语义清楚，现有 native guard原则可复用但不能直接挪用R2/R3旧decoder/ledger projection/staging表；新的明确 schema 和备份/兼容拒写门槛先验。组内血压成对，体脂关联有证明，CGM/SpO2/运动多样本不拆成未经授权的孤点，不生成统计真值；原始等级、标准化派生视图和提交状态独立。
- **宿主对齐**统一的是字段、来源、版本、授权、时间与组原子含义，以及新的有版交换协议，不是同进程、共享库或隐式同步。真实 cross-device ACK 只能在两端对应协议与已核验持久化之后产生；所有本地 PREVIEW/SEEN/合成 ACCEPT/测试值均不能是生产 ACK。失败保留可核对历史，恢复/换代不自动授予 live grant。

### 4.4 阶段结项与 M8 入口决策

依据 [原P5 v1.5阶段表](https://github.com/ybochuan/HealthDesk/blob/b860c3ea875f04a6625ca531ddfe22666f43a3bf/docs/P5-Android客户端与桌面同步技术规范.md) 的 M5、M6、M7、M8 阶段表定义，区分“本轮选定合成功能收口”和“原里程碑所有功能完成”。此处不是压缩或取消原需求。

|阶段|本轮可归档|当前仍未结项／最终验收出口|
|---|---|---|
|M5 系统采集|05a–05d/05e 合成SDK状态、体重分页/增量墓碑、睡眠及步数来源事实的独立历史证据；U1原冻结4K正常UI冷SDK对照、旧组合16K事实19项及统一收集合同。|最新版H0/H3/H4精确原生与真实SDK双页待验，原步数source-incomplete仍review、旧冷失败保留。真实用户许可、真实设备来源稳定性及原M4真实LAN前置仍欠，不能宣称生产M5接通。新采集源接线通过H8/H9后按已验证源逐一纳入M8，而非全量启用。|
|M6 日常扩展|06e四项手录、06a睡眠／运动身体尺寸历史闭环、06b局部前台复查。合成源状态、独立 Room/SQLCipher、真实UI证据按原冻结构件归档。|最新版H5及共用H0/H3未完成。原规范06b作息/提醒未全覆盖、06b1用药与反应、06c1经期、06c2口腔、06c3饮食饮水、06c4生活指标、06d拍照/报告/06d1病程就诊复查、06f1–4私密/随访/生殖域及授权等，未取得逐领域原生结果，不划入本轮已完成。各域未获跨端能力的只本地，已验选定能力经M8签名/保全/隐私/可用性验证后分批交付，其他业务继续独立开发，不把M8当实现代办。|
|M7 设备与同步|标准 BLE 合成帧、来源/owner撤权、平台API36 类型/禁止激活门禁、原合成原生和UI。|最新版H6待验；07a真实型号/F5、07b双桌面F1/F2、07c体重真实业务同步、07d逐域扩展均未验；7项撤权和5项UI合成不等于连接到荣耀/OPPO/实体传感器或R3真实收发。真实BLE保持关闭，仅安全合成候选可冻结；H8/H9/H10各领域通过才允许新增M8交付范围。|

**M8 分批出场**（仅已实现且通过门禁的能力，而非全阶段“修不动推后”）：按原08a签名/升级/保全（同package、同证书链、versionCode递增、非空档案与HDMB/回退真实测试、不能用清库或卸载跳过）；08b对应Windows同源产物和H7完整Release另验；08c真设备可访问性、锁屏隐私、性能、故障/断电回退实证；08d T01–T11 按所选功能列实际结果/未测/关闭范围；08e SBOM/ABI/许可证声明、安全复核。选定范围的原生验收才算达标；未达标能力明确禁用、不能误删已有数据。先截住 H0–H6 当前一轮缺口，桌面H7独立；真机/OEM/H8/H9真实入库同步是另批有权限的工作。任何版本未获发布批准，不替换日用版，不宣告原规范的全里程碑或生产交付已结项。
