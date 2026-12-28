# HealthDesk 桌面与手机独立程序的数据承接、统一交换及验收专项（2026-12-28）

**状态：审查盘点与实施建议，非功能发布、非迁移授权。** 桌面主线冻结为 `60c81e0c5292b1539a0c7206244ca6dab2437584`。本文仅以该冻结 main 为父新增文档，下述各 SHA 都是独立参考候选，不整枝合入、不改变 R0 v1、不注册业务 IPC、不改变现有档案及默认行为，不修改任何 Android/Windows 源码。已经过隔离测试的候选继续保留；没有生产证据的路径仍为待验或禁用。

## 1. 架构决策：两个程序，合同对齐，不做主从

- Windows 桌面是完整独立的离线健康工作台，现有手录、CSV/XLSX、睡眠/TCX 文件、报告/OCR、趋势与备份继续使用；未来可自行合法接入设备、厂商软件或文件，并不要求手机作为采集网关。
- Android 手机也是独立的离线程序，有自己的成员授权、加密库、采集/录入、编辑和本地视图；手机关机或离线不影响桌面使用，桌面关机不影响手机使用。
- 采集、识别、规范化、成员持有、业务显示、跨端交换分别落实。**统一的是事实语义、时间/单位、来源身份、修订、冲突、回执及支持范围，不统一两个程序的数据库或强制功能和 UI 一致。**
- 两端通过明确授权的交换合同映射各自本地的数据，不共享实时 SQLite 文件、账号密码、SDK 凭据、私有接口、设备配对状态或成员会话；恢复也不自动恢复设备授权。
- 现有 M4/R3 是手机→桌面单向候选：仅提交及本批匿名回执，默认不监听，不能下载桌面历史、共享药柜、私密资料；真实家庭网络/实物授权仍需独验。桌面→手机及双向互通属于未来可协商能力，不预先开放或假设已实现。

```
  健康/运动设备、健康 App、合法导出、手录
      │                                  │
  Windows 独立 adapter/native owner      Android 独立 adapter/native owner
      │                                  │
  本地恒定事实/历史/加密账本               本地恒定事实/历史/加密账本
      │                                  │
  本地业务投影 / 独立 UI                  本地业务投影 / 独立 UI
      └──── 显式授权、版本协商、批次/回执交换 ────┘
              当前 M4 仅手机→桌面候选提交
```

## 2. 冻结证据与分支状态

