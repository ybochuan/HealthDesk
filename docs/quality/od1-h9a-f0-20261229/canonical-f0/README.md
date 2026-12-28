# OD1/H9-A F0 第2批：来源证据、稳定拓扑与 UTF-8 摘要语义验证

本批承接 [OD1 F0 第1批 5fd43403fd7dd4ecc08fc8332cc8879a632b5b4f](https://github.com/ybochuan/HealthDesk/blob/5fd43403fd7dd4ecc08fc8332cc8879a632b5b4f/docs/quality/od1-h9a-f0-20261229/README.md)，上位仲裁 [dbf92bee6eb8e7eea8519c3637f696a08f2797d6 总纲 V2](https://github.com/ybochuan/HealthDesk/blob/dbf92bee6eb8e7eea8519c3637f696a08f2797d6/docs/P5-unified-delivery-blueprint-v2-20261229.md) §3.1–3.5/D。A路 [712ebd356abed5b968693f20bc564396c4a729f1](https://github.com/ybochuan/HealthDesk/blob/712ebd356abed5b968693f20bc564396c4a729f1/mobile/health-source/native-f0/README.md) 的真实合成 native SQL 只读取证、[7f5f0df10ba8f709a17a77a65719b83144a8a9aa](https://github.com/ybochuan/HealthDesk/blob/7f5f0df10ba8f709a17a77a65719b83144a8a9aa/docs/quality/p5-h8-od1-f0-crosscheck-20261229/README.md) 交叉复核结果和12组后续要求纳入本批输入；27个准确源码Git blob见source-map.tsv。

**仍是F0独立双语言 test-only 纯合成，非协议上线、不是可发送wire/JSON codec，不包含真实签名、权限、加密、同步对象、持久化或ACK。不调用生产模块，所有标签均人工合成。** 本目录不进任何生产构建。旧D1保持原源码与79向量，旧R0和冻结P1/P2不变。A交叉独立运行发现D1旧Int源版本及List父链与set组比较的F0试验限制（reverse-first MISSING_PARENT，与已存在组重排结果不同），本批在新增规范中解决，不偷偷修改旧证据或宣称原D1支持本批新规范。

## P0-1 真实HC身份的可核验边界

|-|本批独立native evidence|完整共享事实候选（仅另造合成佐证）|
|---|---|---|
| 原始来源 | 本机partition是 `space/android.hc.v1/HcKind`，保原issuer/recordId/clientId/Long?；source type HC与weight/sleep明确区分。 | 可信原主体opaque namespace、经独立fixture proof明示的原source instance、原kind/issuer/record tuple及当前性；本机space/transport/current region hint不构成共享origin，也不作为原store的证明。 |
| 原client ID | 必须原样保留；未证为null。 | client不是替换record的主键，也不借变client造新origin；源修订同一链client anchor变化REVIEW_ANCHOR。跨原store/成员/issuer/kind为严格不同键；无原实例证明REVIEW_NO_ORIGIN。 |
| 版本 | 精确Long?/i64?，编码十进制文本字节（null与0/negative不相同），不把接收/观察时钟当作revision。 | P1共同可比较子集只允许非空client与正1…9007199254740991，2147483648正确保留；9007199254740992、Long.MAX保本机证据REVIEW_NONPORTABLE，unknown/null/0/negative不能产生fact；原97字符ID保全并待核，不截断。 |
| 原时间/值 | UTC、offset原秒/未知、IANA真实可空分别保留；源原数值字符串、unit原样。原UTC同值不同offset/null或IANA不同不可并为同份原证据。不填系统时区。 | 本批只验证证据字节，不判所有时间合法；真正时间、授权窗、P2a/P2b不同精度限制、DST、H8 typed domain validator按源实际交集。 |
| 原始字节/权限 | A SELECT仅当前可见 weight/sleep/step 权威摘要；缺完整SDK raw、parent、stages/metadata/recordingMethod、当前外发许可及source instance证明；不能产生rawProof/factDigest/wire。 | 合成测试专门给完整fixture原UTF-8字节、独立可信fixture tuple绑定和明确原rev父链，才能进入本批canonical演练；不能把A SELECT自动转换为此输入。 |

A真实测试里的 `origin=o, record=id, client=client, version=2, "61000.0" g, UTC 2026-11-01T06:00:00Z, offset=28800, IANA=null` 及native长整数/未知锚来自冻结源码，不是现实用户健康值。A原SQL→decoder 23输入的历史证据SHA 5a04c60c565a3f3217d6362462b5a927f1bf508837a3b6b334c6e26830c294ef 按原A报告引用，本批没有重复运行或计A的通过数。此处仅独立再表述必要证据字节及拒绝条件。SourceMomentV1 UTC_ONLY/OFFSET_ONLY与实际P1, f866117 typed domain 的可表示差异必须按最终真实域许可边界处理，不能一刀切允许/拒绝所有域。A NotCurrent、缺样本、无aggregate/gap/source-incomplete不生成delete或显式0。06f不存在于本普通模型，真实私密域/存在性无访问、无交换。

## P0-2 一套测试字节帧、分层真 SHA-256

本批候选格式仅用于确定两端精确字节，暂命名 `HDOD1-F0/1:<layer>;`。字段名在每层固定顺序；值 `N;` 为明确null，字符串 `T<UTF-8 byte length>:<exact UTF-8>;`。长度为ASCII十进制，非null的原字符串不trim、不归一化、不以JS浮点重写。原始0/未知不混；字符数≠UTF-8 byte length。严格UTF-8（Kotlin encoder REPORT，Rust from_utf8）；invalid surrogate/invalid bytes拒；合成CJK、CRLF、分隔符/NUL、é与e+combining的精确字节有独立golden。字段次序由类型定义，尚未实现通用decoder、JSON重复键/非标准空白/二进制raw及真实版本协商等，不能作为正式wire规范。

| 层名 | 绑定 | 明确排除 |
|---|---|---|
| native-evidence | 原本机partition+issuer/ID/client/Long?/原文字/单位/UTC/offset/zone | 只读证据不是raw proof或可发送对象；实际源认证外置 |
| origin | trusted opaque subject、domain、HC namespace、kind、issuer、独立证明原instance、原record，完整canonical字节作为逻辑key | transport、当前本机space、当前地区猜测、client/原版本、digest不属于origin identity |
| raw | 合成且确有完整原UTF-8 bytes的测试证据类型、精确原字节 | 禁将A摘要或规范化新数字充原始字节；缺完整raw为REVIEW |
| fact | origin完整帧、revision/parent/action、原生版本精确十进制、原client anchor、rawDigest | 不将本地CAS/同步版本/接收时间当原源版本；无未知/超限fact |
| group | 原合成op subject/domain/authorReplica/operationId；完整canonical事实列表按稳定拓扑；count | 不是第二种通用协议/队列；不按datum同值去重 |
| batch-identity | protocol/direction/目标和主体opaque scope/binding/gen/sourceInstance/batchId | 不含任何body、payload摘要/映射版；仅合成key范围 |
| candidate-batch | identity完整帧、domain/mapping版本、sequence、groupDigest及完整group帧 | **candidateBatchDigest不是实际wireBatchDigest**；无wire、真实认证或已冻结外发许可 |
| projection | 独立projectionVersion、明确合成允许schema/opaque lineage、仅获准value/unit | 接口不接full raw、未许可字段、原raw/fact/group hash、未许可对象/存在性；未授权null与非null相同DENIED，不输出hash |

每层经 JDK21 MessageDigest SHA-256 与Rust主线同版sha2 0.10.9计算真实摘要；独立Python hashlib固定golden保存每条完整UTF-8十六进制、字节长度与SHA256。不是自制加密/签名；实际canonical schema/授权选择/受限投影、精确真实wire digest/认证、完整引用及原签名后置。受限投影没有“原hash证明”侧信道：三个合成full候选分别有hidden A/B/无hidden，批准字段相同则projection每个字节、长度、摘要完全相同，实际断言hidden字符串及原raw digest均不在结果。允许字段值变化才生成新投影摘要；明确批准的null有自身帧。opaque lineage必须来自真实明确批准、不可由受限之外的payload hash推导；本次只用合成已准常量。

## P0-3 组拓扑及scope

D1任意成员set vs List提交的不一致，现选择**唯一稳定拓扑canonical化**：同一origin的ADD根和每一EDIT parent必须明确，在本测试完整闭组中同origin线性原链，父先子后，源version严格递增且原client锚恒定；对多个独立链，ready节点按完整origin frame（UTF-8字节排序）与原revision的UTF-8字节排序。使用完整origin canonical bytes作为key（实现比较hex保无损顺序），不把摘要当唯一身份。重复revision、缺父/跨源parent、循环、同父分叉、源版本未递增或已验anchor变化、域不匹配/跨主体、0/101完整组，均整体REVIEW，不分组偷落账、不猜父。

固定测试A含同origin r1→r2与另origin p1共三修订；ordered、reversed、permuted三输入第一次canonical均得到同字节；先顺序后逆序与先逆序后顺序，纯比较器均STAGED|REPLAY_GROUP；原组raw改变GROUP_CONFLICT。相同batch identity且不同完整canonical内容BATCH_CONFLICT。**这只是两个完整帧的逻辑比较，没有活队列、实际stage或native commit，D1原组回执模型另保留。** 当前样例一组/批，1–100事件，weight明确限定domain subtyping，多个组、跨批已证明的父链、完整group依赖闭包、域映射版本约束、native per-record expected、真实2MiB限制、拒收与回执恢复还要单独规格/测试。

## 实际TDD与兼容证据

| 阶段 | Kotlin | Rust | 逐字节共同stdout SHA256 |
|---|---:|---:|---|
| 固定76向量，先实际RED（仅标准 SHA KAT能通过） | 1/76，exit1 | 1/76，exit101 | 8090e8c8db6aa5d7a1cbf2c51e9721d8b58562c2f43f1b014e7b162c7542b77d |
| 第1轮模型 | 76/76，exit0 | 76/76，exit0 | abb7c6e1756442f68f3f4cd5b8e4f7f1d3c8ff4b5c3cc9e7a3c6572ea27086ba |
| 增加11个审查向量，保留第1轮主体逻辑（仅fixture字段/输入增加） | 77/87，exit1 | 77/87，exit101 | 0fcac491565f1d43f722d6af3690fcfffbbc2dc27c6eea7d29b84787328ae71d |
| 最终独立模型 | 87/87，exit0 | 87/87，exit0 | cf966758287561d52fb62c7db6fff58933b67b00a3c17bd95656dd34b51f1497 |

后轮10实败：原证据空source/issuer、空client；origin proof未绑定actual kind/issuer/record三项；fact原超长source ID和空client；group另一主体、空组、101组。修正后两语言output完全一致，最终stderr均空，RED保留。第1轮golden SHA256 0fb021223aa71072eac3a126c3ebcf1129cdf1b6abd2afa250c0e6b1f78d9c80；最终90b7dbc117fa6757568474c18188eca6fd1b9437de26507d12561e6945538b63。这里87是共享逻辑case数（各端真实执行87），不是174种独立业务功能验收。

**D1与旧R0兼容原样实际复跑**：原一键check.sh退出0，D1冻结原79/79两端，output ae1b1776845755c9f6640869f672dbda6b3332bbe25e0a01caf65c7a4d014418完全一致；旧R0 IANA2026f、10同存投影/26非法批/18JSON+5wire/7序列30次、额外4/4拒新，原程序与fixture均未修改。D1实际完整check输出SHA256 a9bd400815f7143c5cca46eaddc0b09b0ca529ca628c6b2338733054193487ac。没有重新跑P1/P2历史六类型全suite，原分母不重复计分。没有新建真实接收、网络、数据库或生产回执。根线程管理原CI/PR/main独立，本分支不触发CI。

## 复现与下一门

- 准备source-map.tsv指定27个私库授权冻结blob，export到 `<commit>/<path>`。SHA2 crates 11个官方固定archive（实际Cargo.lock使用10个registry包，1个optional subtle仅准备；与主线3a02888的 `p1/core/Cargo.lock` 精确版本、checksum完全一致）；Cargo.lock SHA256 7de193a4d61c3023f8cb0313b11dfb967d21f391209e80065cb1f413cda26567。Rust1.101.0/Kotlin2.0.21/JDK21依赖复用D1固定SHA；脚本只从已校验本机archive离线生成临时vendor，严格Cargo --offline --locked，不联网安装。无第三方自行手写SHA算法。
- make_golden.py及make_golden_final.py独立Python标准库生成固定golden；脚本重生成后与冻结文件逐字节cmp，再用不同语言实现核对每条完整帧+摘要。
- `check.sh` 运行实际四轮RED/GREEN，以预期退出码、分母、完整输出sha和双端cmp作为门禁。实际D1原回归见独立evidence/d1-regression.log；复跑D1仍用原check.sh及其原24 source map。

```sh
export FROZEN_ROOT=/path/to/approved/d2-source-exports
export KOTLIN_DEPS=/path/to/verified-kotlin-jars
export RUST_TOOLS=/path/to/verified-rust-packages-and-prefix
export SHA2_CRATES=/path/to/official-checksum-matched-crate-archives
bash docs/quality/od1-h9a-f0-20261229/canonical-f0/check.sh
```

尚需：A/B实际按域的原授权、来源证据级别与真实source schema注册；真实完整canonical byte decoder、严格拒未知版本/未支持类型、跨域合法引用/组容量、受限投影原preview/用户明确许可与独立凭据；完整wire摘要和签名/当前权限/真实sender+receiver/原收据/撤权；同库事务、T08非空归档与恢复、旧件拒写、真实构件、设备和用户授权。本批实际一键check.sh完整退出0，原日志SHA256 2f4eb49864722c9d3199737d7b0a2330d44239c88ff2bd84ef8b48bc75b0d5e1。review-red.stdout.part01–03按序直接拼接（不加换行）即原141394字节输出。D2不启F1/F2/F3，不把测试模型作为真实OD1 codec、外发许可或回执。
