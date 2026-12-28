# 统一来源质量组合候选：HRS 直连围栏 + V1 时间证据

共同父 `7a7bc09a9b31ee5997414bc3c2fae41c40139647`；合成两条分别领先一个提交的独立候选：

- `a061fe6cc4df2a3d2e85bdd1215eeb0fa14e0cda`：HRS 已报告零 bpm 在直连解码与直接提交合成运动场次两条路径均拒绝，显式缺测和功率/速度/踏频的零保留；冻结 M7→统一来源→P1/P2 承接8组。
- `15b8506bd797007b85e7d32df64a25fedb42d9f2`：UTC_ONLY、OFFSET_ONLY、IANA_AND_OFFSET 的只读精确时间证据 V1；不猜 offset/zone、不截断、没有 Body/Change 或任何读写授权语义；M5 原生事实/fence 与 P1/P2 合成相接。

两个候选各6文件、无同路径冲突；全部12个文件内容原样保留。合成仅加入本说明和组合验证入口 `check-combined-quality.py`，未重写底座、合成检查、P1/P2、R0、HRS 或 V1 任一源码。原父分支保持不动。

## 组合验证是同一真实源码，不借用旧回归

旧 V1 的验证清单选择共同父的旧 HRS 代码；单独执行其原脚本不能证明合成后的源码。保留原清单字节，在临时目录逐一验证其55个原始 blob 后，仅替换 V1 编译输入中的三个确切 HRS 变更（`SportInputs.kt`、`SportInputsContract.kt`、`TelemetryContract.kt`，均核对 a061fe6 的 blob），其它当前统一源码/测试/运动夹具比对旧冻结 SHA。确认实际 Kotlin 源码集合只包含这31个原始文件加 V1 单文件。在该合成源码上使用**原** V1 check.py、原测试类与独立 M5/P1/P2 冻结证据，运行后再使用**原** M7 bridge/check.sh 编译合成源码（含 V1）与合成承接8组。父清单不修改，也不复制旧规则。

```bash
python3 mobile/health-source/check-combined-quality.py --deps /path/to/locked-jars
# 无完整 Git 对象时可显式提供：
# --frozen-time-root <原time-evidence冻结导出目录>
# --frozen-m7-root <原m7-bridge冻结导出目录>
```

两者的原冻结路径与字节证据详见 [time-evidence/README.md](time-evidence/README.md) 及 [m7-bridge/README.md](m7-bridge/README.md)。脚本不会发起网络、构建 APK 或读真实设备。

## 实际执行与验证

|实跑项目|结果|
|---|---|
|源代码/冻结证据|109个实际读取文件逐 Git blob SHA 校验，12个固定 jar 摘要校验通过，两补丁无冲突|
|组合 V1 JVM|37/37（V1 12、冻结 M5 9 + 5、冻结当前事实承接11）|
|M5 冻结原位 SQL 查询合成探针|12/12|
|统一源完整 BoundariesKt|两个组合不同编译入口均 exit 0；分别34条既有 PASS 输出组，运动18夹具 SHA及 FTMS 54001 个合法 + 11535 个超界编码通过；不能把两次相同回归记为68项独立测试|
|组合 M7→统一源→P1/P2|8/8，保持设备回调无可信源ID/time时不能成为生产记录|
|独立冻结 1015013 原 Kotlin 数据合同全向量|P1 92/92、P2a 107/107（含不可变序列/原值）、P2b 126/126（含字节边界、原单位、缺测/零、HRS来源时钟与不可变性）；实际15个冻结 runner/源/向量/锁 blob 核对；使用原 Kotlin runners，不调用 Rust 或改写规则|
|独立冻结 R0 oracle 60c81e0|原5份 blob，IANA 2026f；10投影、26非法批、18 raw JSON+5 wire、7序列/30次尝试，全绿|

组合验证入口完整退出0，stdout日志 SHA256 `37178cd202c2fa503e620ff5c6a0d3ce5fa4608459f8715c8e9f933aa8d487c0`（SQL runner 的12项逐条 stderr 同时确认通过）。JDK 21.0.13.1、Kotlin 2.0.21、原 Jackson 2.16.1、原 JSON jar。冻结源文件基础相同，不叠加历史数据作为本次新通过。

独立合同复跑只执行 1015013 的原 JVM runner：在冻结源码和已核验的 Kotlin JAR 下，将 P1/P2a/P2b 的 `kotlin/*.kt` 一次编译，分别执行 `exchange.ContractTestKt`、`p2.TypedContractTestKt`、`p2b.RunnerKt`（P2b 输入先经原 `boundary_vectors.py` 展开）。Rust 独立合同本轮未重跑（云端无冻结 Rust 工具链）；原双语言验收来自已冻结的 1015013，不能沿用为本次实跑。R0 使用原 Python oracle，未改任何原清单、既有交换版本或协议。

## 激活与承接结论

这是云端隔离质量组合，不是 App 接线。V1 仅结构一致性，不能将 M7 的未知设备测量时间、回调序号或接收时刻伪装成已授权事实；HRS 零值不被 V1 绕过。M7 真实 BLE 激活硬围栏 `c09f31fdcba16e0a6f4e9c61a1c0d2a5cfb80812` 保持关闭，不申请权限、不创建真实连接、不触碰手机、Android/Windows实际构建、日用版、main或远程 CI。原 M5 冷态聚合 gap 仍独立未通过；本组合没有提升真实厂商、设备、采集、照护或同步状态。后续只在获得独立来源身份/时间/安全证据、真实当前成员租约与已确认本地事实之后，再评审原生同成员加密账本、显示、交换与回执接线。
