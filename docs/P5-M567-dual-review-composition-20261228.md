# M5/M6/M7 三路合成候选：授权前台与 APK 审计双修补整合

共同父 `7d64fda8327aa6a554e8b55ff468c8ae1c693635`（上一实际构建的产品冻结 cf7d6b，设备验收仍针对该批原签名构件）。本候选真实双亲 `abf46cf56877b9a6129ff16423dbf5174ae0ffca` 与 `fe30a6443736ee9fc4342e2f0abf8614f77fc02e`；比较两个各自仅一个提交的候选，相交路径 0。第一候选8文件，第二5文件，原13文件逐 blob 纳入；另增本文。没有自动改写父 commit、旧构件/验收、日用、本机/main 或 workflow。

## 范围

前台 claim 与 APK 审核分别见 [前台改进](P5-M567-foreground-claim-review-20261228.md)、[APK 验收证据](P5-M567-apk-permission-proof-review-20261228.md)。M4/M5 拿原成员有效精确 token 才能启动，失败 dispose；release 不清新 owner，正常组件 dispose 不改 generation。精确 APK 的 aapt 权限/SDK 报告及前后 SHA，拒绝孤立权限文本，不降低原 DEX 隔离门禁。只读检查旧已冻结 APK 可独立做，不需要重编或安装。未开放新权限、GATT、真实健康数据 SDK、生产同步和发送。

原 [构成方案](P5-M567-composition-candidate-20261228.md) 与 [实际构建证据](P5-M567-composition-verification-20261228.md) 原样保留；它们的旧结果不能冒称本候选：

- 原 ordinary / M4 / M5 synthetic / M5 readiness / M5 HC / M6 / M7 native 的六个实验属性互斥、15组双flag拒绝、M7 module必需、readiness ABI限制、各自构件目录、独立 manifest/依赖/锁/测试源集和实验 Release 禁用，build.gradle、settings.gradle、主/各实验 manifest、锁和 verification metadata 未变。
- M5 既有事实账本和冷 SDK RED 未变，M6 UI/业务账本未变，M7 native 入口与 detached official API36 平台验证保持关闭，不能将权限门禁当真实 GATT link proof。
- APK 工具仅加强，从同一 APK 读权限和 min/target36，保留旧类/隔离负控；M5 readiness 单独的 ABI 验证器与配置日志检查器未变。此次没有实际运行官方 aapt，历史构件权限报告不是新版工具的实跑证据。

## 本候选独立重验

云端独立临时目录，实际 JDK21/Kotlin2.0.21/JVM17/JUnit；Python3.12。11份代码/测试输入的 git blob 与两个父候选完全一致，修正临时测试副本尾空行至精确一致后再运行。

- 纯 Kotlin `ExperimentRevocationsTest` 7/7（原4、新3，0失败）。
- `python -m unittest discover -s p0 -p test_m567_foreground_claim_source.py` 2/2（核对三实际 calling sites、精确 token、授权条件和 generation）。
- `python -m unittest discover -s p0 -p test_apk_candidate_permissions.py` 5/5（纯合成 ZIP 与 mock aapt、无真实 APK 或设备），Python AST全部有效。
- 原配置与关键围栏输入逐 blob 核验：`P5-M567-composition-candidate-20261228.md b8683273a6`；`P5-M567-composition-verification-20261228.md 8ec346b9b5`；`build.gradle 6672f8224c`；`settings.gradle a5ac20f03c`；`AndroidManifest.xml 87c3f4ca00`；`AndroidManifest.xml 16b93a612f`；`AndroidManifest.xml abb4102883`；`AndroidManifest.xml fc2000448c`；`m5Hc.lockfile a68b3c864e`；`gradle.lockfile e7dca7b0de`；`gradle.lockfile 836625a126`；`verification-metadata.xml 1411e81e73`；`MainActivity.kt 7ce3eb2690`；`HcLedger.kt f81c530d95`；`M7NativeEntry.kt 8467c7c0ab`；`DetachedM7GattCallback.kt ae56493e13`；`verify.py dd871d2f10`；`verify_m567_configuration_logs.py 126fd55c14`；`verify_m5_readiness_apk.py d670c18269`。与共同父一致。全部代码/测试、旧历史证据与两支新证据均保留。

## 启用前未验证门槛

等待当前原 cf7d6b 两页验收收尾，不重新标记当前旧构件，也不为本候选中断现有流程。之后在新的独立冻结源码/干净树按原 H0/H3–H6 矩阵严格离线实际 Android/JDK17/Gradle/API36 构建，复核正式 aapt 与签名、普通与各隔离 Debug/App+Test APK，拒绝组合属性、实验 Release。新增撤销测试将原 M7 4项变为7项（分开记数）；验 M4/M5 synthetic/HC 的真实 foreground admit/reject/dispose、锁/失焦/切成员、取消/迟到及 M6/M7 回归，按专用 4KB/16KB Android16 合成 AVD、所验构件 SHA准确绑定。不以上一次产品 APK、历史报告或本轮纯 JVM 代替。真实冷 SDK 闭环仍 RED，真实 BLE、日用/物理机/发布保持关闭；新的完整 Windows/Android验证尚未执行。

新版 HC 工具入口：`python p0/verify_m567_hc_apk.py --aapt <已核验SDK工具> --apk <冻结构件>`。不要用旧 positional 权限文本。原候选若仅复核报告可在只读旧构件上实际运行新版工具并单独记录，但任何源码变更后的构件必须重新构建与验收。
