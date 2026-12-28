# 对D2的独立只读复验 · H8-A / OD1 跨合同第二轮

[D2冻结 `3cbcf9d85531f02920906bbeb8ad747687bfeaa4`](https://github.com/ybochuan/HealthDesk/blob/3cbcf9d85531f02920906bbeb8ad747687bfeaa4/docs/quality/od1-h9a-f0-20261229/canonical-f0/README.md)，此前 [A/D 交叉审查 `7f5f0df10ba8f709a17a77a65719b83144a8a9aa`](https://github.com/ybochuan/HealthDesk/blob/7f5f0df10ba8f709a17a77a65719b83144a8a9aa/docs/quality/p5-h8-od1-f0-crosscheck-20261229/README.md)。本次不改A、D1、D2任何冻结文件，不造协议、不启动F1，不访问真实Android、SDK、Room、SQLCipher、使用者数据、Windows或生产。此前D2已声明仅纯fixture而非真codec/auth/receipt；本次检验其真实现有范围及未来P0边界，不把预定的未实现项改叫产品漏洞。

## 独立实际复验

冻结 `source-map.tsv` 的4个Git blob，重新校验此前A锁定12 JAR SHA（A ref 712ebd356abed5b968693f20bc564396c4a729f1，jars.sha256 文件自身SHA256 bda6e6561775802d877d80f25b38090e7dd88f202e536cbfbba9e1a305fde2cb），实际JDK21.0.13.1、Kotlin2.0.21、JVM17 compile和runtime成功，原 `CanonicalFinal.kt`+`Harness.kt` 完整87/87，退出0，stdout逐字节与原冻结一致，SHA256 `cf966758287561d52fb62c7db6fff58933b67b00a3c17bd95656dd34b51f1497`；向量文件SHA `90b7dbc117fa6757568474c18188eca6fd1b9437de26507d12561e6945538b63`。不是重计D2原双端分母；本次Rust仅实读与核原日志，原Rust87/87历史证据仍按原D2。

仅在新独立临时目录复制D2确切源码，再在副本末尾拼入 `CrossReview.kt.inc`，确认前缀原始字节完全不变；额外合成9项**当前行为观察**（不改原测试、不算新功能通过）exit0，与 `observations.out` 一致，SHA256 `bd1a33edea798975c8ef199c7fbd79b8c7b99056b1e85f424741752b9f853b6e`。详见该结果。编译输入不是新的生产代码。

## 12组后续golden回核

| 编号（原A/D建议） | 已解决（D2纯模型） | 仍待正式模型或真实门 |
|---|---|---|
| G01–02 原typed identity | kind/issuer/record与fixture proof匹配，原instance/subject/issuer/kind分键、typed HC与传输hint分开。 | 真实原store/subject/instance/region策略及全部metric，尤其step未有事实。 |
| G03 原client anchor | 同原键不因client更换而重建origin；闭组内恒定anchor校验，空client不成fact。 | 跨组历史anchor、别名、不可比变化与真实源owner证明。 |
| G04 同源alias | 缺proof、失权、仅region hint不成origin；相同fixture原证明的transport变化不改键。 | 实证同一fixture proof对另一个space仍ORIGIN_UNCHANGED；不能作跨space/restore授权；需真实本机owner、source partition/lease/epoch以及认证到原store的映射。 |
| G05 Long/null | 原Long?/i64?精确十进制，null≠0/负值，2147483648可表达；2^53外保本机、未知不成fact；闭组源版递增。 | 实际各域ID grammar（P1 ASCII token≤96，D2长度检查不是完整语法）；跨组历史/父链和真实权限；不可比只读事实不可被伪造原可比版本。 |
| G06 原时间 | native-evidence区分同UTC offset未知/0/已知/IANA。 | 实际完整fact frame未纳入独立typed UTC/offset/zone及raw对应，合成改变时间后FACT_UNCHANGED、组REPLAY_GROUP；真正半开区间/时钟/精度、真实源保存时间及P1/P2/统一Reader各域限制后置。 |
| G07 raw/projection | 严格UTF8、真SHA256分层、raw lexical差异，独立projection只接获准字段，未获准隐藏full/rawhash不影响结果；未授权null/value均DENIED。 | 实证修改native rawValue/unit不修改另给fixtureRaw时FACT_UNCHANGED；空raw也可FACT。需真实原raw与typed事实/时间/单位/精度/源保存时间相互证明，或完整typed独立规范proof及可信关系；生产字节decoder、来源与projection真实授权。原摘要或假raw不准充原件；未批准原hash/字段不外发。 |
| G08 墓碑/step等 | D2仍weight-only，不生成实际删除、无效步数值或其他原生记录，禁区口径准确。 | ID-only型墓碑、原scope/未知issuer、NotCurrent/GAP/no_record/source-incomplete、分段/聚合及真实Kotlin/Rust域准入没有在D2实现。 |
| G09 组顺序 | 首次双顺序同唯一稳定父链拓扑、正逆比较相同；缺父、跨原键、循环、分叉、同一rev重复、错域全拒。 | 原D1 ledger没有改；真实canonical encoder/decoder与确定组顺序、受方持久化回执/重放尚未联接。 |
| G10 完整原子组 | 100组本次实际GROUP；原D2 101/空组拒。 | 2MiB、完整历史parent、含已确认/新事实组的真事务、跨组不可拆、原receipt对账。 |
| G11 来源/域限制 | 合成scope主体、weight-only和组类型检查。 | 真实源metric权体现、各域具体schema/units/quality/字段/时间，不能只用metadata或粗domain确认。 |
| G12 原来源与活scope | transport/region hint不进入原键；batch代变、新binding另identity；原证据保持区别。 | 当前lease/真实权限先验、源cursor、源/目标实际owner/恢复原实例及alias lineage；不把原receipt/token变新活许可。 |

**本次发现的最小D3前置**：如需扩合成合同，先在唯一weight域真实已有raw形状/typed证据、同一绑定的owner proof做严约束；不能泛写第二套协议。原observedAt与SDK原metadata lastModifiedTime是不同字段；后者也不能替代HealthDesk实际提交时间。真源身份/授权/原存储仍独立host。原A `HcMapping.kt:15–18,34–49`、`HcCurrentFact.kt:27–66`、`HcSdkEvidence.kt:22–24` 精确输入来自 b34ecaff306678acbdfecf8f33edacfe5873b059。SDK grams=BigDecimal.valueOf(inGrams).toPlainString()，原g/raw文字/精度/Double rawBits及原offset秒；完整metadata包括id, dataOrigin, client ID,原SDK版本,lastModifiedTime,recordingMethod,设备tuple/null，原zone在HC不提供。实际P1（10150133290f2c69fe38ac3abed83a0539ee2b26 Contract.kt:16–19,27,59–66,81–118）已知offset无IANA仍可local点，要求正版本1..2^53−1、原ID token ASCII≤96、原时间ms及分钟offset±14h、weight g/kg、decimal约束、0<kg≤1000；f866117 Point强IANA另门不放宽。当前A mapper是端点/值摘要，不能变完整原raw/parent/stages/sha或真发送许可。D2的fixture proof仍只表示人工合成上下文，本文不主张其已验证真实Android身份。

## 复跑

使用已批准冻结源平铺到新临时目录及已核JAR，逐blob校验后，原文件不改：

```sh
java -Xmx768m -cp "$CP" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler \
  -no-stdlib -no-reflect -jvm-target 17 -classpath "$CP" CanonicalFinal.kt Harness.kt -d original.jar
java -cp "original.jar:$CP" od1canonical.HarnessKt canonical-vectors-final.tsv > d2-original.out
cmp d2-original.out evidence_kotlin-green-final.out
cat CanonicalFinal.kt CrossReview.kt.inc > ProbeCopy.kt
printf '%s\n' 'package od1canonical' 'fun main(){smokeCrossReview()}' > Smoke.kt
java -Xmx768m -cp "$CP" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler \
  -no-stdlib -no-reflect -jvm-target 17 -classpath "$CP" ProbeCopy.kt Smoke.kt -d audit.jar
java -cp "audit.jar:$CP" od1canonical.SmokeKt > observations.out
sha256sum d2-original.out observations.out
```

结果已直接同步D责任人；下一轮仅独立D3小步，不启动F1或重复源开发。这份记录不改旧分母或生产状态。
