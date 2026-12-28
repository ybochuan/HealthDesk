# M6 新候选 · 诊断前台4KB同签名实跑（2026-12-28 22:41–22:43）

## 精确构件配对

原冻结产品源码 `b1eda4fce7cf9b109b893732a4498a70135ec18e`；诊断测试源码 `6219fac51f50d61d4f562aa110eee43cbe1b0722` 是其唯一父提交上的独立 test-only 变更（五文件，仅 instrumentation 测试、Python runner/诊断/测试、文档）。主程序、M6、noM5/noM7/offline、care/contract、编译配置、锁与校验清单11处树/Blob SHA 相同。保留原 M6 app 未重打包，独立工作树只运行：

```
--offline --dependency-verification strict --max-workers 1 --no-daemon --console=plain --no-build-cache -Pkotlin.compiler.execution.strategy=in-process -Pm6Lab=true :app:assembleDebugAndroidTest
```

JDK17、Gradle8.11.1、官方API36，原合法独立 Android debug signer。实际成功 1m13s，49/49任务；原 b1eda4f 产品 compile-classes.jar 与诊断测试所使用的产品 compile-classes.jar **443/443 条目逐个SHA-256相同，零增加、零删除、零变化**，排除产品字节码变化。原 app SHA及原编译jar再次校验未变，新 test aapt manifest instrumentation 明确 targetPackage=org.healthdesk.preview.m6、AndroidJUnitRunner、min/target36；两 APK 签名验证成功且同证书。

| 构件 | bytes | SHA-256 |
|---|---:|---|
| 原 b1eda4f M6 app |35142819|274b14f23dbcb925e642a66ba6ae7ac91af08fb098f6e9fdab0a69aacf931439|
| 新6219fac诊断test（非旧test）|2687483|6ffd901b2622b663ad54107e2d2f11c4e00915ed264ee3a0dbf1896dfc560bc8|

共同签名证书 SHA-256 `8f9d8842fee1675a1e8cc3e942e4c388350c657b89932e3887e1ba3aa2abee31`。不提交私钥、PIN或APK。两者在新 guest 安装后，读取 guest 文件SHA、拉回原始base.apk再核对SHA和签名，均精确一致。

## 一轮实际新合成4KB

独立命名AVD HealthDesk_API36_M4，唯一 serial emulator-5610；实核 API36 / QEMU / x86_64 / PAGE_SIZE=4096 / 飞行模式。初始系统锁屏真实发生（焦点 NotificationShade、系统PIN键盘就绪），按原有专用合成PIN一次正常系统认证，验证deviceLocked=0。随后真实 standalone Activity top-resumed、锁定成员选择器出现；原 instrumentation 完成 M1/MemberGate A 真实认证与同轮 host marker。无锁屏绕过、没有禁用系统凭据、没有调低成员认证门槛、没有启动网络、健康权限或真实手机。

`M6FollowForegroundTest.authenticatedFollowPlanRetainsHistoryWithoutRecordingAResult` **1/1通过，18.371s，32个诊断阶段全部32/32 pass，原测试的四次明确保存各一次；当前随机 run 的 final proof 匹配。** 实际覆盖输入断言、新增复查可见的 Due Open 与独立原原因、延期原因与原历史、忽略、恢复、无直接完成入口、返回重开复查及历史。没有额外保存或诊断失败回查，本轮一次运行成功。专用模拟器正常退出 exit0。

| 证据 | SHA-256 |
|---|---|
| strict diagnostic test build log | e42ce8899560744e9736c7a8a6885d7ed6524cb7545b37d76073a25e6f2b2396 |
| 诊断APK冻结清单 | ae0a06e732ef46ed4af6361a50d5ef38619bcaa90763a5456e74909b431b1e69 |
| 产品 compile class entries 比较 | ca63baafcae763609279b523d9a57de637be7c56eb12cafa9c2cc80711a56b29 |
| guest identity | 3bf06702d7cc43186c19c9b4710c3edbafa7392f21706a2c831949f14d6c0a4d |
| installed app/test | 47b4e4b2b9c2107a782528dbae14361cc7de75bcab2763937ce018bb329570f1 |
| 系统PIN键盘真实就绪 | 7c91aa0efb3719712c7b30ab9e8186b58f5e430324984f1980008ebbec21b2a3 |
| 系统正常解锁 | 6b92c7735582681fa7b1c262357e6beaca5fcc11f4ed760167acb0e06bffc193 |
| 真实 foreground log | 26c0ce00bde4f85bf1f40eb9293e383178b05aa8877b7f70ccb1c565269b8e0e |
| 真实 result JSON | 91b11c7e886d11fa3016d3d4512c3a555fbff1e4766d6efe978b3083b7b5ba51 |

完整诊断轨迹、构件、安装回读和日志只保存在本机独立工作树之外的验收证据目录；不发布原始合成资料、PIN或真实健康信息。本轮未新跑M6全部native、16KB、物理锁屏发生在业务界面时的再授权、物理手机、双语/分屏。启动前系统实际锁定与解锁只证明正常系统认证夹具，不将其误称为业务界面锁屏耐受。也不替代 M6 先前独立源码6fc317e的双页原生/前台和组合cf7d6b1的16KB原生17/17及前台RED。尤其 **旧组合的前台RED不回填**，本轮恰为新b1eda4f产品及6219fac同签名测试的新4KB真实前台证据，具体旧失败原因仍不投机归因。未合main、未启用日用、未改其他工作树。
