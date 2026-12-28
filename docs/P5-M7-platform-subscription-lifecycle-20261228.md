# M7 · 单次 GATT 连接与订阅回执合同（隔离候选）

基线 `333d8453909bbd8366f6d2693268f2f5a7995bb2`。沿用 GattIngress 与 SigDecoder；本次替换独立 SDK 边缘的“已订阅”捷径，只允许成功的原 CCCD 异步写回执打开解析。**SDK 边缘未注册，无可执行的连接驱动；不是手机或秤的验证结论。** 未改原实验 APK、默认 manifest、Gradle、存储、UI 或生产接口。

### 单次交接是谁的

- 调用者必须是同一次用户主动选择的已信任设备、本人前台 member lease、独占 owner、正 epoch 及实时 CONNECT 权限的持有者。每一步重新读取原授权快照，不可按当前成员或设备地址补齐。首次移交不成功由发起者释放；回调早于原客户端交付时宁可放弃，不缓存回放。
- 对应已有 `MemberGate.claimM7Experiment(epoch, revoke)` / `experiment(... lease.live())`，但**此候选未连到这些入口**：现有 NativeFixtureSession 的“加密/订阅”是合成事件，不得当作 SDK 实证。未来组合层须原子绑定独占 claim、失权立即 close、单次真实客户端和当前链路证据，不能沿用上次连线的状态。
- 必须确认当前原 peer/client 的 LE 链路、成功状态、已启用 AES 加密及 16 字节密钥；未知、错误、身份或权限变化均终止。按现有候选策略校验这些字段，不实现加密算法，也不把“已配对”、单次 receipt、一次格式正确的包当身份或授权。若设备/系统不能提供相应证据，该路由保持不可用。

### 准确区分“启动”和“完成”

| 顺序 | 最少证据 |
|---|---|
| 1 | 单次移交原返回客户端；原 client 收到成功 CONNECTED 回调。 |
| 2 | 独占调用者报告 discovery 启动成功；再收本次成功 onServicesDiscovered。 |
| 3 | 在原 client 缓存下，目标标准 service UUID 唯一且为 primary；目标 characteristic 与 CCCD UUID 均唯一、父对象为原实例，属性符合冻结 profile。 |
| 4 | 已针对原 characteristic 成功启用本地通知；原 CCCD 写入启动成功，值必须是通知 01 00 或指示 02 00。此时仍不解析任何包。 |
| 5 | 收到原 client、原 CCCD 的成功 onDescriptorWrite，复核当前原始父子图、属性、授权和链路后才绑定。副本、错误/重复/乱序回调均不能代替确认。 |
| 6 | API 33+ onCharacteristicChanged 的 value 快照交给原解析器，原服务/特征不匹配或丢权不处理。候选 SDK 直接丢弃解析结果，不出健康记录，不写库或同步。 |

同一个 descriptor 若由多个调用者并发写，Android 的回调不带应用侧 transaction ID，故**以后只允许独占新 client 的串行单写**；不满足此前提不能使用本合同。启动回报还未交付时先来的完成回调不会排队补算。错误、断连、服务变化、授权撤销都会让原会话永久结束；迟到的旧 client 不得关掉新 client。单调时钟 30 秒建链/订阅预算，超时后到达的事件一律拒绝。无回调时，由未来 owner 按截止时间调用 checkDeadline；本次不创建后台任务。原客户端最多释放一次；释放异常另标失败，不伪称物理资源已回收。

### 如何复核

仓库根运行 `python mobile/android/m7PlatformContract/verify.py --deps <冻结依赖目录> --android-jar <官方 API 36 public/android.jar>`。脚本核对项目 verification-metadata 中 10 个依赖及上批固定的 Android jar SHA-256，重新编译并执行所有旧 M7/撤权槽/回调与本批用例，再以官方类型编译被动 SDK 边缘。没有手写 Android 桩。测试全部为虚构引用、授权和平台事件；不读真实健康数据。

实测（Linux 云端 JDK 21、冻结 Kotlin 2.0.21、JVM target 17）：本轮新增 20 项，原 78 项逐类重编，合计 **98/98**，exit 0；上述 SDK 边缘针对官方 API 36 public jar 实际编译通过。除初次编译 RED 外，另捕获了零代次仍可接管、首次返回设备错配后可改换客户端两条行为 RED，修正后纳入全量运行。操作端口由合成事件驱动；22 个基线源码/脚本/元数据文件与父提交 blob 身份逐一核对。本记录不计作 Android 构建、安装或 GATT 接入成功。

[Android 官方回调](https://developer.android.com/reference/android/bluetooth/BluetoothGattCallback)、[GATT 客户端及写请求](https://developer.android.com/reference/android/bluetooth/BluetoothGatt)、[服务类型](https://developer.android.com/reference/android/bluetooth/BluetoothGattService)、[锁定 API 36 stub](https://android.googlesource.com/platform/prebuilts/sdk/+/3b7daadc4e54d51439e5ae9b4dbd96cda8b6104e/36/public/android.jar)。

**下一门槛**：独立受审、显式启用的授权/可信设备选择与平台链路证明来源，定时器及 release-failure 接管策略，然后才是 AGP/4KB/16KB/实机与真实标准配件验证。当前不申请权限，不扫描、配对、连接或写描述符，不构建/安装 APK；不声明 OPPO、荣耀或华为任一型号兼容。
