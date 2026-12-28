# P5 M7 原生接线准备：回调身份围栏候选（2026-12-28）

冻结基线：`3e3631eae7d8f48b10c2d2b49ee8f32cb8a9aabd`、tree `8dbf4120aaddb38dad32c1ffc20bef4d1494571f`。此前 Windows 原工程严格离线 M7 47/47、合同 45/45；本次不修改合同、app、M5、M6 或原有 owner/adapter。

## 本批实际实现及边界

`FixtureNativeBridge` 只在已有 `-Pm7Lab=true` 的 JVM 模块中编译，默认 app 不依赖该模块。没有 Android API、系统权限、GATT、扫描、系统广播、持久化、UI 或真实健康数据。它不是 Android 原生运行验收。

- 一个固定 fixture 注册，用户明确发现/选择/配对/本人绑定/单次授权，沿用 `SyntheticBleAdapter` 和 `ProcessBleOwner`。无复制的授权逻辑。
- Attempt 绑定原 owner handle 和注册对象；Connection 仅从单次授权原子签发并绑定原客户端对象。回调必须提供原签发的 Connection、原 peer 和原 client；禁止根据当前设备重新标记旧回调，即使同一 client 对象被重复使用。未经签发的复制对象拒绝。
- Bond/KeyMissing 路径与连接/加密/服务路径分别入口；测量只接受对应 profile 的服务、特征，以及单次最终帧；时间是回调观察值而非仪器源时刻。取消、撤权、失焦、锁屏、超时、错误及清理由既有 adapter/owner 决策。
- 四个支持的合成 profile：体重 WSS 181D/2A9D indication；血压 BLS 1810/2A35 indication；心率 HRS 180D/2A37 notification；温度 HTS 1809/2A1C indication。体脂 BCS、血氧、血糖、运动传感及厂商专有协议未接入；不根据 SIG 号或设备名假定真实荣耀/华为体脂秤兼容。

## Android 原生下一步（未实现、未授权打开）

实际基线 `mobile/android/app/build.gradle` 仅有 M4/M5 实验源集；`settings.gradle` 明确 m7Lab 默认不包含；`MainActivity.kt` 已传送 pause、leave、top-resumed、window-focus、生命周期和折叠/窗口变化；`MemberGate.kt` 用安全锁屏、交互、实际焦点和原请求 epoch 把关，`experimentRevocation` 当前只持有一个槽位。不能让 BLE 覆盖已注册的其他实验回调，也不能赋予第二个成员授权 owner。

推荐下一个独立候选 `m7NativeLab`，明确要求 `m7Lab=true`、与 M4/M5 实验互斥，独立包后缀/构件目录且只 Debug；release 不启用。先只合成，无 BLE 权限：

1. 在 m7Lab 中提供极小、不可伪造的跨模块 facade（当前内部类刻意不暴露），保留注册物、scope 和 owner 为内部对象。候选 app 源集 `src/m7NativeLab/kotlin/org/healthdesk/preview/M7NativeOwner.kt` 通过 `MemberGate.experiment` 获得真实 lease，确认 A/SELF、单一 source，且每次调用重新查 live；不要将 Slot 或 UI state 当设备身份。原生信号由同一主线程组合根连续发布；安全/锁屏/焦点/权限丢失须同步撤权，不允许跨新 lease 恢复旧 attempt。所有失效事件包括既有 `cancelExperiment()` 路径，新增集成必须先处理“单一撤权槽”的互斥，不能覆盖另一实验。
2. 候选 `M7NativePlatform.kt` 将 SDK36 系统回调转成冻结的观测与 link event：注册时捕获 exact attempt / connection / 原 client 与注册 peer；调用 Android GATT 的对象必须与原 connection 一致。未来对真实设备使用独立门控：没有可靠完整的 LE 加密/认证证据、未知 extras、未知服务实例、错误 UUID/属性、晚回调、失密均拒绝；不能以 bond、名称、MAC、service UUID 或 callback success 替代成员/设备授权。连接清理在 owner 锁外只作用于原对象，失败禁止预览/重用；不后台扫描、不自动重连、不任意 GATT 写。
3. 候选 instrumentation `src/m7NativeTest/kotlin/org/healthdesk/preview/M7NativeOwnerTest.kt` 先用合成端口验证 MemberGate 前台、屏幕锁定、分屏/折叠、A-B-A、迟到回调与 cleanup；4KB/16KB API36。默认普通 APK：模块与所有 M7 DEX/权限缺席、无 UI；候选 debug 构件独立签名，真实蓝牙权限也保持缺席。只有另行授权真实设备试验并审查官方 API 后，才在独立 candidate manifest 增加最小 SCAN/CONNECT 权限、明确运行时拒绝及撤回、真实逐型号验证，不修改默认 manifest；真实设备关联、记录来源和持久化后续单独验收。

## 本次证据（Dot Cloud 直接 JVM，非原工程 Gradle/Android）

私库未在云端 git 登录；经授权 GitHub connector 从冻结 tree 取得 25 个源文件/元数据，逐个核对 Git blob SHA-1。云端仅 JDK21、无 Android SDK36/Gradle/JDK17。取 Maven Central 10 个锁定的编译器/运行时/JUnit 依赖，逐个匹配基线 `verification-metadata.xml` 原 SHA256，未放宽检查或变更依赖。使用 Kotlin 2.0.21 K2JVMCompiler、`-jvm-target 17 -no-stdlib -no-reflect` 直接编译冻结 Scope.kt、完整 m7Lab 主/测试源，再用 JUnit 4.13.2 执行 5 个测试类。首次新测试编译因候选类尚不存在而红；追加伪造连接负控在 6 个专项中 1 项真实失败，修正唯一签发验证后复跑。

最终 **53/53**（原47 + 新6），exit 0；测试仅合成 owner、回调身份、四种 profile、失权、错误取消、跨 bridge 和伪造 connection。未复跑原工程合同45、Gradle、APK、SDK36 或真设备；默认围栏本次只做 settings/app/manifest 字节不变和新增文件路径检查，不以此声称新 APK 已构建。16KB 官方镜像当前用户 Windows 未完整安装；真机使用依旧需单独授权。

- final.jar / 日志 SHA256：见本页末尾。
743b0768b86ec2ccffe8dcb608ff58e5e12f3d5f1a640d03741af4fd7f4b873f  output/final.jar
ccd47fb5a7d7428bb0ff9729c6b74499b2b9172cc16591502727c87d5b705427  output/red2.log
11a6c2845129cc6dba7c9615c214c107dd1dbb01cb60763efc8887afbd22b271  output/final.log
