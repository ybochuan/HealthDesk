# M5 05e 冷态 SDK 聚合缺口：正常授权与来源优先级专项（待验，不改产品）

2026-12-28；原冻结 `b7f422619aef3fff37c2aed776514a12c32821ea` 与诊断 `811a5ea966c6f6ea411ba64431e8391298058ef8`。组合 M5 原生19/19只证明 SQLCipher/JSON/租约等合成用例，**原真实 SDK 冷态 aggregate 稳定性门禁仍 RED**。此次研究不运行 AVD/ADB、无需实际健康数据、没有重启、seed、生产语义或权限改动。

## 关键发现：强证据指向合成夹具的授权路径，与已知官方限制高度一致

|官方来源（直接证据）|相关事实|对原 05e 解释与局限|
|---|---|---|
|[AndroidX 官方提交 8a8a2c465a76980b5aeaa9153e57f8aedd9a40cc（2023-12-12）](https://android.googlesource.com/platform/frameworks/support/+/8a8a2c465a76980b5aeaa9153e57f8aedd9a40cc)|提交说明：“when permissions are granted via GrantPermissionRule, the module doesn't add apps to the priority list.” 聚合测试因此被忽略，对应 b/314092270。|我们的合成 `check.py` 使用 Android 包管理器直接授予权限，而非 Health Connect 系统授权流程，属于同类风险。但不能仅靠 2023 提交断定当前 API36/extension17 镜像实际实现。|
|[AOSP CTS TestUtils @898db327…，setupAggregation](https://android.googlesource.com/platform/packages/modules/HealthFitness/+/898db3279ba8f63d4c9a6cd18905b7f121948f3e/tests/cts/utils/HealthConnectTestUtils/src/android/healthconnect/cts/utils/TestUtils.java#825)|官方 CTS 说明测试权限在安装时授予，未经过本来会注册来源优先级的 Health Connect 路径，因此测试需另做优先级初始化。|这是夹具初始化的明确差异，不是生产授权的推荐办法。本项目禁止照搬 CTS 特权机制、额外医疗记录或私有状态更改。|
|[AOSP CTS HealthPermissionCategoryPriorityTests @8d79b940…](https://android.googlesource.com/platform/packages/modules/HealthFitness/+/8d79b9403cee11fdd9d2bea173adff0edb6bec13/tests/cts/src/android/healthconnect/cts/HealthPermissionCategoryPriorityTests.java)|该官方测试预期通过 PackageManager 授权时，初始优先级列表仍为空，并再次注明 b/314092270。|与原来 `adb pm grant` 路线的对应比一般“延迟索引”猜测更直接。|
|[AOSP HealthConnectPermissionHelper @ecaf402de](https://android.googlesource.com/platform/packages/modules/HealthFitness/+/ecaf402de/service/java/com/android/server/healthconnect/permission/HealthConnectPermissionHelper.java)|公开源码说明 Health Connect 自己的健康写权限授予会进行来源优先级维护。|只能作架构证据。不得由 HealthDesk 或测试用特权调用此内部路径，采用真实公开系统授权 UI。|
|[Android Developers: Read aggregated data](https://developer.android.com/health-and-fitness/health-connect/aggregate-data)；[Android Help: Manage your Health Connect data](https://support.google.com/android/answer/12990553)|Activity/Sleep 聚合依据用户选择的来源优先级进行去重；官方帮助还明确被移出来源的应用仍可写入，数据却不进入聚合总量。|直接解释“读取原 SDK 分段存在但默认聚合没有值”在公开模型中如何可能；不证明旧测试的 writer **当时实际**不在列表。只有用户可调整来源优先级，应用不能替用户改变真实账号设置。|
|[Android Developers: Track steps](https://developer.android.com/health-and-fitness/health-connect/features/steps)|设备自带 step counting 要 Android14+ / SDK Extension20+ 等条件。|原诊断 SDK36 extension17，而且两个原分段已核实出自合成 writer，因此传感器、SPN或自带步数不构成目前失败的必要解释。|

[Google Issue Tracker b/314092270](https://issuetracker.google.com/issues/314092270) 页面本次不可读取完整内容，不假定其关闭、修复版本或当前平台状态。另一 TODO b/361297592（[AndroidX 聚合测试源码](https://android.googlesource.com/platform/frameworks/support/+/e86cc63ea5924dd94a678c169f86e937a4c5c46d/health/connect/connect-client/src/androidTest/java/androidx/health/connect/client/impl/HealthConnectClientUpsideDownImplTest.kt)）针对其他支持性测试，不能混作本次缺口原因。

**结论等级：高可信的测试夹具优先级未注册假设；不是已确定当前镜像的内部根因。** 尚未读取当时公开来源优先级界面，也没在同一条件下试过正常 UI 授权。重启前后时间、权限和服务同时变化；不能称“已知重启修索引”或“已修复”。

## 原始冻结日志复核

冻结 SDK `androidx.health.connect:connect-client:1.1.0`（`mobile/android/gradle/libs.versions.toml`；AAR SHA256 `ce1601af0ef671ec6a76b0f29d2af22acc578e408c7107d08ea23067d3822593`）。`HcPlatform.read` 对七个完整自然日以实际 UTC 起止 `TimeRangeFilter.between` 调 AggregationRequest / StepsRecord.COUNT_TOTAL；不自行汇总。原 `p0/hc05e/check.py` 的 grant/revoke 由包管理器执行（原文件 SHA `8db1759dfb1d5e75d892242e33fe92652a35ed9a69a1d7cc70f8f6fa99d17d20`）。第二冷 AVD 的副本 `check-cold.py` 只改独立 AVD 名与端口，实际 SHA `a953f5e86e95414c9a38920e1fbd93d35a6011b2305f6b21319db1aa41cde1e9`，再次直接读文件与之前记录相符。

|原日志（重复只读）|事实|
|---|---|
|第一 AVD fresh SHA `77344bdbe2e7d7487b5c0750dae513c5ac6f27e192cc8f6ebe21548874a979d0`|denied 与 fresh 通过；fresh 测试是**预期 gap2 的诊断路径**，不是原稳定性门禁。|
|第一 AVD seeded SHA `1d0af94716c375496f08b44914930cd17cc534120c03363145e7b8019e6072d7`、历史 retry SHA `6c152515a97108e2f1ac83a33558430df3ac5ebe45990b4867cd92559d9d61bb`|HcEmulatorTest.kt:121，均 expected0 actual2，delta 前失败；本轮禁止重做、禁止无限重试。|
|第二全新 AVD seeded SHA `20cb844b784f2c6ddb3320a0b585d3395aa142f7b84130afd1630ce558ebb914`|2026-12-28 11:13:07.713 UTC，再次同样失败。|
|第二冷 SDK 诊断 SHA `a12231b845613375d5b688c3dc42c7d6cdee8a7a2bf0fc888f5726ebe9499444`|11:13:37 UTC。前7至前3日逐日 raw0/metric absent；前2日及前1日各raw1，默认/已知 writer 过滤均 metric absent、sources0。|
|第二历史重启后诊断 SHA `6c136c8fcb7a574d5fbbd19078de2cc63ff2c3407b8113e39bf8b2451b6d17c`|11:15:45 UTC。前两日 raw仍各1，两查询 metric present、sources1、writer true，未再seed/未delta；此前撤权且重启后仅READ_STEPS恢复。|
|同一时间线 SHA `226f7e3ad48c9255b1793510dbaa94ad00c477bd4a4cb5d729bb4427709fd608` 与摘要 SHA `aea459ba3bb92501a77830e050b09790aee1eb23f929d5a779733f18d415839a`|独立镜像均 API36 x86_64 4096字节页；第二冷诊断 extension17。证明同一合成 fixture 曾在不同平台状态获得不同 SDK 响应，仍未区分权限注册与时间/服务条件。|

原 writer 的 seed 固定为昨天/前天两条 StepsRecord（synthetic 1234 和 literal0），不是实际计步传感器，也不是私有协议。原诊断不经过 HealthDesk 账本，SDK 原分段/来源已核验且按 writer 过滤仍无 aggregate，因此本地 SQL 索引、转换、UI 和 raw segments 加总都不是修复点。

## 下一次隔离实证 U1：只改变授权路径

本次只写步骤/脚本，**未实际运行**。等待 M6/M7 完成且主线程授权设备窗口后再执行。为了保持原 APK/测试字节不改，第一轮用同类官方 **4KB** API36 x86_64 Google APIs 镜像：冻结 writer、reader 的原 HcEmulatorTest 及诊断本来严格要求 `sdk_gphone64_x86_64`，不可拿现有 16KB 原生19项或更改原 guard 代替原 cold 试验。

### 1. 建立独立环境（只做一次，不复用历史）

- 在新明确路径建 `HD05eUiGrantSynthetic`，独立 AVD_HOME，选已核空闲的偶数 emulator serial（如 5588，但以当时资源协调为准）；官方镜像 `system-images;android-36;google_apis;x86_64`，版本记录并尽量与原镜像一致，不使用快照/已播种实例。无真实账号、设备、第三方健康记录。记录镜像/平台版本、boot ID、Extension、页大小、网络状态、启动时间；启动后合成 AVD 设置飞行模式。禁止手机、复用原 AVD、boot/wipe/reseed。
- 新 AVD 在安装前核实无 HealthDesk 相关包，安装以下原始三包（不重新构建、不直接授予权限、不启用“安装即授予所有权限”）。使用已有 APK 的固定 SHA，并检查 reader/test 相同签名 `c405ac6d126d271b558bab42533564a4ddd94204c577d26ff00a927d727389bd`；后续脚本从这个特定 emulator 回读并核三包完全相同。
  - reader `d1c12b7b1744a8549b0867c87f37c8ddbeee131d3a0707020d517bbb19d3c7fc`
  - test `474ba526b9a7347cbaa6b8ae815558f621a7049061cd3dba816d097c02a1f42e`
  - writer `3aba131860c46cc6692f8fdf969e79ed03a6a37c8a3812050fecdb37d2346561`
- 原文件留在之前隔离验收证据目录，本分支不携带APK。下面命令是 **待授权执行说明**，不启动模拟器，不安装任何 APK，不自动点击、不授权，只验证隔离身份、同一次 boot、固定二进制、人工公开UI截图和原 instrumentation 流程。
```powershell
$adb='D:\Android\Sdk\platform-tools\adb.exe'
$serial='emulator-5588' # 实际排队后的独立 serial
$ev='D:\HealthDesk-worktrees\...\m5-ui-grant-new-evidence' # 必须全新
python p0/hc05e/hc_ui_grant_probe.py --adb $adb --serial $serial --evidence $ev preflight
```

### 2. 手工正常授权并记录来源优先级

只在刚刚核验的合成 AVD 打开公开系统 Settings → Health Connect。按 [官方连接管理帮助](https://support.google.com/android/answer/12201230) 在 App permissions 里选 **Synthetic HC 05e fixture**（org.healthdesk.synthetic.hc05e），仅开启 WRITE_STEPS / WRITE_WEIGHT / WRITE_SLEEP 对应三个可见开关；随后选择 HealthDesk m5hc reader，只开启 READ_STEPS / READ_WEIGHT / READ_SLEEP 对应读取开关。两冻结 manifest 已声明 Health Connect 权限 rationale Activity，writer 是 instrumentation-only 无普通 launcher，系统权限页面若不能正常列出/授权两包，记录 **UI grant unavailable** 并停止，不假装授权、不改APK、不绕过。

公开 Health Connect 的 Manage Data → Data sources and priority → Activity，观察合成 writer 是否列为来源。旧系统界面也可能只有 Activity 的 App priorities，且单来源/尚未有记录时不显列表；不可见就记录 `not-listable`，不得当作已证空列表。此步 **只观察**，不要额外添加/排列来源；也不要在原 test runner 活动中途切去 UI。给每个真实页面留下独立截图，只限这个无真实记录的合成 AVD：

```powershell
python p0/hc05e/hc_ui_grant_probe.py --adb $adb --serial $serial --evidence $ev capture writer-permissions
python p0/hc05e/hc_ui_grant_probe.py --adb $adb --serial $serial --evidence $ev capture reader-permissions
python p0/hc05e/hc_ui_grant_probe.py --adb $adb --serial $serial --evidence $ev capture activity-sources-before
```

### 3. 运行原完整冷态 gate，一次

从同一 boot 同一三APK直接运行原 `HcEmulatorTest#platformRoundTrip` **mode=all**。它首先确认本窗无数据，再通过原 rendezvous 注入唯一 initial seed，立即按原 SDK 读取、要求 stepAggregateGaps=0、原来源待核/真实0与1234，成功后才执行唯一 delta 与版本/删除/恢复。**不是 mode=fresh 的已知gap2断言**。不启动本地 SQL 写替代、不要补零或另算步数。

```powershell
# --priority-before 按实际截屏填写 present、absent 或 not-listable；不得猜。
python p0/hc05e/hc_ui_grant_probe.py --adb $adb --serial $serial --evidence $ev run --priority-before present --confirm-only-synthetic-normal-ui-grants
```

脚本首次 run 写不可覆盖的 one-shot 证据，验证三APK哈希、同一 boot/日期、合成硬件与飞行模式。其轮询仅等待原 writer ready 文件，不做 SDK retries；任何失败、超时或环境变动均停止，禁止重复 seed/run。成功依据是一次原 test 状态码 1→0，`OK (1 test)`、instrumentation -1、进程 exit0 且 initial/delta 均实际触发；不能只看 runner exit0。

### 4. 只观察结果及撤权，不重跑 gate

跑完（成功或失败）在同一合成系统公开 UI 查看 Activity 来源/优先级及已知 synthetic writer 的步数条目，记录实际是否显示、从该来源读取是否存在两条，截图标签可用 `activity-sources-after`、`writer-steps-entries`。若界面无法显示，标注未证。当时真实快照比事后读取更强，不在 test 运行中转到 UI。完成后从同一公开 UI 撤销本次合成两个 app 的三个权限，截图 `reader-revoked` / `writer-revoked`，关闭本专用 AVD，保留证据；不触摸其他 AVD/手机。

若 gate FAIL，可单独申请 **同 boot、同 fixture、无新写入** 的原 `811a5ea`诊断（原诊断 test APK SHA `4c7005e6266706539525917469af6c496a143b0a27fe2dc2ae05f321329cc8ad`，同原 reader/test signer）。单独记录原 gate RED；诊断只许核已知2个synthetic分段、默认/明确writer过滤的 metric+source presence，不读其他数据、不执行 delta/seed、不替代原 gate、不修改真实系统。优先保留原测试APK，本脚本不会自动覆盖它、重新授权或启动第二个测试。诊断许可、APK核验和试验顺序由主线程另排。若诊断未跑则标记未证。

## 结果解释与下一门禁

|U1 结果|可得结论|
|---|---|
|正常 UI 授权后 writer 源名单确证包含，冷原 all 一次通过|支持旧夹具直接 grant 遗漏来源注册是主要原因；仍非“冷启动全面修复”。应另做一套独立新同类 AVD 一次性复验，必要时编制新版16KB专用夹具（双方 guard 改动另立候选/审批），之后才重评稳定性门禁。|
|正常 UI 授权、writer 确在来源列表、原始 SDK raw2 仍有而冷 aggregate 缺口依旧|此夹具假设不足解释结果；保留 RED、保留源列表/SDK精确响应、系统模块版本；调查官方平台限制/公开反馈，绝不放宽逻辑。|
|正常 UI 权限确证，但 source list 未包含 writer 或未展示，且 aggregate 空|支持但仍未证明优先级机制。第二阶段仅在另建同版本新合成 AVD，正常 UI grant，唯一 initial seed 后用公开 Activity 来源页面明确添加**仅合成 writer**（若系统提供选项），记录前后来源配置，再运行原 seeded gate 一次，无重启、无重复seed。这是独立变量对照，需另批准，不在 U1 脚本自动执行。|
|UI 不可达/未证明授权、APK/boot/hash/fixture不符、未知来源出现、真实设备或权限边界不清|阻塞，不能形成冷 SDK 因果结论，不用其它方式绕过。|

## 脚本纯测试

`p0/hc05e/hc_ui_grant_probe.py` + `test_hc_ui_grant_probe.py` 只为下一排队试验准备。合成设备属性、同 boot/UTC 日、原 instrumentation 严格成功与诊断 presence 状态分类共 4/4，初始中性实现4组均 RED（15断言失败）；最终脚本测试 exit0，完整日志 SHA `333e43e57a3647025490aa97a0db7e9ae6cec3d31059ba0f763172774c4e3881`。脚本 SHA `39fffe5ef4784b326d3ea92aff3d3f8bb56d32825b639158f5db45fb4f21253b`。尚未实跑 AVD 或验证实际截图 UI 路径；任何运行阻塞都按上述计划记录。

业务行为一律维持现有 fail-closed：有可见 raw interval 但 Aggregate 无值/来源时为 aggregate gap、来源不足时待核、来源和区间均无时 NoRecord。日志里的 synthetic0 不是可用的真实日步数，不能把冷 RED 或测试诊断通过转成生产可用。
