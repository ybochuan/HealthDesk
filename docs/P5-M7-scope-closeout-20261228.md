# M7 关闭真实 BLE 的合成阶段结项 · 范围、最终验机门禁和移交（待实跑）

本文件不代表四个原 P5 M7 里程碑已完成。冻结审查基线：产品 `80098c9371e8cc95da138b5524d90f2cf74ca9e0`，与 test-only M6 `6219fac51f50d61d4f562aa110eee43cbe1b0722` 组成 `87c34938389abf10dc8d9d846d75722a2c343a1b`；该组合的 M7 entry（blob 8467c7c0）、实验撤权7项（9803cf00）、英文 fixture 文案（6382cb0d）、凭证 UI readiness（b6481354）与 80098 逐 blob 相同。真实 BLE SDK 启动硬围栏 `c09f31fdcba16e0a6f4e9c61a1c0d2a5cfb80812`；统一来源证据 `f86611719c006665aa76f2d3c4000604153ae2de` 单独保持合成，不加入 Android 原生 APK。构建代理如继续追加 test-only 守卫，以其最终冻结源码 SHA/实际签名/app及test APK SHA 为准；本说明及验机 harness 不改变产品或验机中的 APK。

## 对照原计划，不混用历史合成子编号

原 [P5 技术规范](P5-Android客户端与桌面同步技术规范.md) 及 [A16-G11](P5-Android16原生底座深化与验收.md) 中 07a–07d 不是 [旧 BLE 合成专项](P5-M7-BLE合成验收.md) 表格中的四个局部任务编号。

|原 M7|真实现状|结项可计范围 / 未通过门禁|
|---|---|---|
|07a 仪器登记与 F5 标准 BLE 秤试点（依赖 M5）|已有四个 SIG 夹具 decoder：WSS、BLS、HRS、HTS；固定合成对象身份、原 owner/epoch/lease、前台撤销、重放/异义和退出；独立 m7NativeLab 只运行合成 session。API36 detached callback/driver 真实类型编译过但不进APK、无安全来源使真实启动不可用。|只可关闭“合成预演/禁用保护”范围；物理仪器型号、固件、用户显式绑定、当前本人原 lease 的真实接线、对一次原 LE GATT client 的独立加密证明、丢配对/断连/重新授权/弱信号实测与 M5 官方冷日聚合前置门禁未完。没有真实设备登记/F5。|
|07b F1/F2 双桌面演练|该 Android 合成实验不建立设备/桌面通道或业务数据；本次组合验证对象仅 Android 独立候选。|没有新的双桌面身份/授权并发、恢复、冲突、去重和撤权实证。原桌面独立验收不等于07b。|
|07c 依07b与M4先连体重业务记录与旧R3关联|M7 Review 仅合成 callback seq、接收时间及可空设备本地时间，无稳定原记录ID/可靠版本/测量绝对时间证据；无写库、outbox、R3回执、桌面接收入口。M4原手录体重候选不等于系统/设备采集同步。|未打通；不得改标 android.manual.weight、candidate.hc 或把临时 seq 充当记录ID。须未来独立真实本地事实、重复/撤权/可靠版本、跨端授权和原子回执。|
|07d 五项、作息活动、其他领域逐域扩展|血压/脉搏/体温仅合成原帧。WSS BMI/身高不是体脂；无 M7 BCS/PLX。独立统一源 f866117 已有 BodyFatPoint、运动功率/踏频、P2 typed contract承接证据及只读 UTC/offset/zone V1，均非当前 Android 生产接线。|没有分域真实设备读取、加密账本、数据存续、去重/审查与同步。无生产开关。血氧、体脂以及其他设备型号不可宣布支持。|

公开 Android API 36.0 的 encryption-change 广播只带设备、transport 及加密字段，不带此次原 client/连接代次；36.1 新查询也仅设备+transport。当前冻结 36.0 不可证明所需独立 client-bound 安全条件，不以 bond/GATT连接成功/时间顺序/相同地址、伪造安全状态或强升 SDK 绕过。证据见 c09f31f，保留关闭边界。

## 最终新 APK 验收准备（本版尚未上机）

