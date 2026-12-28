# P5 M5 · 厂商同步合成候选交接（2026-12-28）

**范围**　[专项 V1.0](P5-M5-V01-V06-华为与OPPO健康同步实施方案.md) 的 V01 证据结构、V02a/b 第一批合成规则、V03/V04 禁用骨架。[实施计划](superpowers/plans/2026-12-28-vendor-contract.md)与本页共同记录执行结果。P5 分母 50 项、T01–T11 不变。

- 独立分支 feat/p5-vendor-sync-contract-20261228，基线 89c64bc05450ff93869d91dbf5f770ca18618b5f（05e WIP b7f4226）。最终 Kotlin 树对应 **82c0308c2a7500e22bf77fd17dae46c67be42d94**，其后仅交接文档。补丁包以 commits.txt、tree.txt 和 SHA256SUMS 为准。
- 决策记录：合成规则和测试一起放到 mobile/android/contract/src/test/kotlin/org/healthdesk/contract/vendor/，不新增模块，默认 :app 和 :contract 主源码不能调用它们。以后如迁入候选源集必须重新审查依赖、权限与原生门禁。
- 5572efe 固定原专项和计划。44821c2 的 Access.kt 及 AccessTest.kt 定义逐厂商、地区、路径、版本、指标、操作的证据与拒绝规则。公开材料示例 O1/O2/H5 只作记录，DOCUMENTED 永不授予访问。合成外所有路线关闭，Huawei 和 OppoChina 只返回 Unsupported。没有动态加载或回退。
- 43a3cc8 的 Facts.kt、Pages.kt、PagesTest.kt 定义合成身份、冻结十进制体重、时间、睡眠、整日步数、可靠版本、删除及分页。要求读窗完整确认、本人 SYSTEM ReadScope、来源/账号分区、前台、许可、epoch、代次和期限一致。版本只比较同身份同 client 的可靠正数，同值重放幂等。同一签发者的 ID 删除终态仅属夹具约定。基线固定 C0 后补变化，旧页、循环、跨范围、冲突和错误整页拒绝，游标过期要求重建。单线程内存状态只证明决策和替换语义。
- 5e99d98 将合成入口接入同一 Adapter，混合变化流调用前同时核变化与删除能力。82c0308 按独立复核补本人逐项授权（默认全拒绝）、观察到失权或时钟倒退后停止该 trace、先核行合法性再判墓碑。每次构造 Fixture 是一个独立合成情境，测试输入 Live 不是系统签发的证明。不能据此声称跨进程旧票或墓碑恢复已经实现。

## 可复核结果

在仓库根运行以下命令。原工程入口和隔离路径分别计证。

```sh
python3 -B p0/verify_p5_plan.py
python3 -B p0/verify_mobile_contract.py
cd mobile/android
sh gradlew --offline --dependency-verification strict --no-daemon --max-workers 1 :contract:test
```

| 层次 | 实跑结果及证据包内日志 |
|---|---|
| 原工程 | 初始 Wrapper 无缓存连接失败，另取 8.11.1 分发包，SHA-256 与仓库 f397b287023acdba1e9f6fc5ea72d22dd63669d59ed4a289a29b1a76eee151c6 一致。原工程 strict offline 重跑在配置阶段找不到 com.android.application 8.9.2，未执行原工程 :contract:test。见 gradle.log、root-final.log。云端仅发现 JDK 21，未验证项目 JDK 17 toolchain 或 Android SDK。 |
| 直接 JVM | 仓库锁定 Kotlin 2.0.21、JDK 21 target 17、JUnit 4.13.2，13 个最终临时 jar 逐个按 verification-metadata.xml 校验。全量编译 contract 主源码及测试、使用原 fixture 与 17 个测试类。原 46，新增 19，最终 **65/65**，见 final-jvm.log。 |
| TDD | baseline 46/46；access-red 3/50 失败 → 50/50；pages-red 7/58 失败 → 58/58；review-red 2/62 失败 → 62/62；late-red 4/65 失败 → 65/65。RED 使用临时拒绝声明或前一版行为，失败输出与声明快照单列。 |
| 仓库外隔离 Gradle | 原锁文件与校验元数据副本，本地 Maven 工具缓存，严格离线，临时 JavaExec 直接调用锁定 Kotlin 编译器和 JUnitCore。首次缺 jackson-bom，补齐已锁元数据后 desktopGolden 因临时工作目录错误加上 7 个预期失败；改回 contract 工作目录，不改断言。最终清空输出路径后重编，**65/65**，见 isolated-setup.log、isolated-red.log、final-gradle.log。此路径不加载 AGP。 |
| 边界与负控 | P5 50；R0 IANA 2026f、10 投影、26 非法批、18 raw、5 wire、7 序列 30 尝试通过。默认模块静态核对仍为 :app 与 :contract，锁、依赖元数据、构建脚本、manifest 和主源码无差异。仅编译 main 成功且无 vendor 输出，单独消费方 import vendor.Huawei 按预期 unresolved reference。见 boundary.log、negative.log、p5.log、r0.log。 |

## 仍待验收

1. V01 逐项个人资质、版本适用范围、留存和转交许可未闭合。没有获取真实账号、凭据、资料或整合 SDK。无自动切换或未知文件解析。当前不支持正式同步。
2. V02c 需在独立加密成员库验短事务、审计、崩溃恢复、过期重建、墓碑延续、失权与旧库兼容。待核冲突目前拒绝整页，不维护持久待核队列。V02d 补跨来源投影去重与中英浅深 UI，V02e 仅在有官方文件规格时验证单次选择、解析和取消。
3. Windows 恢复项目离线缓存后先重跑原入口，再按 05e 接续记录使用唯一授权的合成 AVD 验 Android 原生。国行 Find N6 优先核 API36、地区、App 版本与非敏感入口。Apple Watch 可选。真实 V03/V04 还需平台许可、本人授权和合规隔离实机证据。
4. 未执行 Android APK、实机、Room/SQLCipher、桌面收发、真实健康数据、网络同步或 CI。V05/V06、R0/R3 新来源、M6/M7、主线与日用保持原状。
