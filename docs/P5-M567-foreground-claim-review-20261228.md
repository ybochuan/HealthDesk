# 三路组合复审：原 M4/M5 前台授权槽不可无主启动

基于证据候选 `7d64fda8327aa6a554e8b55ff468c8ae1c693635`（原构建仍冻结 cf7d6b）。GitHub Compare 对 caf9db2、6fc317e、c09f31f 三父均 ahead、behind=0。原 M5 父的 HcLedger/HcAuthority/HcPages/HcSteps、DailyStepRules、锁和 manifest 均未在组合 diff 内改动；MainActivity 逐字等于 6fc317e 的内容加一行 M7NativeEntry(gate)；MemberGate 与 ExperimentRevocations 原样来自 c09f31f。

## 发现与修补

原新撤销槽的 legacy() 可在 retire 正在执行、其 cleanup 曾失败或已有独占 owner 时返回 false；MemberGate 旧 experimentRevocation(Unit) 却丢弃该返回值。M4Entry、HcLabEntry、HcEntry 不核对，仍可露出启动按钮/触发工作；外部取消也没有其本地 revoke 可调。这是源码语义缺口，未在实际 Android 上触发或发现数据泄漏。原合成模式互斥降低常态碰撞概率，不应替代拒绝路径。

- 复用现有独占 Claim，新增 claimForegroundExperiment(epoch, revoke)，检查本人/代理原既有会话（不增加代理权限）、原 epoch、设备、前台、原活跃 authority。claimOrDispose 未入槽即清理未启动的 local controller，异常封闭；不替换 incumbent，不持 slot 锁执行外部回调。
- 三实际 M4/M5 入口只在自有 token 已准入后启动/呈现操作；HC valid 初始 false。明确拒绝状态和退出按钮。onDispose 仅释放精确 token，不能清除更新 owner；普通组件自行释放不递增 experimentGeneration，避免其 remember key 在正常重组时自激重建；外部 cancel 仍递增。既有 M7 claim、scope/SQLCipher/HC/真实 GATT 及权限、构建文件未动。既有 legacy 槽方法和原4测试保留，但三个生产调用位不再使用空 token legacy 接口。

## 证据

- Kotlin 2.0.21、JDK21、JVM17、JUnit4.13.2，冻结仓库校验元数据与实际编译器/stdlib/JUnit/Hamcrest 摘要一致。目标 API 最初缺失编译 RED；临时最小空壳具备签名但不清理时，新增3项全部真实失败，旧4项通过；实际修复后7/7（旧4 + 新3），退出0。覆盖拒绝本地销毁、已有 owner 不覆盖、旧 token 不清新槽、失败 cleanup 拒绝后来的无主操作、未启动 cleanup 异常封闭。
- `python -m unittest discover -s p0 -p test_m567_foreground_claim_source.py` 基线 RED，修复后2/2静态 topology（含三个真实调用位），验证 gate 限制、精确 release、初始有效性、启动条件与 generation 边界。
- 本批没有完整 Android/Compose SDK 编译、APK、真凭据 UI、模拟器/真实手机、网络或真实健康数据。需要后续独立合成整合树重新编译普通与受影响 M4/M5(M5Lab/M5Hc)/M6/M7，按冻结原用例数量和新增3项分别验收；真实设备/日用/main 不动。原 cf7d6b 签名构件与当前进行中的两页验收仍独立，不可转为新源码证据。冷 HC 聚合缺口和真实 M7 BLE proof 仍阻塞。
