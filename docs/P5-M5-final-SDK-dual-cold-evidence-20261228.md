# M5 最终合成 SDK 双页冷机实证（2026-12-28）

**4KB 最新候选严格 GREEN 1/1；16KB 非兼容严格 RED，不能结项。** 两台全新独立官方 Android API36 rev7/extension17 x86_64 AVD，合成 writer/reader 通过正常系统 UI 分别首次授予三项 WRITE/READ，并在 seed 之前公开 Activity Data sources 中确认合成 writer 在列表。每台仅执行原 HcEmulatorTest#platformRoundTrip mode=all 一次，均真实 initial/delta；不重试、不补零、不重启、不用 pm grant/revoke、不接真机/真实健康数据。原 U1/两旧冷机 RED 各自原样保留。

## 精确底座、真实 APK 与运行身份

- 生产源码 80098c9；冻结 app 在 b860c3ea875f04a6625ca531ddfe22666f43a3bf 真实构建；新增测试候选 73f7559f20fea5a2fbc9ec20189d11f1312f6fd0/tree dc6111df0058ff617933b1faa8e5eb082cca9cf3，实际新 test 严格离线 47任务 exit0；app 对应 compile-classes.jar 426/426 逐条 SHA 等价、原 APK 字节保持，没有冒称新 app 已重新打包。生产、M6/M7 测试未变。
- App SHA256 615b07d02764ac61e08b069580b7be5a7777d1d1b78e53b50bf61039d2ae261f；new test SHA256 a24dc071552f7a7f483d8b3bf9504cc7593ce1a48f961dd3495658b5b75c7e72；共同 signer 383e6028f52b970ba0308c3377861bf816a30cc01b96a093f510a7a2fc6b02f4。
- 4KB writer 原冻结 b7f4226，APK 3aba131860c46cc6692f8fdf969e79ed03a6a37c8a3812050fecdb37d2346561 signer f595aaf153f53615b5dcef3e6743902f34326806b3586e6620a4f967b7c7dc59；16KB writer 从 73f7559 实际 JDK17/API36 javac/d8/aapt2/zipalign/apksigner 新构建，APK 0420b1014a760d724d498ff377e82b3a0d3579e7b1ccf9b248bf93283839a997 signer 3f6e718c504cc84ea781caddcf225bac656ea02be5d2a1a73be0cdcf492ae51d，仍仅三项 WRITE，独立 writer16-evidence SHA 8cd6da608eaf22486dda67379db0878794e112df09c716d044fa5f3c490a6b21。
- 实际 source-bound 双 manifest：4KB SHA83325ead350b1c0b059e8990edc9f0533e22787f5d9c916a5b0935bd86428900；16KB SHA05b7c7143ef71ebb81da07432164eadcb15701d57eac7979837180b78aef43c7。溯源 JSON SHA a62210ab820a25b9bd216ee0a946a990231646428328720e468bd114797e8c27。读/写 APK 均验证唯一签名、安装前、预检、测试前后安装字节 SHA 相同。
- 4KB：HD05eFinal4K / emulator-5588 / sdk_gphone64_x86_64 / PAGE_SIZE=4096 / boot 255a8c59-ff76-4bf5-a214-2f0ef8a563bc。16KB：HD05eFinal16K / emulator-5590 / sdk_gphone16k_x86_64 / PAGE_SIZE=16384 / boot de63f14f-c2a7-4640-9f33-ba837f2b0cbc；两兼容属性 linker_compat=false、pm_compat_disabled=true 实际前后核对。两台 airplane=1、同一 UTC 日 2026-12-28、ranchu、x86_64。

## 真实结果

|Lane|结果|实际日志|
|---|---|---|
|4KB|strict GREEN 1/1|status 1/0, OK (1 test), INSTRUMENTATION_CODE -1, exit0, 4.966s；initial/delta 都实际成功|
|16KB 非兼容|strict RED|status 1/0、initial/delta 均实际成功；之后 shortMsg=Process crashed、INSTRUMENTATION_CODE 0；没有 OK (1 test)，严格 result.passed=false|

4KB 原测试含 stepAggregateGaps=0、两日 source-incomplete 仍 review，不能当有效步数；原字面 0 和 1234、体重105→104/1墓碑、睡眠、SQLCipher游标/中断恢复、失效租约拒绝、无weight_record/outbox 的原断言完整通过。16KB 的 status0 及两阶段说明主体已走完，但进程崩溃，**不把主体状态替代完整 runner 验收**。无真实账号、同步或发送。

### 16KB 真实异常

