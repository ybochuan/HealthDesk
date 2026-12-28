# M7 真机直连启动围栏与验收阻塞 · API 36.0

基线 `5197294f787fce44d4caee6f61b79c60171c9d68`。本次只收紧隔离候选的可调用接口和验证。**目前不能通过 Android 公共 SDK 36.0 确认某一次原 GATT 客户端连接的 LE 加密证据。不得把此候选接入手机 UI、开启权限或称为真实设备可用。**

## 证据与限制

- 锁定的 AOSP public Android 36 jar 中，`BluetoothDevice` 有 `ACTION_ENCRYPTION_CHANGE` 和设备、transport、status、enabled、algorithm、key-size 等字段，但没有 `getEncryptionStatus(int)`；`BluetoothGatt` 与 `BluetoothGattCallback` 也无对应公开加密事件/查询。已做真实类型编译及 JVM 类成员检查，没有调用 Android 方法。
- [Android 官方 BluetoothDevice 参考](https://developer.android.com/reference/android/bluetooth/BluetoothDevice#ACTION_ENCRYPTION_CHANGE) 所列广播载荷只对应设备与传输链路，而不是本次应用客户端引用或连接代次。即使收到全部阳性字段，也不能自动关联到旧/新 GATT client。`getEncryptionStatus(int)` 是 [36.1 新增接口](https://developer.android.com/reference/android/bluetooth/BluetoothDevice#getEncryptionStatus(int))，查询的仍是当前设备/transport，并非 36.0 基线所需的 client-bound 证明。不能通过改 SDK 基线、反射/隐藏 API、猜测或自行拼装安全字段绕过。
- 核对 `settings.gradle`、`app/build.gradle` 与主 manifest：原 M7 native 实验独立 debug、与 M4/M5 互斥、无蓝牙权限；`m7PlatformContract` 无 Gradle 源集/UI 入口。本次不改这些文件。
- 真实宿主 `MemberGate` 已有本人前台 lease、独占实验 claim 和撤销：`claimM7Experiment(epoch,revoke)` 要求本人 A、当次 ticket、有效 foreground/deviceReady/authority；`gate.experiment` 从真实当次 request 生成 ExperimentLease；`MainActivity` 把暂停、窗口焦点、top-resumed 状态交给 Gate，锁定先取消实验。现有 `M7NativeEntry` 只向 NativeFixtureSession 提供合成设备与链路；这些不证明物理设备和当次真实 BLE 会话。
- 设备信任存储、显式真实 picker 与真实 member lease 的组合不是已经可用的实施路径。证据不可满足时不应先抢占真实成员 claim、注册权限监听器或连接设备再决定。故不加入假称“原生授权源已接通”的死代码。

## 本次修复与复核

`DetachedM7GattCallback.startSelected` 和 `Evidence` 改为私有，仅保留实际 SDK 类型编译路径；普通源码不能通过注入一套“可信/已加密”的快照直接启动真实操作。新增 `availability()`，报告 `UNAVAILABLE_NO_ATTEMPT_BOUND_LINK_PROOF`，无绕过参数。已有连接生命周期、解析器、实验 UI 和 115 项回归保留。

云端按仓库校验元数据核对 10 个依赖、官方 API36 jar SHA-256 `738e68485655e955b2703adfdd838f27b62a2f5fc4f95b2ad1be82ca3d7a9f46`；47 个基线文件的内容与父提交 blob SHA 精确对齐。原实现运行反例时，115/115 通过，但实际 SDK 类可调用启动面触发 1 个断言 RED。修正后，冻结 **115/115**、新 SDK stub JVM 检查 **3/3** 和官方 API36 类型编译通过。新检查核对私有启动方法、普通 Kotlin 构造隔离、锁定 SDK 的真实公开类型能力，未调用系统蓝牙 API。复现命令仍为 `python mobile/android/m7PlatformContract/verify.py --deps <冻结依赖目录> --android-jar <官方 API36 jar>`。

## 解除围栏前的验收清单（均未执行）

1. 提出并审查可证明同一物理链路、原 client 与建立代次的独立证据来源，覆盖已有连接、多应用/多 client、重连、地址变化、事件迟到、错误 transport、丢失密钥、降级和快照过期。不能依赖 bond、GATT 连接成功、广播先后、设备名或地址等替代证明。无满足要求的官方能力时继续关闭；若另选设备认证协议，须重新审定策略与兼容范围。
2. 基于真实用户确认和独立设备信任绑定，使用已有 MemberGate 当前本人 + 正 epoch + 原 claim + 原 ExperimentLease（不能用假对象替换），前台主线程串行保存 token 并启动；先挂独占撤销并核对实际 CONNECT permission，再发起一次。不能在 member worker/commit 锁内持有或调用 GATT。禁止旧 owner 延迟任务接管、取消或解除新 owner。
3. 验证真实设备显式选中并确认、撤销绑定、重新授权、切成员/锁屏/失焦/超时/权限收回、失败及重复回执、释放失败封闭新动作。缺独立证明立即拒绝，不请求 pairing/reset 来凑齐证据，不写库、不上传。
4. 仅在以上通过且另行批准真实配件验证之后，独立候选增加权限/构建接线并做真实 Android 16 4K、16K、OPPO OEM、具体标准体重秤/血压计等验证，记录正反例、SDK/设备版本和权限边界。其他 M7 合成验收不被此阻塞降级；M5/M6 不受影响。

**结论**：当前公共 API36.0 无合格安全来源，真实 BLE 激活故意阻塞；不为此空转 picker、扫描与真实宿主租约接线。官方健康 APP 与文件等替代渠道可独立开展。