| 参考对象（不同分支） | 已有证据与真实代码边界 | 仍不得宣称 |
|---|---|---|
| [main 60c81e0](https://github.com/ybochuan/HealthDesk/tree/60c81e0c5292b1539a0c7206244ca6dab2437584) | 桌面 Entry、Sleep、Activity、Report 等原生模型；R0 纯读取、R2/R3 账本/候选回执，MemberExternalHistory 现有页面 | 所有外部事实已纳入现有趋势、正式手机/厂商同步 |
| [05e b7f4226](https://github.com/ybochuan/HealthDesk/tree/b7f422619aef3fff37c2aed776514a12c32821ea) + [30d92ff](https://github.com/ybochuan/HealthDesk/tree/30d92ffcb4ea1db69ced1b533937889b47a8014c) + [冷启动诊断 811a5ea](https://github.com/ybochuan/HealthDesk/tree/811a5ea966c6f6ea411ba64431e8391298058ef8) | 实际 HC SDK 类型映射、实验账本、墓碑/授权窗；此前 SQLite 模拟5/5、直接 JVM5/5；今晚 Windows 原生56/56（账本7+既有49），合同46/46、lint 0 errors。专用合成 AVD 原 seeded 两次 RED，重启恢复后原断言完整复验通过；第二个全新独立冷 AVD 复现 gap=2，直接SDK确认两个合成分段已存在但无聚合，受控重启后恢复。30d92ff仅改中英缺合计提示及检查，文案5/5、AAPT 13任务通过，不改变聚合/权限 | 冷启动稳定性门禁仍 RED，尚未证实重启是根因或稳定修法；未验16KB、真实手机/真实健康数据/正式使用和恢复。既有单项/历史完整复验不能替代冷启动门禁 |
| [M7 2ee8091](https://github.com/ybochuan/HealthDesk/tree/2ee80914946f2d26746c0b0aae02f4e790fa50d9) + [fbbf9dd](https://github.com/ybochuan/HealthDesk/tree/fbbf9dd2287abab738f7daa1d753c7da5decef42) | WSS/BLS/HRS/HTS 合成 profile、独占 owner/回调身份围栏；此前云端纯 JVM63/63；fbbf9dd 今晚已在 Windows 实际 SDK36 构建候选及普通 APK，JVM合计104/104、Lint 0 errors/7警告，普通APK DEX无M7实现。候选仍只合成 | 真实 MemberGate 运行验收、BluetoothGatt、无线扫描/连接、系统权限/实物型号或真实记录收集尚未验；体脂 BCS、血氧、血糖未接入 |
| [vendor 3e09dc8](https://github.com/ybochuan/HealthDesk/tree/3e09dc8f993c1dae0963a740899824766f3e3aca) | Access/Pages/Facts 为 `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/vendor/` 测试源；交接记录 direct JVM/隔离 Gradle65/65，另有 Windows复核65/65（项目执行记录，未在本次文档任务中重跑） | 不是可调用厂商 SDK/API；V01 逐地区、账号资质、许可及接口、V02真实持久化/进程恢复、V03/V04真机尚未闭合 |
| [统一来源 7a7bc09](https://github.com/ybochuan/HealthDesk/tree/7a7bc09a9b31ee5997414bc3c2fae41c40139647) | `mobile/health-source/src/main/kotlin/Source.kt` 六指标，Reader/Binding/SelectedFile 质量与绑定增强；原依赖合成历史76/76、完整新源回归及18/18夹具SHA，R0 oracle；实际原生 owner、持久化及生产 provider 未接 | 血压/血氧/血糖/体温统一模型、真实 Android 数据库/provider、R0新增交换种类 |
| [sport 4a264f7](https://github.com/ybochuan/HealthDesk/tree/4a264f70f78c092baa9a9509d1561e4ea4c953e5) | Windows 实际独立 Rust/SQLCipher 候选11/11（真实 guard组件4、撤权3、原隔离4）+ contract3/3、OFF各0，schema4/4、fixture18/18；原生有限 FIT parser、正式代码中的 guard组件引用测试；docs/sport/sd02a-win.md 有详细证据 | 真实 Vault/ActivityEvent 产品接入、真实旧 EXE 拒写、+3200批准、完整 Windows 应用/备份、轨迹和真实设备 |
| [RB 0a1103b](https://github.com/ybochuan/HealthDesk/tree/0a1103b81600cb61aee8e039defa66318fadda47) | 真实 Accounts/Vault/旧 ActivityEvent 8项验收测试准备（`p1/core/src/sport/real_boundary_tests.rs`），仅 Rustfmt 静态语法与文档审查 | **未编译、未执行**；不能计入上条11/11或真实 Vault 通过 |

冻结核对路径：各链接使用精确提交；健康、来源、运动多个候选不可互相覆盖。当前 main 尚未整合这些 Android/统一来源/运动候选。本文没有独立重新运行上述原生测试。

## 3. 采集方式与真实来源承接

| 方式/提供方 | 当前可见的技术层 | 两端承接与后续核验 |
|---|---|---|
| 手机系统 Health Connect（HC） | b7f4226: `mobile/android/app/src/m5Hc/kotlin/org/healthdesk/preview/HcMapping.kt:15–104` 保存 SDK metadata.id / dataOrigin.packageName / clientRecordId / clientRecordVersion / lastModifiedTime / recordingMethod / device描述；`HcPlatform.kt:31–33,192–206` WeightRecord、SleepSessionRecord、StepsRecord/官方 Aggregate；`m5Lab/.../HcLedger.kt`实验原始账本、删除墓碑、版本/来源锚定 | 真实 SDK 已在专用合成 4KB API36 验证，仍存在冷启动日聚合缺口：811a5ea 证实分段存在但聚合缺失，重启后恢复，尚未确证因果，不将恢复计作冷启动通过。真实用户数据授权、可读类型/历史范围、16KB与实机仍待验。SDK 只有 offset 不推测 IANA；Mass inGrams 是 SDK 暴露的值，保留原浮点bits/十进制g，**不能声称秤原显示单位**。睡眠未知阶段不伪造；步数原段仅证据，今日/授权窗外无raw/count写入，不手动相加；闭日 aggregate 缺失区分gap/无记录，30d92ff明确不生成合计。桌面也有自己的采集路径，HC不成为桌面前置。 |
| BLE 标准 SIG 设备 | 2ee8091 `mobile/android/m7Lab/src/main/kotlin/org/healthdesk/ble/FixtureNativeBridge.kt`、`SigMeasurement.kt` 合成 WSS 181D/2A9D（体重）、BLS 1810/2A35（血压）、HRS 180D/2A37（心率）、HTS 1809/2A1C（温度）；fbbf9dd `NativeCallbackBinding.kt` / `NativeFixtureSession.kt` 绑定原连接/peer/client及原service/characteristic对象；`M7NativeEntry.kt`仅合成实验UI | 蓝牙名称、MAC、UUID、bond及回调成功都不是设备身份或业务授权，今晚候选及普通APK已实际SDK36构建、普通DEX无M7实现；未验真实MemberGate运行与GATT。先逐设备型号、固件、平台/加密与采样时刻证据；原始帧/单位/缺测保留；未识别单位/字段待核，不冒充现有kg或bpm。桌面 Windows BLE 如果将来实现，需自己的适配器和权限门禁，不依赖手机。 |
| Huawei 运动健康、OPPO/OHealth、HONOR 健康/Wear | vendor 3e09dc8 测试目录 Access.kt/Pages.kt/Facts.kt；统一 7a7bc09 `Source.kt` Huawei、Oppo、HonorHealthSdk、HonorHealthCloud 明确 UNAVAILABLE，许可、地区、指标/操作/能力受限 | 先查官方 Health Service Kit/Health Kit/开放平台等当前地区、授权、审批、保留/跨端转交规则。国行 OPPO Find N6 的地区/App 版本、是否能够通过 HC 导出必须实机确认，**不能拿国际版机制代替国行**。荣耀体脂秤具体型号/固件尚未确认，保留其已能使用的华为健康配对，不擅自重置。品牌不是传输协议，也不是身份。 |
| Apple Watch / Apple Health | 用户现在很少使用 Apple Watch；现有统一来源只预留苹果相关路线 | 次优先。合法 Apple Health 导出可作为独立文件路径评估；不以普通 BLE 承诺 Watch 全量健康同步，无 iOS/实际导出证据不自动读取，不要求为桌面使用必须配 iPhone。 |
| 运动设备/App（行者、iGPSPORT、骑行码表、跑表、心率带等） | 7a7bc09 统一合成 EXERCISE、U07 运动文件/行者 JSON/FTMS等有限子集；4a264f7 Windows FIT 合成 parser/ledger，均非生产设备接入 | 优先用户合法 FIT/TCX/GPX 导出离线导入，行者、iGPSPORT 正式接口逐家验证后才开；未知云 API/私有登录/令牌、Root、私有库或猜协议不使用。设备数据若有精确字段，两个程序都可通过各自适配器成为采集者。 |
| 用户选定文件、桌面手录、报告/OCR | 7a SelectedFile.kt 验实际 bytes SHA/单票有界解码合成 proof；main 桌面 Entry、CSV/XLSX、睡眠 CSV、TCX、PDF原件/报告候选与人工复核；Android M2 现有手录体重 | 两端本地操作均可独立产生可交换事实；仅合法文件、显式选择和确认，原始来源/摘要保留，不沿用假身份。原始附件另有权限和合同，不随任意健康事实自动传输。 |

**用户优先级（已明确设备事实）：** 先验证国行 Find N6 可用的 Health Connect/OPPO 健康官方路径及现有华为健康中的荣耀体脂秤；具体型号/固件由本人提供再查，不破坏现有配对。其次真实运动数据用户主动导出（行者/iGPSPORT 等）及标准设备；Apple Watch 已很少使用，不是当前实施阻断条件。桌面独立采集可并行评估 Windows BLE、合法文件及官方 API。

### 开放平台与同类项目周报的核验方式

每家平台按 日期、地区、App/SDK版、账号资质、官方文档/API/SDK、具体设备型号、可读/写指标与字段、单位/时间/身份、增量/分页/删除、用户授权/撤回、留存与转交许可、实机复现、风险/禁用原因逐行验证；分“文档存在/合成规则/官方许可/真实调用/实际两端对账”，前者不推导后者。华为、OPPO（国行与国际）、荣耀旧/新 App、Apple、行者、iGPSPORT 单独列项；BLE SIG 型号支持表也单独核查。参考既有仓库 [统一来源 README](https://github.com/ybochuan/HealthDesk/blob/7a7bc09a9b31ee5997414bc3c2fae41c40139647/mobile/health-source/README.md) 的开源项目取舍（Gadgetbridge、openScale、Open Wearables、Nordic BLE等）；只参考公开设计，不复制受不同许可约束的实现，不引入服务端或改变现有技术栈，不把开源许可推定为厂商数据访问权。

## 4. 逐数据类型双端本地业务与交换状态

口径：**现有本地业务**仅指冻结源已经声明/实现的业务路径，非日用安装/version 证明；**实验**为隔离候选；**未覆盖**不等于设备不支持。两端不必具有同款图表和业务操作，只要求声明可消费的事实语义及拒绝理由。

| 数据类 | Windows 本地业务（main） | Android 本地业务/采集（独立候选） | 当前交换与最小补齐 |
|---|---|---|---|
| 体重 | `p1/core/src/lib.rs:143,226–256,834/842` Entry、手录/CSV/XLSX；`daily.rs`编辑/撤销历史；`p1/web/src/model.ts:1–7,47`、Trend.vue、Desk.vue:197/297 日趋势，按记录自然日和偏移排序。同值同分钟不能视为相同原事实 | b7f4226 `mobile/android/app/src/main/.../DailyWeight.kt:52+,WeightRepository.kt,WeightProjection.kt:5+,WeightUi.kt`，WeightTables.java revision/schema/单位/操作/来源、自有Room手录历史与投影；WeightOutbox.kt:15+ 独立授权及回执键；05e HC体重仅实验；M7 WSS 合成 | R0 wire支持g/kg精确原值与毫秒、含 `android.manual.weight` 的单向真实产品路径候选，**其余真实来源未开放**；桌面外部记录/回执未写入 Entry。旧Entry最多6整4小数、分钟和固定kg；R0精度较高、未知时区也许可，不能截断/补时区冒充原值。先只读有效投影，业务显示差异注明。 |
| 体脂/体成分 | `body_profile.rs:7–14` BodyProfile仅sex/height/chest/waist/hips，非体脂；现无体脂趋势 | 7a Source.kt 有 BODY_FAT_PERCENT/BodyFatPoint 和可选 measurementGroup，仅JVM合成；M7当前无BCS真实/合成接入 | R0拒。vNext 独立BodyComposition observation；体重/体脂同次可关联不同事实，不塞旧BodyProfile或把百分比当重量；后续其余肌肉等需明确单位和定义。两端各自决定页面。 |
| 日总步数 | `ActivityOverview.vue:19,50,80`及 `activity.ts:79` 仅运动步数；`messages.ts:356`明确不并入全天步数，无全天总量业务表 | 05e HC官方闭日 Aggregate及源 App、自然日、未知/gap裁剪，合成 API36 实际 SDK 冷启动聚合 gap=2 门禁 RED，重启恢复但非冷启通过；真实手机仍待验；统一 DAILY_STEPS 有单来源闭日唯一性/跨页冲突拒绝 | R0 `daily_steps` 仅fixture合同，真实来源未启。新增DayAggregate+独立全天步数有效投影；冻结IANA区/本地日、23/25小时及缺测/部分日；不同来源不要加总，主来源显式选择。 |
| 睡眠场次/分期 | `sleep.rs:39/74` night/nap、分钟起止与note，`sleep/sources.rs:6,28` CSV 来源只记录起止/来源，附加/选择/撤销（非睡眠分期），`SleepPage.vue:25`、`sleep.ts:56`按结束自然日 | 05e HC SleepSessionRecord+stages映射（不认识分期不猜测）；统一 SLEEP 合成 | R0 `sleep_session` 支持毫秒区间+nullable stages但当前fixture。场次需明确night/nap与实际UTC映射，保留分期的独立coverage/缺失；旧手录/导入重叠审查，不直接加时长或覆盖。分期图可分别新增。 |
| 离散脉搏/连续心率 | `Entry.kind=pulse`，bpm单次读数与Trend；旧趋势非采样曲线 | 7a PULSE 合成、M7 HRS 合成；sport FIT 可从合成帧读HR samples；HC目前只读三型，未接 HeartRateRecord | R0拒。离散/静息/运动/连续/聚合各自语义；vNext Observation/Series，原时点/样本单位/质量/覆盖保留，只有明确离散读数可映射现有趋势，不能把连续流逐点冒充手测。 |
| 血压 | Entry `bp` 两值mmHg、left/right/unknown，Trend 双曲线 | M7 BLS 有合成帧解析；7a统一无血压数据型；无实际原生接线 | R0拒。vNext同次 SBP/DBP 组成对，来源样本还可有脉搏/用户确认上下文；缺一分量不补0、部位/场景不能伪造。 |
| 血氧 SpO2 | 无主业务kind/趋势（报告可见原报告文字，但不是实时探头） | 7a 和 M7当前均无统一/实物接入 | R0拒。vNext 新 % typed Observation（不同氧合概念不混同）、质量/部位/测量方式/状态及趋势；不作诊断、不自动插值。 |
| 血糖 | Entry `glucose` mmol/L、fasting/after/unknown，手测趋势；报告LabRow不同业务域 | 7a统一类型尚缺、M7未接血糖；未验实际手机本地读写 | R0拒。vNext保留原测量样本、原单位、上下文，转换需要已验证规则且原值不动；离散血糖/CGM连续样本、HbA1c报告不合并成同一种测量。 |
| 体温 | Entry `temp` °C，无部位上下文 | M7 HTS 合成帧；7a统一尚无体温；未验 Android 本地体温业务 | R0拒。vNext 明确部位/方式/原单位及时间；旧Entry是窄显示模型，复杂来源保留完整原事实。 |
| 运动场次/速度海拔/运动传感/轨迹 | `activity.rs:12,85` 手录/TCX、分钟起止、公里/运动步数；`activity/tcx.rs:255` 附加/选择/撤销、原精度与重叠；既有 ActivityPage/Overview；4a sport test-only FIT摘要及HR/cadence/power样本/分块/回执 | 7a EXERCISE、U07有限合成文件/运动云数据/设备度量；未接真实 Android 运动业务及持久化 | R0拒。独立 vNext sport 场次、来源/版本、圈/区间、精确比例与series chunk；真实 ActivityEvent/manual/TCX统一旧回放前不准写新schema。轨迹位置在4a parser明确拒绝，需新坐标/时序/分块/离线显示与单独授权；不能把地图或原始位置默认为交换内容。 |
| 原始文件与报告 | `reports.rs:5–25,70` 加密PDF原件8MiB及LabRow原名值单位range/flag，人工确认、LabTrends；CSV/XLSX旧Entry仅source标签，TCX保存来源规范化事实，不等于原件；4a保存hash/事实分块，未持久原FIT bytes | 选定文件路径有合成SHA/proof、原生合法文件接入仍待验；手机是否具有报告/OCR完整对应业务本次不推断 | R0 identity 可 `file_sha256 + locator`，只含引用不是附件正文。vNext附件独立 manifest/hash/size/codec/chunks/授权/保留期，默认不传PDF、GPS、原录音/照片；报告/OCR核对结果不自动等同设备测量。 |

## 5. 为什么不能把 R0 v1 当万能接口

主线 `p1/core/src/ingest_contract/r0_shared.rs:27,50,285,318,324,341,420` 仅允许 `weight / sleep_session / daily_steps` 三种严格 payload；仅 `upsert`，固定 schema_version=1、命名字段与类型、2 MiB/100事件、精确原数、时间字段UTC/offset/zone。常规解析命名空间只 fixture.scale/sleep/pedometer；设备例外 `android.manual.weight` 仍须device_bridge + external_id + reliable revision + weight + 明确zone/offset；`r3_delivery.rs:200+`检查实际grant、指标、source instance、捕获方式/成员模式和有效窗。因此**只有真实 Android 手录体重是该版本现有正式业务方向的候选，睡眠/步数等仅协议/fixture能力，不推定已实际交换。**

主线 `ingest_ledger.rs:19–22,288–297,369,481,539/558,691`：R2/R3 对事实、回执及完整链有持久保存，写 r2_receipt/r2_fact/r2_head，而不是 measurements/sleep_events/activity_events。R3事实按native binding partition、namespace、instance、wire identity隔离，receipt另绑generation。历史 `history` 是所有事实版本seq分页，不是最后有效态；`MemberExternalHistory.vue:53` 是独立查看及回执，`Desk.vue:197/297/461/1224` 的业务视图仍来自本地 Entry/Activity等数据。不得把 receipt accepted 算作业务趋势、把 DeviceOrigin transport partition 当可跨设备的全局身份、把 fixture 名字换成vendor或靠JSON扩字段绕协议。

P1 另有独立任务已形成三型只读共享合同/黄金向量与有效业务投影接口初版，Kotlin与Rust各51/51，当前仍在复审，作为独立候选（尚非生产/最终定稿），**不改现有 R0 解析/已冻结数据、不是 IPC 或数据迁移授权**。若事实精度/时区/身份不能合法表达，返回明确 REVIEW_REQUIRED 或 UNSUPPORTED，并在原始本地保存已授权事实；不以最接近字段“降级成功”。

## 6. 未来版本化交换合同（vNext，编号待定；设计提议）

两个应用保留自己的物理库与领域模型，各自实现以下逻辑能力，并按版本和本地支持情况协商。采用现有 Kotlin/Room/SQLCipher 与 Rust/Tauri/Vue/SQLCipher；不增加服务端或统一数据库。

### 6.1 事实模型与身份

- Capability 协商：`schemaVersion, payloadType, metricKind, units, precision, timeBasis, projectionVersion, size/codec, direction, attachmentPolicy`；列出能发、能收、只保留、可业务投影及禁止。默认禁用未核验能力。版本未知、字段未知、未授权方向直接拒绝，不静默丢字段。
- 事实信封（逻辑字段示例，不是现有 wire）：`originProvider, issuer, sourceInstance, originExternalId | (fileSHA256, locator), metricKind, sourceRevision | unknown, localOperationId, baseRevision, action(upsert|tombstone), rawValue/unit, normalizedValue/unit(optional), conversionRuleVersion, time(UTC, offset, zone|null, precision, originalTimeBasis), quality/coverage, measurementGroup, sourceTrace`。离散 Observation、DayAggregate、Interval/Stages、ExerciseSession/Series、Attachment 分类型；保留来源原文本/缺测、原始时间和真实身份，投影标记舍入/推导，绝不把投影冒作原始值。
- 源 App/设备真实身份证据由原生适配器确认，不接受 renderer 托报、网络回调“重标当前设备”、仅UUID/品牌名/时间数值等。源与凭证分离；同源可靠ID是同一个事实，传输 binding、generation、当前会话是授权和回执证据，不作为跨端全局事实ID。不同可靠来源不能合并；同一供应商在两端的获取ID不一致时，提示可能重复，除非正式来源证明并经明确本人/成员授权，否则保留各事实并由用户选统计主来源。
- 两端各自的 account/member ID 不假设相等，配置独立成员映射（已获授权的安装实例/主体/来源/metric范围/direction/期限/代次），仅 native owner 从当前有效成员产生本地目标授权。SYSTEM采集不得跨人物贴数据；代录仅在明确目标授权范围。私密域、共享药柜、联系人、凭据及未经单独允许的附件不自动纳入同步。
- 来源修订与本地业务修订分开；同可靠版本+相同digest幂等，同版本不同digest/较老版本、不同client ID或同态编辑冲突不得自动覆盖；明确 tombstone 保留审计，null/失联不是删除，不因撤权清历史、不复活旧删除；原版本丢失则待核。并发两端编辑用共同祖先版本/operation和冲突审查，不采用“最后到达覆盖”。源trace用于未来获准双向同步时抑制回环。

### 6.2 交换生命周期与业务显示

| 逻辑操作 | 原生工作与返回 |
|---|---|
| readChanges(cursor, capability) | 在已授权来源/成员/范围内，固定 snapshot 或可靠增量游标，逐页限制数量/bytes；保留原 ID、版本、删除证据，授权失效停止、游标过期明确 rebuild；无记录不生成0 |
| preview(batch) | 本地 native 核对来源、完整事实及hash、类型/单位/时间、成员映射和当前账本；有界内存票据、读取前后验权，等待显式确认，零业务写；跨成员不得同票 |
| confirm(authority,operationDigest,expectedRevision) | 只使用已冻结票据与当前成员原生权限；在单一成员 SQLCipher transaction 内重读真实有效 ledger/业务 revision，原事实/关联及回执原子提交；不调用旧 save_activity/change_tcx 导致嵌套交易，不用两个数据库冒充原子；提交前、交付前再验同一 authority |
| reconcile(batchId,digest,scope) | 原请求只读对账，exact replay 返回相同 durable receipt；未知提交状态冻结盲目重试，跨成员/代次/不同请求拒绝；提交后授权失效不交付结果，但日后同一合法成员可以只读核账，不重复写已落账事实 |
| readEffectiveProjection(metric,range,cursor) | 在原账本完整链及当前权限通过后折叠最新合法来源版本；用户选统计来源/解决冲突；保留日界和未知态，提供独立可用性与来源/更新时间，不把接收成功等同 trend更新 |

状态需可辨认：本端采集/录入保留、暂存/待审核、拒绝/冲突、待传、提交未知、已持久接收、已业务投影、不可表示/未支持、旧快照/部分覆盖。发送端“是否提交成功”只由匹配回执确认；接收方“是否纳入趋势/页面”独立报告。锁定、切人、恢复、撤权、上一个页面的迟到响应必须终止旧交付。原生核心不接受 caller提供的任意 path、SQL、业务身份、派生摘要或随意 URL。现阶段这些均为建议接口名，不代表新增 IPC。

### 6.3 原始附件及医疗标准映射

- 文件摘要与原件不是同一件事。来源文件由用户明确选择，原生以实际 bytes hash/长度/locator 和解析版本绑定；附件需独立 capability、大小上限、MIME/真实格式、分块校验、隐私/许可/保留期与撤权策略；只交换确认的许可子集，未声明或容量不足时完整拒绝，不截断制造有效事实。报告的 reference range/flag 是原报告标记，只读展示，不自动判读、不改变历史、不借用报告推断运动/健康设备数据。
- 互操作外部映射只参考 [HL7 FHIR Observation](https://hl7.org/fhir/observation.html) 的 code/有效时间/数值/分量/缺失状态、[LOINC](https://loinc.org/about) 的测量概念标识、[UCUM](https://ucum.org/about) 的单位代码语义。保留 HealthDesk 版本化原始事实模型，mapping 可选、显式且版本固定；未知/多义项目须确认。FHIR 不是本次网络协议，LOINC不证明设备精度/报告诊断，UCUM不是自动转换或医学解释权。运动轨迹与设备私有值可能无标准一一对应，保留原含义。使用、更新或分发术语数据前另核许可与署名，不复制外部实现或引入FHIR服务端。

## 7. 分批实施与验收矩阵

只在独立候选做每个阶段可复现验收，用户授权/标记迁移/真实设备/真实网络/生产打开均另设门槛。D6 编译优先，本盘点不触发任何重编。

| 里程碑/优先 | 主要工作 | 可执行通过条件（已验子项见证据；完整门禁尚未关闭） |
|---|---|---|
| P0 约定与盘点（本份） | 两端独立，逐来源/逐指标、R0隔离、方向/权限/来源身份/精度冻结 | 每条能力有明确证据层、支线SHA、业务显示与交换状态；main/默认未改 |
| P1a 三型共享黄金合同与只读投影（另行独立候选，初版双端各51/51，仍复审） | 现有 weight/steps/sleep 的事实、完整时间与原单位、null、未知IANA、精度、latest effective状态 | Kotlin与Rust共 golden；旧 R0 IANA 2026f、10 projection/26 invalid/18 raw+5 wire/7 sequences 30 attempts 全保留。重量g/kg精确值、超过旧小数/分钟精度→保留/待核；步数 DST23/25h、跨日、缺合计/无记录/真0；睡眠分期不重叠/空/未知、原自然日；历史多版本只显示已选有效值。两端只读投影、无旧数据写和新 IPC。 |
| P1b 原生采集与权限持久化 | 05e原生56/56及既有合成4KB SDK验证，冷启动聚合仍RED；16KB、权限、Room/SQLCipher跨进程、账户成员完整门禁；M7 SDK36构建已验但MemberGate实际运行/GATT仍待验，默认无权限、具体设备；两端各自本地文件/设备/API适配 | 4KB/16KB API36、国行 Find N6及合法设备真实授权，撤权/关闭、屏幕/折叠/失焦/A→B→A、旧callback/原handle、失配/超限/未识别单位；权限失效、版本冲突、删除墓碑恢复、合法分页/旧页拒绝、断电/进程重启原始事实和账本一致。华为/OPPO/荣耀等先官方许可与逐家版本/操作核验，未通过继续默认禁用。 |
| P2 新指标合同/各端业务映射 | BodyComposition、BP、Pulse/Series、SpO2、Glucose/CGM、Temp等各自 typed payload 与页面，不改变旧 Entry 成功语义 | 血压两值同次与缺一值拒核、体脂独立%/测量组、SpO2未知/质量、血糖原单位转换与raw保留、温度原部位/单位、pulse/连续/运动分离；合法离散可映射Trend但保留来源/精度。在真实两端 SQLCipher 中校验revision/operation/member及回执至少一组正/负；不通过则仍只读或不支持。 |
| P3 运动工作台及用户文件 | 4a后继真实 RB 边界、原生 FIT/TCX/GPX有界解析、正式 ActivityEvent 同事务/旧manual/TCX回放、专项摘要/series/图表，轨迹与附件另审 | 4a已验隔离11+3分开计、0a真实RB8项待执行；使用精确commit的实际Windows lib及完整应用feature/default；真实Vault、同成员双连接/跨进程、冲突、pre/post commit fault、原子账本/回执、TCX attach/select/Undo 与手录重叠、4096点完整、不截断/错hash拒、旧EXE/备份恢复、+3200另批准；Android真实候选解码/本地库/图表对账。GPS需逐点隐私与离线图验收，附件分块/hash/容量/保留策略单独验。 |
| P4 先可靠单向，再扩充可协商方向 | 完整 M4/M3 真实候选，手机/桌面独立录入和采集；先授权范围内手机→桌面，后续用户另批准再开反向/双向 | 两端网络关闭仍能查/录本地；初次映射无跨成员、本人/代录正确、可拒绝；断网/取消/重复提交/ACK丢失/未知提交只读reconcile不重写；receiver投影与回执分开对账。实际真实设备和合法范围逐指标证明；将来双方并发修订冲突、删除不复活、去回环、A→B→A不串成员；恢复需重新授权。 |

### 7.1 系统共通发布门禁

- 真实 source adapter、实际原生owner、加密账本、真实授权和预设权限的正负控制；独立合成测试或模拟器单项通过不能代表实物兼容或产品级交付。显式保存构建版本、commit、锁依赖、日志、测试数、样本、APK/EXE/manifest摘要，区分“源代码存在/静态/隔离native/实际应用/真实设备/双端业务对账”。
- 旧 schema/真实旧EXE 拒写及单成员和家庭备份/恢复，默认功能围栏、失败回滚和原数据不受影响；+3200 仍未批准。原生实际 Windows、完整默认/候选 feature 组合、手机真实 API36、应用UI读代次、访问权限、性能/内存/大文件和离线恢复均须独证。
- 任何无法无损表示/来源不明/地区许可不明/权限过期时保留其本端已合法取得数据并提示待核；不能为同步而自动修改真实历史、开放新接口、启用后台、读取他人数据或重置设备。先稳定有证据的通道，再扩展方向和来源，业务外部页面仅按实际可用程度显示。

**验收结论：** 统一合同应让数据在权限与语义一致时跨端兼容，但不让一个程序成为另一程序的必经依赖。现有手机→桌面的真实业务方向候选只覆盖手录体重，外部记录/回执不是桌面业务趋势；其他指标与反向同步按版本能力、源证据、两端独立映射及上述门禁逐批推进。
