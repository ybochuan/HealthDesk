# M7 最终新构件 16KB 合成主验收（真实 BLE 保持关闭）

结论：**限定合成阶段的新版16KB主验通过。** 原 P5 M7 的 07a–07d 未完成实物设备接入和业务同步，详见 [范围审查](P5-M7-scope-closeout-20261228.md)。新版 4KB 补页待验；历史 4KB/旧构件结果不得外推，本夜根据资源安排不再启动 M7 4KB。本次未使用手机、真实蓝牙/设备、真实健康数据或日用版；不改权限、不合主线、不开放 GATT。

## 冻结构件、验机工具与实际设备

- 实际产品及专用 M7 test APK 源：`b860c3ea875f04a6625ca531ddfe22666f43a3bf`，构建责任人已记录 M7严格构建 67任务/65实际执行、exit0。运行前实际 checkout HEAD 精确匹配且 clean，原两 APK 证据 manifest SHA256 `b774d3de0b1febd60a45f8a2b70943e6969123e04990347092df2e143af173ef`。没有重新编译 APK。
- 外部验机代码 `6f41b292ce846b64938a1e43e0f95cc62663f7dd` 的 [verify_m7_final_fixture.py](../p0/verify_m7_final_fixture.py)，harness SHA256 `873484b336530d694aa233743a57033284afedb6780c20fb72492b486f6350eb`；真实 b860 auth helper SHA256 `6f1dfd4f7be752c104a56987cbc5e116a52458fabcb42c6459579641f77af1c4`。b860 与该 harness 基线87c349 的 M7撤权类 blob 9803cf00、Entry 8467c7c0、helper b6481354、英文文案6382cb0d、build.gradle 6672f822、主manifest 87c3f4ca、SDK硬围栏 ae56493e、APK守卫 b8ae4863 均独立核对相同，M5 test-only差异不改变 M7。
- Windows 本机从官方 Android16/API36 Google APIs 16KB x86_64 revision7（`system-images;android-36;google_apis_ps16k;x86_64`）新建独立 AVD `HDM7Final16KSynthetic`（仅 `emulator-5590`）。实际 getconf PAGE_SIZE=16384、qemu=1、API36、x86_64，两个 16KB compat flags 均通过前后核对。独立 ANDROID_USER_HOME/AVD_HOME、飞行模式、WiFi/data关闭，普通及其它实验 HealthDesk 包在安装前不存在。只设置该新纯合成系统的正常测试 PIN，不读取真实密码或数据。
- M7 系统权限声明精确为 USE_BIOMETRIC 和该包 DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION；test APK仅 REORDER_TASKS。无蓝牙、HC、位置、网络权限；没有 DetachedM7GattCallback/AttemptDriver/SubscriptionLifecycle 进 APK 的实际冻结 DEX 守卫证据与构建责任人一致。以下安装前及 guest 实际整 APK 逐字读回均复查 SHA256、apksigner exit0、zipalign -c -P16 exit0；两包同 debug signer `383e6028f52b970ba0308c3377861bf816a30cc01b96a093f510a7a2fc6b02f4`。

|实际 guest 包|SHA256|字节|
|---|---|---:|
|org.healthdesk.preview.m7native|`b254b708f5f2b3dfbae4c2b51692096045718957b618aa67b61f0221683d9146`|34589267|
|org.healthdesk.preview.m7native.test|`3f9f89565aeeecda91177d3a1ec53f75db88861e01c4886efd5ff55c873b0eb7`|2542851|

## 实际运行结果

1. 同一 guest 中指定目标 runner 执行真实 `org.healthdesk.preview.ExperimentRevocationsTest`，七个具体方法均记录独立 start code=1、success code=0，最终 OK(7 tests)、INSTRUMENTATION_CODE -1，命令退出 **0**：

   - neitherLegacyNorAnotherClaimCanOvertakeTheExclusiveOwner
   - concurrentClaimCannotStartWhileCallbackRunsOutsideSlotLock
   - failingCleanupCannotPreventLockOrAllowAnotherOwner
   - legacyReplacementAndExplicitClearKeepExistingSemantics
   - rejectedForegroundRegistrationClosesLocalControllerWithoutReplacingOwner
   - failedCleanupPreventsUnregisteredForegroundWorkAndClosesRejectedController
   - exceptionWhileDisposingNeverStartedControllerKeepsSlotClosed

2. 同一冻结 guest、真实 Android 前台与真实合成系统凭证 UI：**5/5**，exit0。本次证据来自真实运行，不是上一轮 fbbf9dd 或 cf7d6b 旧签名包。

   - 本人 A 合成运行、明确退出，状态恢复。
   - 前台导航撤销原合成状态。
   - 锁定及新的 A 授权不会恢复旧状态。
   - 代理 B 无 M7 入口。
   - 离开前台后锁定且旧状态不泄漏。

3. 验收结束再次检查相同 app/test APK、设备/实际页及禁兼容状态。随后仅停止精确原合成 AVD `emulator-5590`，stop exit0，原启动进程 PID 22844 已不在运行。整体执行 exit0。未启动4KB补页。

## 原始实际证据摘要（本机独立验机目录保留）

|证据文件|SHA256|
|---|---|
|result.json|`cbd69d53b5ece9d8e8d48a165abf64bd888ce38480f634bd7a14c7cf64e8e965`|
|identity.json|`b14c71d98da394341ecda0cc1257af7feaa7e09d7bfd5a2a209bb6d2673ccacb`|
|installed.json|`57f612d9e870d0bf92cbde1ffc08322b1b7c338d03c1f88243e22551a666fcbc`|
|instrument.log|`ee1f4bb5aae21a595d898fecd12dd0b0b472c94c8cb293b810e9ef93899aee1a`|
|ui.log|`7173aa2e20713a3185cb0d8c5ab4e5b8e5b3361a3facdc19f510b345eeae2ded`|
|stop.log|`2a3f02b4027a9e1dd7938db93d4192674badfc053f43df33a15a1c85a49bd68d`|
|permissions-app.txt|`533be102cc7530a50fff3f6d759faa96561ef4fea23d02c3044ae5eff76d43c9`|
|permissions-test.txt|`4210ca278bc8d2dec2a862aacfc7e8001382f827bceeb14529c1cf2a5f8df02`|

纯合成前台试验不能替代 F5 真实设备认证/失密/断线或实际业务入库、授权后跨端同步。API36.0 缺少原 GATT client/attempt 可绑定的独立加密证据，c09f31f SDK 硬围栏仍关，f866117 的独立统一源/时间/六类型承接通过也不能提升真实接入状态。4KB新版补验、真实仪器逐型号、双桌面并发、真实同步、业务逐域开关以及 M8 release 均独立待完成。
