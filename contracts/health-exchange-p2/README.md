# P2a — 血压、血氧、体脂：独立 typed 本地事实合同候选（仅合成）

日期 2026-12-28。父候选 P1b `3b4adc15fed07dd37d2d808bb8789d773df4b9bd`（P1 `258c889232e1aff6b0a41e85ea8946e45848eed5`，基线 main `60c81e0c5292b1539a0c7206244ca6dab2437584`）。仅新增本目录，现有源、原 R0 v1、P1/P1b、手机/桌面本地账本与发送协议均不改变。

这是首个独立纯合同小批，覆盖 BP / SpO2 / bodyfat；不安装设备、不打开网络、不存储或发送健康数据、不做医学判读。两个程序保持各自离线本地业务。Rust 模块只在 test 构建中存在，Kotlin 位于独立合同目录，不进入 Android app。输出最后两列 `r0_v1` / `production_send` 永远为 false，不扩展现有 R0 类型或生产发送资格。未开发真实采集、原生存储、UI、跨端合同版本、P2b 其他3种指标。

## 实际源码背景（冻结）

- 桌面 main `p1/web/src/model.ts` 的普通 Entry 支持 bp、pulse、weight、glucose、temp 和对应本地单位 mmHg、bpm、kg、mmol/L、°C，BP具有左右/未知 context；SpO2 与体脂不在此普通模型。现有手动记录不能直接承接 kPa、完整源组、连续血氧等未设计 typed 新语义。
- M7 `2ee80914946f2d26746c0b0aae02f4e790fa50d9` 的 `m7Lab/.../SigMeasurement.kt` 枚举 BLS、WSS、HRS、HTS 合成设备：BP sys/dia/mean/pulse、状态、原始 mmHg/kPa；心率与测量时间可缺、温度原值及部位，尚无真实原生GATT或产品记录。没有 SpO2/BCS 接入。Android 05e `b7f422619aef3fff37c2aed776514a12c32821ea` 真实 HC 仅 weight/sleep/steps；不能把新类型伪装成这些事实。
- 统一来源 `7a7bc09a9b31ee5997414bc3c2fae41c40139647` 的 Source/BodyFatPoint/PULSE 等仍是独立JVM候选；有独立体脂百分比及可选测量组，没有产品体脂/血氧/血压落库。vendor `3e09dc8f993c1dae0963a740899824766f3e3aca` Metric.SPO2 等只是能力枚举，真实不授权。
- P1b 已直接检查冻结纯 HcSdkEvidence、SleepRules、DailyStepRules、ManualBatch 与 R0 解析；本次只新增 P2 typed 边界，不替代它们，不改变 SDK/M7/source adapter 或成员权限。下一步若实现正式 typed 本地模型，应依次适配源事实/独立本地投影，并另开授权同步合同版本。

## 合同规则

测试 TSV 仅载体（含合成 grant 名、预期），不是 SDK 响应/产品协议/真实凭证。两端解析为带类型的原始事实：Pressure(sys/dia/optional mean & auxiliary pulse), PercentPoint, OximetrySeries(ordered Sample list)。源/provider instance/issuer/record ID/client/version、成员、epoch、授权代次、原 UTC、原 offset 秒、可空 IANA zone、测量组、来源及 method/quality 证据保持原始形式。十进制只校验结构和百分比[0,100]，不经浮点重写、不去尾零、不自动换算。Kotlin 独立样本列表不可修改，Rust 借用只读；每案验证输入未改写，额外直接断言 16.00 kPa、10.67 kPa、18.250%、98.00% 原始小数尾及单位保留。

合成 trusted Grant 来自测试 harness 的固定上下文，不由 fact 自己选择真实权限。先核验 SELF/SYSTEM+前景、member/epoch/generation/source/instance/issuer/metric 与实际 read grant，再核验事件及连续样本半开 UTC 窗；拒绝结果完全固定 REDACTED，不输出单位/LOINC/保留资格。scope/owner、methodProof、groupProof、sourceProof/quality 仍仅 fixture 标志，真实系统必须由经审查的原生 owner/verifier 握住原始设备/SDK handle，不能相信数据标签。此处不查历史或存储，不宣称已实现真实撤权并发、版本持久化、组关联或跨源去重；可靠client/version是候选入口检查，P1原版本与授权合同继续独立存在。

