# SD01 / F866 运动源时间与选择边界追加合成见证

以桌面 SD02/T01 冻结 2518352212ec5e0c0941e72a15eb86c5c0161a16 为文档测试候选父，移动端统一源冻结 f86611719c006665aa76f2d3c4000604153ae2de。只新增独立合成只读见证、验证脚本和源/依赖清单；不修改任何平台 parser、Schema、IPC/UI、旧事务、默认开关、设备授权/同步或生产存储。不调用实际健康设备、真实 profile、厂商 API；synthetic Owner 的 Commit 回调仅检查本地合成 Reader 行为，不是生产授权或真实桌面 receipt。

## 已有覆盖与本批缺口

docs/sport/contract.md 已记录 SD01 的 Rust sport_contract exact_facts/synthetic_files：8 份预期事实、原 18 文件 SHA，6 FIT 正/10 负、base.fit 223 截断与223翻位、比例19正9负；对应 Golden.kt 独立 Kotlin 验证文件事实。不能把旧回归算成本批新通过。

本批复用了同一原 U07/SD01 字节生成器（两个 Git blob 完全相同：267519311248e344b3c10aa87edfe7996350aa09）及原 SHA 清单（e1390c4f6ef946c844957a0b304c8df897b3f59b）。新增五组实际 Kotlin 冻结解析器/SourceMomentV1/Reader 见证，补充时间证据、源身份与半开边界：

|新增组|实际观察|桌面/业务边界|
|---|---|---|
|FIT原时间语义|base/terminal 精确 UTC ms 起止1796083200000至1796083259000，实际 FIT parser 的 zone=UTC、startOffset/endOffset=Z 是规范表示；原合成 FIT grammar 无本地 IANA/offset。将来源 UTC 证据表述为 SourceMomentV1.UTC_ONLY、原 offset/IANA 为 null；伪造 0/UTC 是不同证据形状，不能从规范表示推导|桌面限量 FIT parser 的 Session/Span 只保存 UTC ms、无原时区，canonical Z Z 亦不能当原本地 offset/IANA。无需另造 FIT parser；历史当地日期/当地时刻无可靠证据时待核。|
|XML原时间语义|run.tcx、walk.gpx 真实 Kotlin XML decoder 保留显式 +08:00，UTC 起止与 FIT 相同；原 offset 28800 秒、无原 IANA，见证 OFFSET_ONLY|原 SD01 run/walk.facts 只体现预期+08:00 源字段，真正 Rust XML 解码尚未实现；不推定 Asia/Shanghai 或真实设备地区。|
|半开观测|base power 原字面0在 51000ms，属于活动与第二圈；terminal 原字面0在59000ms结束点，保留原记录但不属于活动/任何圈的半开成员；其半开 power 点集为空不能做“真零平均”。缺测HR null 与120 bpm分开；TCX 六个点中3个在半开 segments 内、GPX三个点中2个在半开 segments 内，闭合点不扩展覆盖|这是实际 Interval.contains/观测成员资格，不是实现或宣称真实 Rust/desktop 统计聚合器。缺点/零/结束见证、timer、active 未知必须分列。|
|同事实异来源|base.fit与legacy.fit解码事实相等但实际字节SHA不同。精确原 selectedFile/BoundPort/Reader 分别记两个 origin / "session-0"；每条原精确重放 UNCHANGED 不新增 Commit；两个同 Source 的 Reader 按显式 Source 选择歧义为 null。原距离123456 cm，exactAmount=123456/100，规范1234.56 m；timer56500ms，active未知|null 不是断言业务协调去重已存在。桌面按分区+实际文件SHA+稳定定位符保存；同事实异文件须人工协调，禁止合并身份/双计统计，原数据保留。|
|授权边界|直接原 FIT 文件、精确 until=1796083259000：base.fit 没有结束点可被合成 Reader 接纳；terminal.fit 的真实结束点落在 half-open 授权窗外，原 Reader 返回 REVIEW_REQUIRED，无 Commit/无 view|不丢该点来获得通过，不扩大授权窗、不将待核事实同步或替换。|

SourceMomentV1 是结构一致性/只读证据，不是 Body/Change，也不会自行证明源时间真实性。本批测试明确区分 FIT 的 UTC 规范表示和 XML 的原显式 offset，使用冻结原文件/实际 parser 及源类型构造见证，不将其接为生产适配器。桌面未来若接业务，必须保留原 SDK/文件身份和原始时间证据；未知原 offset/IANA 不能被 canonical Z Z、接收时间或系统时区补造。

## 本次实测和可复验

2026-12-29 Dot 云 Linux，JDK21.0.13.1、锁定 Kotlin compiler 2.0.21/Jackson Core 2.16.1。新增五组实际通过，编译实际合成源14个main、18个既有test（仅复用真实帮助类，不重新运行整套旧 tests）、3个固定契约 Kotlin；另外核对实际桌面限量 Rust fit.rs（blob aee6cc5e0722f7fb0f716473e786cb78651138e4）、原 facts、vectors、生成器。共45个Git blob精确校验、12个原固定JAR SHA256、18/18真实生成文件SHA，原 U07/SD01 generator/manifest 完全相同。此轮云环境无 Rust 工具链，Rust 源与冻结黄金事实静态核对；此前 SD01 Rust 双语言事实实测已存在，不能冒称本批执行 Rust 或 XML Rust parser。

独立复验（二种取源方式；不下载、不联网）：

    python3 docs/sport/source-clock-witness/check.py --deps /path/to/locked-jars --repo /path/to/HealthDesk
    python3 docs/sport/source-clock-witness/check.py --deps /path/to/locked-jars --frozen-root /path/to/exact-exports

frozen-sources.tsv 每行 ref / expected Git blob / 路径 / 独立导出目的地；后一种方式要求实际按目的地导出原字节，不接受桩或近似版本。jars.sha256 为 f866 冻结清单。测试仅使用原 encode.py 生成合成数据，编译临时 JAR，不留下原始健康记录。独立 SDK/硬件授权、真实成员 Vault 写入、数据库持久化、IPC/业务显示、M5/M7 real sync、Windows，T01/marker、旧 EXE 或发布门禁均不在本批範围。

实际 SHA256：
- SourceSportWitness.kt 92d0c9b5c50bb57c5ed2358197cfb80d76ea913acf9fc6b72c243d0fa4191765
- check.py cc990d1825e158a36ff8f40171604d45062fdc7668d6d4fbe3e154adf2fb3c61
- frozen-sources.tsv 7d9c7f56be59f7a7dfc63a88cdc7fc3a0dcc3490cea340da7371a8604ed72085
- jars.sha256 bda6e6561775802d877d80f25b38090e7dd88f202e536cbfbba9e1a305fde2cb
- 首次新增源码单独实跑 stdout 603fb392dda556f58ecabfb5ddb68e780f23a6fac3247834e58d98643bcd63a5
- 独立 check.py 复验 stdout 06a2e555697c310af5c867f77328ffd99ba0bce62ab344a53a37873d28062605（45 Git blob, 12 JAR, 18 fixture SHA, 五组 PASS）
- 首次18文件SHA校验日志 4e4c8bad8fee34ded22000659b00a514107568acab884c56f48f8c854a7a7582
