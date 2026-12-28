# M7 单次连接驱动 · 未启用的候选合同

基线 `3d4f927c08e2da01a6a49eacc6425e34b63d6f74`。本批回答“谁发起实际 SDK 操作，又以哪个回执作为下一步的依据”。Android 边缘已按真实 API 36 方法签名编译；**没有连接设备，没有把驱动接入应用，也没有实现真实设备授权**。M5、M6、日用构建及原 M7 fixture 不变。

| 操作 | 发起条件 | 什么才算完成 |
|---|---|---|
| 建立客户端 | 本人前台原 claim/lease/epoch、显式可信 peer、系统 CONNECT 权限有效；先挂独占撤销及 30 秒超时，再以 `autoConnect=false`、LE、同一主线程 Handler 发起一次连接 | 原返回客户端交接成功仅表示已有句柄；原客户端成功的 CONNECTED 回调且当前链路安全证据满足冻结规则，才允许发现 |
| 发现并订阅 | 原 client，`discoverServices` 启动成功，随后收到成功的服务发现回调；在原 primary service 中唯一定位原 characteristic/CCCD | 本地注册成功后重新核对授权，只写同一 CCCD 的通知/指示值；写入启动不等于完成 |
| 接收数据 | 原 client 和原 CCCD 成功异步写回执，原服务树、权限、链路、成员仍匹配 | 仅在封闭合同内验证报文格式；不生成健康记录、不写库、不上传 |
| 终止 | 权限或原授权失效、失焦、错误、超时、断开、原图变化 | 同一次客户端最多一次 close；未交接的句柄由发起方释放。释放异常保留失败状态，不能当作已经物理回收。旧回调不影响新会话 |

**必须保留的边界**：`MemberGate.claimM7Experiment` 只允许当前本人 A 的活动前台代次，`gate.experiment` 才持有当次 `ExperimentLease`；现有 `M7NativeEntry` 的设备、加密和订阅来自 `NativeFixtureSession`。三者不是“绑定设备”的证据。新 SDK 入口的独占 token 使用现有真实 `ExperimentRevocations.Claim` 类型，`Evidence.attach` 必须先原子挂接该 token 的撤销，不能由 UI 传几个 true 替代。当前**无 Evidence 实现、无调用者、无 Gradle 源集/manifest/权限改动**。

下一步是隔离应用组合：真实用户动态选择、独立可信设备绑定存储、原 MemberGate claim + 原 lease、对同一次 LE 链路/客户端及加密状态的独立平台实证，且必须能及时撤销。系统“已配对”、相同地址/名字、peer 级广播、收到 CONNECTED 或其他 GATT 成功回执均不代替这些证据。若 Android/配件组合不能提供所需证明，路径继续不可用。无须为本次请用户接手机、解绑秤或开启蓝牙。真正的设备 UI、AGP/AVD、4K/16K 实机、OEM 包装对象身份稳定性和乱序回调仍待验。

**可复现证据**：运行 `python mobile/android/m7PlatformContract/verify.py --deps <冻结依赖目录> --android-jar <已锁定的官方API36 jar>`。10 个 Kotlin/JVM 依赖按仓库 verification metadata 校验，API 36 jar SHA-256 为 `738e68485655e955b2703adfdd838f27b62a2f5fc4f95b2ad1be82ca3d7a9f46`。云端依次得到缺少实现的编译 RED，以及提前触发定时器的两项行为 RED、超时未立即解除订阅的一项行为 RED；修正后共 **115/115（冻结 98 + 新增 17）**，真实 SDK driver + callback 类型编译通过。测试仅用合成对象与事件，不代表 Android 运行或设备兼容性。
