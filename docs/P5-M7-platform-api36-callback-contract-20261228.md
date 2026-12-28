# M7：Android 16 GATT 回调接入边界（未接通）

**目的：把 Android 回调安全地识别为既有 WSS/BLS/HRS/HTS 末端报文，不生成健康事实。** 独立候选只基于 `fbbf9dd2287abab738f7daa1d753c7da5decef42`。不替换旧合成候选，不包含其后续 instrumentation 提交 `3506213`，不更改任何构建配置、manifest、可安装程序或权限。新增目录 `mobile/android/m7PlatformContract` 不属于现有任何 Gradle source set，连 .m7native 合成 APK 也不会打入此代码。

## 现有代码与新增边界

- 原 `M7NativeController` 用 `MemberGate.claimM7Experiment` 独占本人 A 的前台代次，`ExperimentRevocations` 摘除并回收原槽；`NativeFixtureSession` 自己产生合成的配对、加密、服务和订阅信号。本次不把真实回调灌入该 fixture，也不调用它来证明正在加密或已授权。
- 新的 `DetachedM7GattCallback` 是 API 36 的真实类型（不是 Android 类名桩），但无构造调用、无 Android 注册入口；不发起扫描、连接、配对、读写特征或订阅。仅允许未来独立受审组合层创建一次：用户显式选设备和 profile；组合层捕获本次本人前台 lease/代次并负责撤权；回调只接管发起方收到的原 client。首次移交失败仍由发起方释放。原设备包装对象不一致一律拒绝，不能用名字、地址字符串或最近的连接兜底；不假设 Android 保证包装对象恒等。
- 每次绑定需先见原 client 的成功连接和首次成功服务发现。绑定的是原设备 / client / service / characteristic 四个实例；另验真实缓存的父子关系、完整标准 UUID、对应 notify/indicate 属性。只有未来授权方确认本次操作的 CCCD 订阅以及链路安全后才允许调用绑定。某次回调成功、设备曾配对或同名 UUID **都不证明**这些条件。
- 仅消费 API 33+ `onCharacteristicChanged(gatt, characteristic, value)` 的本次快照。阈值 2–512 字节，复用原 `SigDecoder`，复制后同步校验，前后各复核原 lease；即便格式正确，SDK 边缘也丢弃结果，不导出测量值/标识/原始帧、不写日志、记录或同步。未经绑定的通知、旧 client、原服务发生变化、重发现、断开或失败均不产生事实。WSS 体重**不是**体脂率，不声明荣耀秤或任一实际型号兼容。
- 显式撤销、前台代次失效、服务变更时，先使路由终止，锁外最多一次调用原 client 的 `close()`。无重试、自动搜寻、重新配对或复活旧代次；权限撤回造成原生释放异常时暴露 `FAILED`，不伪称释放成功。原生动作在本次测试从未执行。

## 本次实证与复现

在 Linux 云端、JDK 21、冻结 Kotlin 2.0.21/JUnit 4.13.2、JVM target 17 执行。比对 36 个基线文件与上述 Git 提交的 blob SHA；编译依赖 10 个均复核项目 verification-metadata SHA-256。
1. 红：新增合同测试先因缺少 GattIngress 编译失败。绿：**新用例 15/15**，含四种标准最终特征、相同值不同实例、无订阅/错误 UUID/订阅类型、错误顺序、旧代次、主动撤权、校验期间撤权、释放异常、过长/非法报文。完整旧 M7 与撤权槽 63 项加这 15 项，**78/78**；两组数字不可重复相加。
2. 实际 Android API 编译：AOSP [固定提交的 API 36 public/android.jar](https://android.googlesource.com/platform/prebuilts/sdk/+/3b7daadc4e54d51439e5ae9b4dbd96cda8b6104e/36/public/android.jar)，Git blob `2374e9ca9a010b9dd87815a649351854e949059e`、SHA-256 `738e68485655e955b2703adfdd838f27b62a2f5fc4f95b2ad1be82ca3d7a9f46`。Kotlin 针对公开 jar 实际编译 SDK 边缘通过。没有用手工 Android 桩，也没有构建、安装或运行 APK。
3. 有上述十个冻结依赖 jar 的本地目录和已核验的 AOSP jar 后，仓库根运行：`python mobile/android/m7PlatformContract/verify.py --deps <JAR目录> --android-jar <AOSP-36-android.jar>`。脚本完全离线、验证校验值、运行新增 15 条用例并编译 SDK 类型，输出在临时目录中；不会调用 ADB 或蓝牙。

## 启用前仍需独立验收

先做应用授权与权限撤销接线（含无权限/锁屏/切成员）、真实设备选择和单次客户端创建设计、超时和回收责任、平台安全状态与具体订阅描述符写回执绑定；尤其要验证回调先于客户端移交等真实时序，当前宁可不接收。再补单独隔离的 Android instrumentation、4KB/16KB、真正配件与丢配对/失联/撤权等证据。没有手机或设备不阻断本合同，但**不计作 M7 真实直连完成**。

官方 API 依据：[BluetoothGattCallback](https://developer.android.com/reference/android/bluetooth/BluetoothGattCallback)、[BluetoothGatt 客户端及 close](https://developer.android.com/reference/android/bluetooth/BluetoothGatt)、[Characteristic 的 service 与 properties](https://developer.android.com/reference/android/bluetooth/BluetoothGattCharacteristic)。
