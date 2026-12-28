# M1–M4 与 D6 现行主线的独立整合候选（2026-12-28）

用户明确授权先合 M1–M4。以现行 D6 main `f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88` 为主父，以冻结 M4 归档 `61d85c9e00d6d6ca2195e1b7c4d89f40ac4df446` 为第二父。共同祖先 b3d07cb6f022f2642bcf07cb300dd4a16141f0b5（PR #17 M3 已合）；两边分别19/16提交。M1/M2 联合巩固 `e0ff3f4e5cd9b7c3a6e9a60f8117d46d5a5fb2c3` 已是 M4 祖先（27 ahead/0 behind），不能再次合并旧快照。

## 依据与范围

- M4 最终产品冻结 [6beaa5d90f56cd36807be22ca16d454ac7cd6e3d](https://github.com/ybochuan/HealthDesk/commit/6beaa5d90f56cd36807be22ca16d454ac7cd6e3d)。其直接后继61d85c9仅5项文档/前台验收driver变更。虽 feat/p5-m4 原分支名不再显示，远端精确提交、内容和 Git 祖先均可查验，不使用含 M5 的后继代码。[M4 原验收](../P5-M4-v1.5本地验收.md)。
- M4从 b3d07cb 差异151文件：Android独立工程、P5设计/验收、p0合成测试工具、仅两个桌面测试路径 `p1/core/src/device_transport/tests/accounts.rs`（只增加 `mod m4_tests;`）及 `m4_tests.rs`。没有桌面产品网络、数据、协议实现、D6或CI改动，无M5/M6/M7产品目录。
- 当前 main 从同一祖先差异37文件，与 M4 文件集唯二交集 AGENTS.md/PROGRESS.md。两个文件均无删除、只有历史增补；按原祖先匹配行进行两边插入，验证原两父全文都是合并后的逐行子序列。AGENTS 199→D6 206 / M4 225 →整合232行；PROGRESS 1821→D6 1894 / M4 1940 →合并2013行并追加当前整合声明；共同开头插入点 D6与M4均保留。不以历史候选条目否认后续用户决策。
- 直接采用 M4 Tree 保留 Android gradlew、二进制设计图、现成锁/源码与文件模式，覆盖 main 相对祖先的35个非历史冲突原blob；不重生旧D6文件或更新签名身份、TLS机制。以main为第一父保留正式历史。新增Android app 与现有桌面仍独立程序、只对齐契约与数据边界。
- 不纳未通过 CI #18 的候选（原 workflow 仍旧main版本）。M5/M6/M7的全部工作保持独立；本次不启真实医疗设备、系统权限、原生网络生产监听或日用版安装。

## 静态及合同证据

实际读取的 main 与 M4 逐 blob 一致：R0 四合成fixture（batch.schema.json/golden.json/scenarios.json/raw-cases.json）和 `p0/verify_mobile_contract.py`、`p1/core/src/ingest_contract/m3.json`、device_transport.rs、ingest_contract.rs、ingest_ledger.rs、device_transport/tests.rs。D6 `docs/error-codes.json` 与M4相比唯一变更 filesScanned 146→147，错误码本身不改变，采用现行D6 blob。

云端实际源码静态判断：
- 从 D6 main.rs 重新提取原生 IPC：236，顺序与 M4 计划 handlerReferences 逐项一致。P5任务表重新提取50项并与JSON完整一致。
- Android原 build.gradle compile/target/minSdk 全36，实验仅 `-Pm4Lab=true`、独立 build/m4Lab + .m4、候选release禁用、默认src/offline。实际普通manifest仅 USE_BIOMETRIC，独立实验manifest才有 INTERNET/ACCESS_NETWORK_STATE/NEARBY_WIFI_DEVICES；普通 `M4Entry(gate, geometry) = Unit`，未将实验网络权限/入口装进默认包。静态结果不是新 APK 实测。
- 八张设计图实际从冻结远端恢复，Git blob 8/8 与远端一致；算法/测试输入已从49个冻结文件读取。云端13个既有 Kotlin/JUnit/Jackson 摘要核对成功。但本轮随后 cloud exec 断线、恢复超时45s；因此不得把尚未实跑的完整 Python 规划/R0、JVM合约、PKI helper 或Android原生验收记绿。待恢复云端继续纯合同门禁，不占用日正在优先处理的本机验机。

## 既有证据与新冻结后必需的验收

|阶段|原精确文档/证据|新整合待验（不转记）|
|---|---|---|
|M1/M2|[联合巩固](../P5-M1-M2-v1.5联合巩固验收.md)：原21/21双页，真实合成系统凭据、迁移/撤权/回滚；[M2](../P5-M2-v1.5本地验收.md)与[M1](../P5-M1-v1.5本地验收.md)维持原证据|新源码普通APK无实验能力、Keystore/SQLCipher基本回归、权限/双语/窗口；完整非空HDMB仍明确拒绝，物理设备/故障独立|
|M3|PR17已合main；[M3记录](../P5-M3-v1.5本地验收.md)绑定原 Web420、浏览器46、Rust729双构建、旧版拒写|新整合树默认/候选IPC、R3双端回执/数据隔离；真实合并PR CI|
|M4|[M4记录](../P5-M4-v1.5本地验收.md)真实Android16单合成AVD × Windows回环双槽/跨窗原批续查，冻结6beaa5d Android17/17、Rust默认与显式各6/6（两个ignored按外部真实夹具独立），实测失权/网络变化及默认APK隔离|新整合实际普通及实验 app/test 严格构建、真实aapt/DEX/签名哈希，专用合成AVD原生回归及R3边界；T01–T11仍未全闭、真实双设备/真LAN、正式相机扫码/证书、实际桌面批准/长期授权/在途撤权/物理折叠/断电与生产发行未授权|

### 可执行门禁（以新冻结 commit/tree 为准）

1. 云端离线 `python -B p0/verify_mobile_contract.py`，`python -B p0/verify_p5_plan.py`；实际 Python `python -B -m unittest discover -s p0 -p test_m4_enroll.py -v`、`python -B -m unittest discover -s p0 -p test_android_auth.py -v`、`python -B p0/verify_hdmb_m0.py`。原 M1–4 Android JVM :contract:test 必须保持全量；锁定依赖、SDK36，不降级。
2. 本机在当前M5–7验机空闲后，新树独立工作区，严格 offline/verification strict，普通和 `-Pm4Lab=true` 分别构建 Debug/AndroidTest/Lint，实验 Release 禁用；真实 aapt 权限/DEX/签名及独立APK SHA。M4 两端合成原生 fixture（原M4文档命令，真实数据/手机/日用不得替代）。确认实际合成16 API与指定身份，不伪造验机通过。
3. 桌面仅一次新 PR 完整现有 workflow，检查精确冻结 tree 与全量成功；原D6版本真实来宾及未验记录仍单列。既有 CI #18 及 Release 红灯修复不能自动进入本支。待负责人安排，暂不开PR、不触CI、不合main、不发布。

结论：M1–M4 源码/已验合成范围可作为独立合并候选保留，真正用户生产同步、真实手机、正式发布均不冒称完成。