历史 fbbf9dd / 3506213 的 4项撤权及5项前台和 cf7d6b 旧组合签名构件结果只能标注旧候选。最新前台修补后的 `ExperimentRevocationsTest` 为7项（在 80098 与87c349的 blob 一致）。独立组合产品每类实验属性互斥、独立 debug 包/构件目录、release 禁用；M7只允许 `-Pm7Lab=true -Pm7NativeLab=true`，严禁同 M5/M6 等一起打开真实入口。本次由统一构建/验机代理准备最终包，先按官方 aapt 实跑 exact permission/SDK/package/DEX 围栏、apksigner 核验两包一致性及分别冻结 SHA。M7 manifest 必须只有原 USE_BIOMETRIC 和该包自己的非导出接收器权限；无 BLUETOOTH、HC、网络或定位；已编译真实 GATT SDK driver/回调类不进 DEX。先冻结构件再跑验机；不安装日用构件。

两个新专用合成 AVD 的约定是：

- `emulator-5592` = `HDM7Final4KSynthetic`，实际 `getconf PAGE_SIZE=4096`；
- `emulator-5590` = `HDM7Final16KSynthetic`，实际 `getconf PAGE_SIZE=16384`。

只有验机代理明确取得隔离 AVD/ADB资源、对应端口空闲且从专用镜像建立，验收者才能使用指定 serial。实际 API必须36、qemu=1。代理先安装本次两份相符构件、配置仅合成系统PIN和英文UI。禁止真机、物理蓝牙、改真实密码、重置真实数据、打开权限或使用真实健康数据。本 harness 不创建/安装/清数据/配置任何 PIN。

新版 `p0/verify_m7_final_fixture.py` 取自历史 `3506213` 的原5项前台场景并补 exact admission：严格两组 serial/avd/page 白名单、实际 SDK/qemu/page、已安装 app/test 各单一 base.apk 的 SHA-256 与冻结输入一致、exact instrumentation runner 与目标包，开始/两阶段之间/结束重复核对。任何失败即停。合成 PIN 只通过 stdin/隐藏输入；不自动重试认证。不得以历史4项/0测试或一个 OK 字符串冒充7项：native结果必须收到7个确切测试方法 start/success 且完成码为-1、OK(7 tests)、没有失败/跳过；只打印无健康数据的聚合结果。

```powershell
# 合成代理核准实际 adb 路径、当前两个 APK 的冻源摘要后，逐 serial 执行。
$env:M7_FIXTURE_ADB = '<已核验的 SDK36 adb.exe>'
python -B p0/verify_m7_final_fixture.py --serial emulator-5592 --avd HDM7Final4KSynthetic --page-size 4096 --app-sha256 <最终AppSHA256> --test-sha256 <最终TestSHA256>
python -B p0/verify_m7_final_fixture.py --serial emulator-5590 --avd HDM7Final16KSynthetic --page-size 16384 --app-sha256 <最终AppSHA256> --test-sha256 <最终TestSHA256>
```

逐页实际需达到：7/7原生撤权原槽测试、5/5运行时前台合成场景（本人 A run+明确退出恢复，导航撤销，锁+新 A 不恢复旧状态，委托 B 不出现 M7，离开前台后锁定且旧状态不泄漏）。前台/返回时机沿用真实 `verify_android_auth.open_slot` readiness，不发送系统凭证直到正确 prompt/field 就绪。记录最终源SHA、两构件SHA、实际 page、每页 native及UI输出、exit0。不得将部分成功、过期包或不同签名写成最终通过。

**本次仅静态预检**：新测试先因原脚本没有目标校验函数而 RED；新 harness 的纯 Python 模拟设备/构件/仪器回执检查5/5，AST valid（含非白名单/错API/错页/物理/错SHA/分包/不安全路径/错runner/缺项/重复/失败/忽略/假终码拒绝）。未调用 ADB。新的 4K/16K 各7+5 仍**待**统一构建/验机交接和实际运行；用户当前要求结项，只有证据成功后可标记合成关闭功能阶段，不勾销原07a–d、不合 main、不开放真实BLE、日用APK或真实同步。
