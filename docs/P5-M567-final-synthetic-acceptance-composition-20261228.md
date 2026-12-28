# M5/M6/M7 最终合成验收组合候选（不代表结项）

两个精确父 `80098c9371e8cc95da138b5524d90f2cf74ca9e0`（最新产品源码：M5HC Compose/D8 修复）与 `6219fac51f50d61d4f562aa110eee43cbe1b0722`（仅 M6 前台诊断测试夹具）；共同祖先 `b1eda4fce7cf9b109b893732a4498a70135ec18e`。各父增加3/5文件，路径交集0。真实双父组合，原八文件按 Git blob 原样纳入，另增本说明。相对产品父，只增诊断5文件与本文；没有生产代码、Gradle/依赖/权限/schema/真实 SDK 或签名变化。原构件、原两个候选、main、桌面 CI PR、日用均独立，未触发实际 CI。

## 原始证据不混算

1. 80098c9 的 M5HC 实际 Windows strict assembleDebug/assembleDebugAndroidTest 已通过65/65，旧 b1eda4f dexBuilderDebug RED 保留；真实 aapt/SDK36/权限/DEX、签名通过，javap 原失败类已无 NON_LOCAL_RETURN 标记。责任人报告的新 app SHA256 `d128501bff0147a80500376b527226eb6e982f065a957ef1c5c78e4720b467d2`，test `603b67fae0fc9773d709f3f04c6db2cf2b8212a8a58386581f056aba97e01ac4`，独立 GREEN JSON SHA256 `fefc426de082b2af3ad4aef7d172a730996fbf91feca20c913a95856466f9aba`。此为原父的证据，本次组合不是已构建的新APK。既有原冷 SDK aggregate RED 不解除。
2. 原 M6 合成16KB native17/17，前台 UI 曾受 Activity readiness 系统夹具阻塞；后续4KB明确到 A 成员认证、创建操作与Save后出现可见性超时，真实保存/刷新根因未证实。6219fac 增固定阶段/计数及有限只读查证，不变更业务、保存次数、授权、等待，不把诊断结果算通过。参见 [夹具原证据](P5-M6-组合复查前台诊断夹具.md)。
3. 原 M7 模式只允许合成试验。之前的原生/双页报告绑定各自精确构件；实际 BLE 启动仍缺 API36 attempt-bound 加密证明，保持关闭。新共享claim的7项回归必须按新构件区分旧4项+新增3项。

## 实际组合检查（非 Android 实机）

在独立云端临时目录，15个测试输入与冻结父精确 Git blob 一致；恢复并核对10个既定摘要 Kotlin2.0.21/JUnit4.13.2 编译依赖，不改项目锁。实际运行：

- 纯 JVM17 / JDK21 : ExperimentRevocationsTest 7/7。
- `python -m unittest discover -s p0 -p test_m567_foreground_claim_source.py` 3/3（包含原2项 + D8结构专门负控）。
- `python -m unittest discover -s p0 -p test_apk_candidate_permissions.py` 5/5（纯合成 ZIP/mock aapt）。
- `python -m unittest discover -s p0 -p test_m6_follow_diagnostics.py` 7/7。
- Python AST 全部有效。没有云端真实 Android 编译、aapt/签名、AVD/手机或生产数据。

## 下一轮本机验收

先核对本组合冻结 commit/tree/依赖及被测 app/test artifact SHA、签名与专用 AVD 身份。保留80098c9新M5HC真实 D8/aapt 证据；如按新组合源码正式声明构件，必须精确核对 app 是否逐字一致，重新构建已变更的 M6 androidTest 且验证测试构件与 app 独立 SHA。用真实锁屏/Activity readiness + 当前随机 run ID，原 M6 的真实四次单次 Save 和原断言必须完成。新诊断只在原失败时记录结果，不重复写入、不掩盖旧 RED、不延长等待。4KB/16KB依资源先后安排，M5冷稳定性、M7实际 BLE以及真实手机/供应商/数据同步仍各自独立未验项。不得把合成验收收口写为所有生产健康设备已经接通。