|类型|严格语义与保守行为|
|---|---|
|BP 点式|一次原测量组必须两个分量（收缩与舒张），可选 MAP 与辅助脉搏；保留侧别、原状态字段，不医学解释状态位。压力单位 mmHg/mm[Hg]或kPa，同组压力单位需一致；辅助 pulse 保留 bpm，不拆发 independent pulse。无可靠组/来源、混合单位、缺分量、literal zero、方法未证明、未知质量或矛盾 missing，保持 REVIEW，不填值、不按两个独立事件拼组。没有以收缩/舒张临床顺序或疾病阈值判定的规则。连续 BP 不支持。|
|SpO2 点式|原始%在结构范围内，0是有效字面与null不同，有原来源/质量证明方可作为合成本地事实资格；非百分比（如原比例）不擅自乘100；缺测、无效、unknown、矛盾标签保留证据待核，不推断缺氧/诊断。|
|SpO2 连续|独立半开测量区间，明确测量组，样本 stable ID + 自己的UTC/offset/zone+原值/单位/质量；≤4096 samples，有序严格递增且 ID 独立、每点在授权窗内，拒绝端点外观测；不接 summary 值，不造平均、min/max、间隙补零，不从持续系列拆成未授权点。字面0与正常数值可并存（MIXED），明确缺测/未知/冲突/单位改变仍 REVIEW，不生成任何统计。|
|体脂点式|独立%原始小数、明确实际测量方法（BIA/DXA/caliper/other_measured fixture）及证明；可选测量组，只有组证据真实且源范围一致才未来讨论关联，不因时间和体重数值相似自动关联；不把BMI单位/值当百分比，不从重量推断体成分；0与缺失区别、不做医学判读。不支持连续体脂。|

### 规范映射仅提示，不转换或覆盖原值

