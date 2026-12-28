# OD1/H9-A F0 第3批 — 合成HC/P1体重完整原证据、独立来源证明与typed摘要一致性

本批独立承接 [D2 3cbcf9d85531f02920906bbeb8ad747687bfeaa4](https://github.com/ybochuan/HealthDesk/blob/3cbcf9d85531f02920906bbeb8ad747687bfeaa4/docs/quality/od1-h9a-f0-20261229/canonical-f0/README.md)、[D1 5fd43403fd7dd4ecc08fc8332cc8879a632b5b4f](https://github.com/ybochuan/HealthDesk/blob/5fd43403fd7dd4ecc08fc8332cc8879a632b5b4f/docs/quality/od1-h9a-f0-20261229/README.md) 和 [总纲 dbf92bee6eb8e7eea8519c3637f696a08f2797d6](https://github.com/ybochuan/HealthDesk/blob/dbf92bee6eb8e7eea8519c3637f696a08f2797d6/docs/P5-unified-delivery-blueprint-v2-20261229.md) §3 D路线。固定A原native只读取证 [712ebd356abed5b968693f20bc564396c4a729f1](https://github.com/ybochuan/HealthDesk/blob/712ebd356abed5b968693f20bc564396c4a729f1/mobile/health-source/native-f0/README.md)，交叉D2真实独立观察 [8e4e2dc3ae6e5170a58bddcfd06536f515122aec](https://github.com/ybochuan/HealthDesk/blob/8e4e2dc3ae6e5170a58bddcfd06536f515122aec/docs/quality/p5-h8-od1-d2-review-20261229/README.md)（9观察，stdout SHA bd1a33edea798975c8ef199c7fbd79b8c7b99056b1e85f424741752b9f853b6e）。本批27个实际源码/文档冻结blob均见source-map.tsv。

**仅F0 test-only合成体重g单点的完整证据例，复用D2 UTF-8帧及真实SHA-256，不是新增生产协议/真实SDK raw decoder。** 所有原值、owner/space/epoch、instance、source proof及审批均测试夹具，非真实用户健康数据或Android权限；无网络、数据库、真实签名、加密、持久化、同步操作或ACK，无默认启用。D1/D2旧文件及各自79/87向量、旧R0/HDI/R3/R2/P1/P2全保持。

## 1. 原证据来源边界与不足

实读冻结 b34ecaff306678acbdfecf8f33edacfe5873b059 的 HcMapping.kt/HcCurrentFact.kt/HcSdkEvidence.kt/HcLedger.kt/HcPlatform.kt、LeaseArbiter.kt。原 HC raw 是 `JSONArray(listOf(item.raw,r.evidence(),sdk))`，原 metadata包括id/dataOrigin.packageName/clientRecordId/clientRecordVersion/lastModifiedTime/recordingMethod/device tuple|null，weight row原g string及precision，SDK sidecar保grams.toRawBits、原offset秒；实际 decoder 核原metadata/row/sidecar、g词法/precision、原offset秒和整分钟、zone=null、[from,until)。

A当前合成native SQL→decoder结果仅是**当前可见只读来源证据/候选展示**，并不提供真实完整原raw/lastModifiedTime/metadata、原始权限与真实外发证明；不可据其摘要造原raw/hash或正式数据。D3明确另造完整合成fixture帧，含与A原字段角色对应的字段（device只用合成opaque token或null，非实际device tuple），不实现真实HC JSONArray parser。 `sourceSavedUtc` 对应原metadata lastModifiedTime的证据角色，**不等同于观测UTC、HealthDesk落账时间、原native版本、跨端许可或CAS**，没有伪造来自A摘要的数据，没有以它推断版本顺序或授权范围。

D2对原raw、typed evidence相互独立及proof不绑定实际空间的交叉观察，在F0原模型只是范围局限。本批补齐此有限合成边界：原raw/typed相互不一致不能得到完整fact digest，也不允许旧proof换owner/space/epoch。D2原87验证本身仍真实有效，历史原证据不重写。

## 2. 逐层门与字节边界

| 核查 | D3 合成真实测试规则 |
|---|---|
| 独立当前授权 | `D3Session(owner, space, epoch)` 来自可信测试环境；`D3Proof` 当前、独立exchange批准、非空owner/space+正epoch、精确同session、原 HC namespace/kind/issuer/record/client 完整绑定，明确独立原subject与verified original instance。仅接受HC_NO_REGION_FROM_NATIVE且无claimedRegion；transport/系统地区hint不构成原身份或许可。任一缺证先DENIED，无事实字节或历史关系；真Android read grants、MemberGate、receiver授权及三端真实alias还没实现。 |
| 原完整合成raw | 批准原raw SHA-256必须与输入完整bytes一致；null/empty为REVIEW_NO_RAW，已批准但非UTF8为REVIEW_INVALID_UTF8，未批准摘要DENIED。原合成完整typed重新生成固定帧并与原raw逐byte比较，任何观测UTC/offset/zone/原值/单位/precision/rawBits/sourceSavedUtc/nativeVersion/device等不一致均REVIEW_RAW_MISMATCH，不计算候选fact。未授权或待审均不输出其hash。 |
| P1/HC兼容子集 | token ASCII [A-Za-z0-9][A-Za-z0-9:._-]{0,95}，空/非法或97字符原id/client待核不截；原Long?/i64保精确，2^31+可比，1…2^53−1子集，null/0/>安全上限拒候选；原g词法按P1 decimal，精确>0且≤1,000,000g、precision与原小数位数一致、rawBits匹配原字符串转换的IEEE double bits；不舍入/改单位/补类型。仅有限合成 HC g 子集，不声称所有原SDK Double→Java BigDecimal词法已用Rust复刻；生产必须复用真实decoder和映射，原始不支持值留本机。 |
| 原观测时间与保存证据 | 本批UTC有效Gregorian日期、无小数或精确三位毫秒字面形式（不更改原词法）、原offsetSeconds和offsetMinutes同时已知且相符、整分钟/±14h；HC实际原zone=null，不凭系统IANA补空；原sourceSavedUtc有效且本子集精度可证，否则REVIEW_TIME。独立proof从/至合法、from<until、obs半开[from,until)，有效下界保留、上界拒绝；savedAt不作权限时钟。旧P1本地OFFSET_ONLY语义与f866统一Point强IANA存在边界，故此批只是有限候选语义，不注册Point、不许实际外发。 |
| 完整fact | 重用D2 origin完整frame（原subject、typed kind、issuer/instance/record），不包含当前owner/space/epoch或传输/region hint。经过上述原证据与批准后，新增 `hc-weight-fact-fixture` 层限定schemaVersion=1，含完整origin、测试原native rev ref、原rawDigest以及完整typed原证据帧。原g字符串/precision、原时钟、保存时码、metadata变化且仍有新独立合成批准时，真正fact字节/摘要改变；同源同rev改变→REVISION_CONFLICT，不是重放。不同原id/issuer/subject/instance同值严格DISTINCT；地区/传输hint或新合成owner/space/epoch不影响有明确另一份独立可信原instance/subject proof的origin，原proof直接换当前session一律DENIED。此性质不证明真实换机alias或恢复权限。 |
| one-group验证 | 将单个已通过完整D3 fact用D2同一group frame演练；旧raw+改typed连组候选都不能产生，独立重新获准完整同源同rev值/保存时码/device变化=>GROUP_CONFLICT；完整相同原帧=>REPLAY_GROUP。仅内存同key、同组比较，不是新outbox或实际组staged/committed。D2多修订拓扑、D1 permit/三水位模型按原规则保留，原生跨域/整组/真实事务另验。 |
| 受限投影 | 独立当前owner/space/epoch和准确批准的value/unit，DTO仅获准值/null、独立projection版本/schema/opaque approved lineage，重用D2投影frame；没有读取或传入full raw/fact、hidden fields、原hash/存在性。三种合成原metadata hidden A/B/none原raw变动，批准字段不变则输出完全相同，额外真实assert保证秘密标签/原raw hash不出现在projection；空scope、epoch不符、修改未批准value或失权均DENIED。 |

HDOD1-F0/1 仅为D2既有实验帧，D3实际编译**直接拼接未改父Kotlin源码/包含未改父Rust源码**，共用同一个frame/sha/origin/投影实现，不复制或新增两个协议。精确字节字段順序固定、显式null、UTF-8长度前缀、无trim/Unicode normalization/浮点重写；独立Python golden保存完整字节hex+长度+SHA256。Rust的观测时间小子集解析与Kotlin JDK (Instant)实际对照，不声称全面时区/IANA/实际日期、二进制raw、SDK schema或网络byte decoder互通；Kotlin malformed UTF-16编码异常保持review，Rust表述为严格UTF8输入边界。正式decoder、未知字段/重复键/真实数据保护与生产原证据保存/版本边界仍需另外设计。

## 3. 真实两轮 RED/GREEN 与旧回归

| 阶段 | Kotlin | Rust | 相同stdout实际SHA256 |
|---|---:|---:|---|
| D3固定80 golden，实际未改D2模型RED adapter | 15/80，exit1 | 15/80，exit101 | acd2334e4bf15ff9a5b9789988ac1a2933c30b1a7f16124c3dd2ed105e312b9d |
| D3第1轮 | 80/80，exit0 | 80/80，exit0 | f4a2fb9f18331d4684b37d95039fbdd1a68dcc9f8417aaa2b20a881f330c4ef2 |
| 新增14个审核fixture并保留第一轮模型逻辑 | 86/94，exit1 | 86/94，exit101 | 273f7df31ffccbb28a06fcd71d70fc6118df9eebed3215edd0ad0d48911aa2b4 |
| 独立完整D3最终 | **94/94，exit0** | **94/94，exit0** | 3c316fe05200d16114a7ee83e3018b4f815826775f3d4d59ea24a71cb8c9e85f |

首次D2 RED时Rust适配器使用了Option Debug revision标签（输出SHA409c06e4…），纠正测试标签对齐后实际65个失败仍相同且stdout逐字节一致；没有改D2源/预期。首次D3 Kotlin GREEN曾编译失败于函引用语法，修正后才计80/80，同一输入不变。第二轮真实8项失败：完整fact与独立projection各两项空owner/space、可信授权窗收窄/倒置/非法、非法原UTF8。新增加的单组真实frame比较和半开下界等已通过；修复8项后两端94/94、stdout逐字节与同一golden吻合，两个stderr均空。原80向量SHA 3ae54b86292a2d2e92bc7002e0807ea05c6200c2a44ee7974a58a3499fe09a30，最终94向量SHA adaa6b6e39288cc37f92f31bd5780197836cb94caf0ce462cd6158892c183582。不是188不同业务case，也不是原生/设备/真实三端验收。

**D1原79/79与D2原87/87分别并行原样实跑原check.sh均exit0**：原D1共同输出 ae1b1776845755c9f6640869f672dbda6b3332bbe25e0a01caf65c7a4d014418；R0 IANA2026f、10同存投影、26非法、18JSON+5wire、7序列30尝试和4/4附加拒新全部通过，复验日志 SHA 66124225ef98c1fa33c511cda8fdfad4b9c82b833cc3347275719017e51ca314。D2共同输出 cf966758287561d52fb62c7db6fff58933b67b00a3c17bd95656dd34b51f1497，复验日志 SHA 2e14e69f0afc567114a2cc34bb0bb82b06ecbb0545bf519472fec2fb50b5a875。原P1/P2六类型历史套件仅锁定而未重跑，原分母不累加。A独立D2九观察按原精确证据引用，不重新计通过数。

## 4. 独立离线复跑

27冻结blob按source-map.tsv从授权私库准确取得并只读放 `<commit>/<path>`。Kotlin2.0.21/JDK21、Rust1.101.0以及所有SHA2依赖沿父D2锁（sha2 0.10.9，Cargo.lock 10个实际registry条目、11个校验archive含optional subtle），不新增第三方依赖。父D1锁10个jar、Rust官方组件与已装rustc版本不变。测试运行器以D2原源码直接拼接/包含（原字节不变），两轮固定golden用Python独立hashlib重生成后逐字节cmp，真实Kotlin/Rust执行并校验各轮预期exit、固定分母、输出SHA与双端完全一致。共有94个共享case。最终一键复跑exit0，完整日志SHA256 c1719cdd16b94de3b9f1089653612dcf891f63c1632fc762807b7498864b846d（evidence/check-d3.log），D1/D2旧完整回归另存。

```sh
export FROZEN_ROOT=/path/to/approved/d3-frozen-source-exports
export KOTLIN_DEPS=/path/to/verified-jars
export RUST_TOOLS=/path/to/verified-official-rust-components
export SHA2_CRATES=/path/to/verified-D2-crates
bash docs/quality/od1-h9a-f0-20261229/canonical-f0/hc-weight-f0/check.sh
```

不下载或安装依赖，不访问真机/本地用户电脑/真实私密数据。失败日志与两语言相同stdout证据保留evidence/。

## 5. F0停止边界

这一小步只证明一个合成HC/P1体重g单点的完整原typed/raw互证、来源授权形状与精确哈希，A真实raw/原HC权限/真实native owner/epoch/partition/instance/历史授权、真实临床数据、厂商授权、真实回执、受限投影授权UI、真实源/目的短事务、跨端旧归档与恢复、T08非空及正式wire/signature/canonical生产格式均**未验、未接线**。不得把合成issuer/subject/instance和proof变成生产身份、不从HcCurrentFact当前展示摘要构造正式wire、不把lastModifiedTime/时间戳当CAS/许可或新rev，不将旧R0的窄体重入口改为D3。对于未知原源、区域、类型、时钟、原值、原权限或不完整审批，保留本机原证据并停止该能力接线。私密06f不共享普通domain、存在性、队列或权限。用户明确批准和真实host/端/非空/旧件门过后才能单独推进F1，不因本test-only候选而启用生产功能、合并main或发布。
