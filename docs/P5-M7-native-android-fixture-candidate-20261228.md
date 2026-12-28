# M7 Android 原生合成候选接线（2026-12-28）

基线：`2ee80914946f2d26746c0b0aae02f4e790fa50d9`（Windows 原工程 53/45、默认 projects 围栏通过）。本批是可审查 Android Debug 合成入口及控制器候选，不是 Android 原生验收或真实 GATT 接入。

## 修改及隔离

- `-Pm7NativeLab=true` 必须同时指定 `-Pm7Lab=true`，与 M4/M5 实验互斥，APK 后缀 `.m7native`，独立构件目录 `build/m7NativeLab`、禁用 release。Android app 只在 native candidate Debug 依赖 m7Lab。默认只调用 no-op composable，无合成页面、无模块依赖；默认 DEX 可能包含 no-op 函数名，但不得包含控制器、m7Lab 实现、入口文本或蓝牙权限。未改任何 manifest、默认 app 标识/数据路径、Room schema、真实 BLE 权限。
- `MemberGate` 保持单一进程授权。原 M4/M5 legacy 注册/替换/显式 null 清除在无独占槽和无 cleanup 时保持原语义；M7 只能在 A/SELF、原 epoch、存活 Session 和安全前台下占空槽，不能抢占，也不能拿旧 token 释放新 owner。撤权用小型 `ExperimentRevocations` 原子摘除旧 callback，锁外清理；清理中拒绝抢槽，失败封闭槽且不阻断 MemberGate 锁定。既有退出/锁/失焦/暂停/导航/折叠/重排取消路径继续调用 `cancelExperiment`。
- 候选 `M7NativeEntry` 双语只展示固定合成按钮与状态；无输入、无健康值展示或数据库读取。控制器通过 `MemberGate.experiment` 取原 lease 和 A 角色，使用 `ExperimentLease.live()` 与原 epoch 约束，不读 member.spaceId、sourceStore 或体重记录、不调用 commit。撤权先关闭控制器，再关闭现有 fixture session，迟到 worker 结果由双方关闭/原 gate 递送检查阻断。候选合成会话只用固定 fixture scope、固定合成帧、单次执行；仅返回 REVIEWED/REJECTED，不留下预览/测量。
- `NativeCallbackBinding` 规定真实平台回调将来必须捕获原 Connection、peer/client、服务/特征**对象实例**；相同 UUID 不代表同一个实例，禁止用“当前连接”重标迟回调。只在既有单次配对/绑定/加密/特征证据接受后绑定。此次使用纯 fixture 对象，不创建 BluetoothGatt、不扫描/连接、不申请权限、不加入真实后台接收器。

## 云端验证

云端仍缺 Android SDK36/Gradle/JDK17，仅 JDK21 与已核对冻结 verification-metadata.xml SHA256 的 Kotlin2.0.21/JUnit4.13.2 直接 JVM 工具链。新增测试先编译红（目标 API 缺失），实现后执行固定 Scope、m7Lab 全量主/测试源、纯 JVM 撤权槽及其候选测试；`-jvm-target 17`。结果 **63/63，exit 0**：原 53，新增 NativeFixtureSession 4、NativeCallbackBinding 2、ExperimentRevocations 4。撤权槽测试验证 legacy 行为、独占竞争、旧 token、锁外 cleanup 与异常封闭；合成会话测试验证拒绝委托/失权/时钟异常、单次、关闭期间晚结果；回调测试验证相同 UUID 对象与旧代次拒绝。候选控制器另外用本地最小签名桩进行了 Kotlin 类型检查（exit 0；不是 Android/Compose 编译）。Android 控制器、Compose、MemberGate 修改、Gradle source set 未通过实际 SDK/AGP 编译；静态候选围栏只证明源码声明，不能替代 APK 或运行时验证。

## 下一步本机门槛（尚未执行）

1. 隔离新工作树严格 offline/单worker；`-Pm7Lab=true :m7Lab:test :contract:test` 预计 59/45。默认 `projects :app:assembleDebug` 验证模块缺席、APK 无 m7Lab/候选控制器/蓝牙权限；candidate `-Pm7NativeLab=true -Pm7Lab=true :app:assembleDebug :app:assembleDebugAndroidTest :app:lintDebug`，检查 .m7native package 与 no Bluetooth permission，错误 flag/Release 明确拒绝。候选 Android instrumentation 先运行 ExperimentRevocationsTest 四条；另做真实 MemberGate 前台/auth合成测试：本人 A/委托B、A→锁→解锁、退出/失焦/分屏/折叠、旧 lease/回调、交互/安全锁屏、关闭期间晚回执。需 4KB/16KB API36 与独立签名；真实手机/资料仍不操作。
2. 只有后续明确授权，才以 SDK36 官方权限与实际 callback/GATT 契约作另一个候选，仍默认关闭：BluetoothGattCallback 对原 GATT 对象与 exact service/characteristic 实例，设备注册/真实 LE 认证证据必须独立验证，错误或未知 fail closed，系统 bond 不代表业务授权，关闭原连接不得触及新连接。未获真实设备与权限授权前不得添加 SCAN/CONNECT 或调用无线蓝牙。不得把一次性合成状态当设备测量。

57782cd11d456e7ad81a007ff410de7b7bad07ba4887e626d32eb1b188ccf9e3  output/native-final.jar
d002b236f5dd8618b7246637a1dee7a997e27924bc043091cd980cdd14eeca06  output/native-final.log
75423ecd2a1b1f54f03506e98df1c2a89fe7496fa596c84560606e3a7dbdc98d  output/native-red.log
a63fccc4993d8910d32203835bb77e59487b6e5a8a476ea62a2ae32fb9905c36  output/native-binding-red.log