仅对合成授权、身份、方法与证据完整的本地候选提供外部名词提示。官方来源已核实： [UCUM 规格](https://ucum.org/ucum) 与 [常用单位](https://ucum.org/docs/common-units)；[LOINC BP panel 35094-2](https://loinc.org/35094-2)（分量 8480-6、8462-4，选填8478-0）、[LOINC 59408-5](https://loinc.org/59408-5/)（脉搏血氧法）、[LOINC 41982-0](https://loinc.org/41982-0)（测量体脂）。这些码仅候选对齐提示：BP主单位映射 mmHg→mm[Hg] 或 kPa 保持原值；百分比→%；血氧持续系列仅以 sample:59408-5 标记**个别样本的可能对齐**，不是整个区间/统计结果编码。未证明方法/来源时不输出 LOINC 提示；不载入完整标准服务、临床规则、术语库、供应商授权或声明FHIR/R0合规。若正式接入，需审查实际方法/系统/时间属性与相应标准版本。

## P2b 后续小批（未实现）

|指标|类型与门槛|
|---|---|
|Glucose|离散血糖与CGM间质液系列区分；raw mg/dL/mmol/L、十进制精度、转换规范版本、采样类型及空腹/餐后/unknown由原来源或用户确认，不能推断、未支持单位不换算；样本半开窗、稳定ID、缺测/质量、去重及双端本地模型。|
|Temperature|原始°C/°F，部位、测量方法、设备时间/质量；不把环境气温当体温、不填未知部位，不自动换算。桌面已有temp，M7 HTS仍合成；需逐端typed/授权/版本/审计。|
|Pulse|bpm 点式/连续及统计区别，HRS原 RR ticks、energy/contact，BP辅助pulse或运动样本不自动生成独立点。整数及原单位、时刻、合成来源证明、质量/缺值/去重与组边界、独立本地存储。|

后续所有新指标必须各端先通过真实独立加密仓库投影/恢复/撤权/误绑定/版本审计及源证据测试，才考虑新的有版交换契约。现 R0 v1 仍只手录候选等旧类型，真实发送路径没有变化。

## 执行与证据

Dot Linux 独立云工作区；未占 Windows/D6、未启动AVD/真实手机。Kotlin2.0.21/JDK21 target17，复用P1的10个锁定jar SHA清单；Rust1.101.0，离线锁定5个依赖版本及checksum与冻结 main 一致（chrono0.4.46、jiff-tzdb1.0.0、tz-rs0.7.3、num-traits0.2.19、autocfg1.5.1）。Kotlin使用JDK ZoneRules，Rust使用IANA2026f；仅证明已测时间向量，不声称所有Android TZDB一致。

```sh
export KOTLIN_DEPS=/path/to/verified-jar-directory
export CARGO_TARGET_DIR=/path/to/isolated-p2-target
bash contracts/health-exchange-p2/check.sh
```

|门禁|Kotlin|Rust|
|---|---:|---:|
|初始拒绝基线RED|12/68（56真实失败）|12/68（56真实失败）|
|第一轮GREEN|68/68|68/68|
|新增10个共享向量，检查质量矛盾、委托/后台、原值及样本不可变|72/78（6失败），独立不可变负控FAIL|72/78（6失败）|
|修补后最终|78/78，独立不可变及原始文本PASS|78/78，独立原始文本PASS|

Rust 单runner逐向量比较78项，不是78个Cargo test。P1原92/92 Kotlin及Rust、P1b冻结Kotlin17/17及桌面R0纯Rust5/5、原旧R0 oracle全量重新实跑通过；现有合同文件未修改。最终P2 check增加原始kPa/体脂/系列样本文本明确断言，旧候选不受改动。

|日志|SHA256|
|---|---|
|Kotlin初始RED|e582dbf5923d1e7ffd85f9dda9a3983d460f36cb08f9f5089f923f51954e1770|
|Rust初始RED|cd0c348a7d32e9c064d730dde03def2ae1d61128f0817526674bf73d00b4173d|
|Kotlin第二轮RED|81ad9607593eae1a45b6fc4e075580fbe746aedda04d3c047158d60f406698d3|
|Rust第二轮RED|f300f95c38c04253cc52a94fc197e437b3ed82e9f1754f541c6c43a73367ef28|
|P2最终（含原始文本断言）|9cdc371d029fc8233ed287491a4a17945acefad35dd0278d37d27ab0bd1630c0|
|P1回归|ae6072a7202fe7343699f31749653a747994d44cfd75e64034601fc229c0050d|
|P1b回归|c040b19c48ca7c90be6f9d720a58582295a422903dd8b746ed8f636dd94b24c8|
|原R0回归|de4a3ec815fcc2cd4502c5452dd8235eb1df31084eb65bcad5a72cd5888b6f1a|

未覆盖：真实 SDK/GATT/供应商及其服务授权、Android和桌面完整构建、Room/SQLCipher、原生UI、16KB、数据库冲突/恢复以及双端真实收发；P2首批无生产新指标。

### 复核修订：不可审查系列与明确缺测

固定样本上限 4096；合成 TSV 的样本字段最多 2 MiB UTF-8，每个分号分隔的样本最多 512 字节，单样本恰好 7 列。以有界扫描解析，不整包 split 后计数。超限/无法解析的系列只有拒绝标记，时间审查不能跳过后降级为可保留记录。4097 点即使全部窗内也 DENIED；末点在窗外与窗内返回完全相同的固定 REDACTED，不留原样本。声明缺测且没有样本字段/额外值/summary 的已授权区间则 REVIEW/MISSING，原有带时刻的缺测样本仍保留待核，两者不得互换。Kotlin typed 工厂冻结外部列表并检查数量上限；Rust 判定器也拒绝超限 typed 列表。

共享 `fixtures/series-bounds.tsv` 独立声明 8 个合成边界（含 4096/4097、半开端点、明确缺测、列数和 UTF-8 字节），运行器现场生成，不提交巨大文件。基于 `60c8dfc` 的完整两端实跑先 81/86，再 86/86；78 个历史向量原样不改。仅 test-only 候选，不改 R0、业务读写、Android/Windows、生产发送或真实数据。

### 复核修订：共享时刻和整数词法

桌面冻结 R0 `p1/core/src/ingest_contract/r0_shared.rs` 的 `instant_shape` / `utc` 要求 ASCII `YYYY-MM-DDTHH:mm:ss.sssZ`、有效公历日期、年 0001–9999、时 00–23、分秒 00–59。P2 只有同样的三位毫秒形式才有 ACCEPT 资格。4–9 位小数仅作已授权内的原始时间证据并 REVIEW，不四舍五入、不发出。其他拼法（包括无小数、空格、24:00、闰秒、非 UTC 偏移）不能证明窗口时一律 DENIED。原 zone/offset 不改写或推断；原非 ASCII、前置加号、多余前导零、负零的整数也不变造为合法值。P2 TSV 的 revision 按正 ASCII 十进制且 ≤2^53−1，offsetSeconds 按有符号规范十进制、整分钟且 ±14h；不宣称更改 R0 JSON 数字规范。两个本地程序保持独立。

本批新增 21 条共享向量（含 start/end/sample、字面偏差、数值边界），同一个修前合成输入曾在 Kotlin ACCEPT/Rust DENIED 或反之。结合前批 8 条，双端先各 92/107 RED（失败项不完全相同），修后 Kotlin 与 Rust 各 107/107；保留原 78 个向量及原始小数文本/不可变集合断言。旧 P1 各 92/92，P1b Kotlin 17/17 / 冻结 R0 Rust 5/5，原 R0 oracle 10 个投影、26 个无效批、18 个 JSON + 5 个 wire、7 组/30 次尝试本轮实跑通过。仅说明合成候选行为，不是设备/端上/临床验证。

本轮校验日志 SHA-256：本 P2a 完整两端最终日志 `1696c3cef38a4b3fc9c421a74d5d527345e69e681d3511f5d92cde9f67eb522e`，第一批双端最终 `ea54f53daa18dc13ba50959d3030d23e100bff2e933aafa501ebd6ecb2ce07c5`。
