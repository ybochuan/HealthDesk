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