2026-12-28 23:34:27.019 CST，仅本合成设备 crash buffer 记录 PID6953/TID6967，FATAL EXCEPTION: Instr: androidx.test.runner.AndroidJUnitRunner，Process org.healthdesk.preview.m5hc，java.lang.IllegalStateException: UiAutomationService ... not registered! 其堆栈经过 IUiAutomationConnection.disconnect、UiAutomation.disconnect、Instrumentation.finish、MonitoringInstrumentation.finish、AndroidJUnitRunner.onStart。明确发生在 instrumentation.finish UIAutomation 清理，不是已证明的 Health Connect 数据错误、页对齐、SQLCipher 或业务断言失败；仍为实际红灯。两个 concurrent instrumentation 均使用 FLAG_DONT_USE_ACCESSIBILITY 时，这个正式系统仍发生清理冲突。禁止吞掉异常、放宽严格结果或重复seed。后续独立候选只考虑无提权、普通app UID固定 /system/bin/getprop ro.boot.qemu.avd_name，限时且精确匹配，若无法读到必须fail closed；不以host声称代替实际 guest guard。是否可在真实app UID读取尚未得到本次设备证实。

### 正常公共 UI 权限与释放

4KB 前置公共UI辅助脚本先识别错 controller 包／旧设置任务；保存日志，从真实页面返回正常读、写首次授权，未重跑SDK、未重复writer seed。4KB 两授权/优先级截图完整，SDK后额外UI总量截图受系统新增屏锁 banner 让 Manage Data 出屏而未取得，保留UI日志；两 app 正常 Remove all 逐项状态全 false 截图保留。16KB 优先完成严格runner而后立即公共 Remove all 撤两 app，所有开关全 false 截图保留；没有额外事后数据条目截图，不重新授权求截图。4KB 5588及16KB 5590皆关闭，后续 ADB 列表空、无 emulator/qemu 进程，16KB关机后 D62.55 GiB/RAM20.37 GiB，并交 M6 独占。无设备重启、无真机读写。

## D:HealthDesk-worktreesp5-m567-final-m5-sdk-noaccess-20261228.p0 独立原始证据哈希

|证据文件|final4k/evidence|final16k/evidence|
|---|---|---|
|preflight.json|4990aed26029b7e0911a35f696f3562d72645f7fb52e0da20120dd7e267ef942|059260a4d83dca3f1a770fa988a59cd3d9b592e3fa79fbb1eff49c67d5d6cda3|
|run-started.json|705c958177214f8b12fb0f9b155c835f80558ee3342aa82a04100487c025f2d2|429d8ec123f4a1e6daac147b04d0cab793330be0149c4fc4b02db9983b4b2343|
|cold-all.log|08a30880e6b5465dd759d4b4e46fa14624cd155d69f0bd587d55a7c70898a829|93b11905a7eb1d7973c7a84d0b783866a4f793a0128c4f430ead16d5e6b13aaa|
|result.json|0287ffe3d611bdbc1d2df81a16ab8950c6f0b0b917cb8b5459e5e575abf99009|f10ffde981035a4eb12ce5145a2bbefb687c6b4874523db1ee0883920dc972f3|
|writer-permissions.png|7e036f557ab958c9923fb9310047aa3eb5f21c78e9f99d631ea9ebe29e493a2a|ca3fafa00c6a2a179ac780748ca2b120ae503c17d8f2d4ccc8ded92c16b66a5a|
|reader-permissions.png|44fd17654f02274067b21a3f1ebdc25726faadb2ca16e3ef8c70e1f8f95cc0c5|68e624fd440908bb24cf0a9111205919767d56fd8b45286ca5e8e37c2c7e6bce|
|activity-sources-before.png|04053ebafcbf923339ed467858147ddb03e2e7a40c60e48645709b3d7ec171f6|22ee93ab2331731e5ccae95a4f1b10448fbc7bcdfa1fd780b53742eeaa68c17a|
|reader-revoked.png|05d7c3c4dd246a433c39b46c773d3f55a09865ab904f7a716b6f49bcd4dfe131|4dffa3877f0d2ddfb26708746a4d3cea04c7bdfa2cb4e56b1f7d9a48ca09c0a3|
|writer-revoked.png|b149e0362486148143062eb3fefb41bfeffadc983fa64221c8828b2f867108e6|9739a5ee087f381bfaf11cb99eacc5e69c2ca77aca41d5b1a4a0e46bcb2abf30|
|seed-initial.log|c4f48f7949c816de25d9e8601e59c7ca68d0be52d6a0c0765a63a84da6c481d8|同左|
|seed-delta.log|b38657d9e45183453b628a5cb8d20e2da13309d40d85a9d918301d71f2e5ce95|同左|
|guest-crash-buffer.log|不适用|fb95ddfcd4c4110a1516ac1460285fb623d57550299744765fb6d3f4f48a62|

独立历史组合 native19/19 及原 U1 继续保留，不能冒称本次最新的19个native测试重跑；本次仅两份实际SDK原all。真实设备/正式许可、数据业务承接以及跨端发送仍待各自门禁。
