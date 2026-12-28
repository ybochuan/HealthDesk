# H8-A / OD1 D3最后交叉复验（F0收口）

来源：[D3冻结 `ec10badc3c3365364ad4903b13ca97304094f5a9`](https://github.com/ybochuan/HealthDesk/blob/ec10badc3c3365364ad4903b13ca97304094f5a9/docs/quality/od1-h9a-f0-20261229/canonical-f0/hc-weight-f0/README.md)、[A/D2独立9观察 `8e4e2dc3ae6e5170a58bddcfd06536f515122aec`](https://github.com/ybochuan/HealthDesk/blob/8e4e2dc3ae6e5170a58bddcfd06536f515122aec/docs/quality/p5-h8-od1-d2-review-20261229/README.md)。只核有限合成HC g单点，不开展D4、不启动F1、无实际SDK/设备/权限/数据/数据库/发送，不修改任何冻结候选或main/CI。

## 真实复验与前9观察处理情况

`source-map.tsv` 所列8个精确Git blob已核验，12个JAR重新按照A锁定清单逐SHA核验（清单SHA256 bda6e6561775802d877d80f25b38090e7dd88f202e536cbfbba9e1a305fde2cb）。原D2 Kotlin前缀 + D3原最终fixture与model字节直接拼接、JDK21/Kotlin2.0.21/JVM17、-Werror真实编译、运行并与原D3冻结stdout逐字节cmp：**94/94，exit0**，SHA256 `3c316fe05200d16114a7ee83e3018b4f815826775f3d4d59ea24a71cb8c9e85f`；原golden SHA256 `adaa6b6e39288cc37f92f31bd5780197836cb94caf0ce462cd6158892c183582`。原Rust94/94只核源码及原证据未重跑，不累加旧分母。

| D2独立观察 | D3处理及范围 |
|---|---|
| native-clock-changed / native-clock-group-changed | 原typed UTC/offset/zone与批准完整合成raw必须逐字节匹配：mutate-time/offset/zone等REVIEW_RAW_MISMATCH，group-time-mismatch不成组；完整重新批准改时钟的原fact字节不同，不同原事实不冒重放。 |
| native-value-unit-changed | 改value/unit/precision/bits或源保存时间/设备等而保旧raw，一律REVIEW_RAW_MISMATCH；合法完整同源同rev改原值/保存时间等新事实/组冲突。 |
| same-proof-new-space | wrong-owner/space/epoch及空owner/space、错合成原来源namespace/kind/issuer/record/client、无独立exchange或未知原instance均拒；有新独立明确原实例/主体证明的fixture才保原键。真实native owner/lease/epoch/alias/restore并未认证。 |
| missing-vs-empty-raw | 缺/空raw为REVIEW_NO_RAW；错误批准hash DENIED；非法UTF8或原typed不一致拒，均无fact字节。 |
| non-P1-token-retained-candidate | 非法ASCII token/空client/97字符ID拒，Long?/null原生版本不截断；正版本1..2^53−1子集允许，超上界/不可比仍REVIEW。 |
| group-limit100 | D2闭组1–100、唯一稳定拓扑保持原验证；D3只单个已通过完整D3 fact的组比较，未扩大多修订/2MiB/跨组已应用父链及实际回执/交易。 |
| projection-boundary | 独立当前fixture session + 准确批准value/unit/null，wrong epoch/未批准值/失权/空scope拒；不读取full/raw/fact/hidden，三种hidden原metadata变化的获准投影同字节，同hash。真实选区、主体/来源映射/外发授权未接。 |
| origin-invalid-unicode | strict UTF8及原typed encode异常REVIEW，完整合法ID语法门。不等同于通用网络decoder、未知字段、重复键等处理已实现。 |

上述是D3合成单HC事实合同的实测覆盖，不将A当前摘要转完整原事实，不将fixture proof变为安卓/真实收发权限，不重复开发相邻域。

## 3个独立限界观察

在另一个本地临时编译副本末尾追加 `NarrowBoundary.kt.inc`，不修改D2/D3原始字节，和f866原 `SourceTimeEvidenceV1.kt`、b34原 `SleepRules.kt` 实编，观察3/3且exit0。输出SHA256 `a15f3764dbb113fcc40f0e329d69b8bdec2bc2b0d9b80577a5d21d8ab14df67b`，详见 `observations.out`。

- 低、高UTC年边界：加实际offset后本地年份可能为0或10000。D3合成FACT，但真实SourceMomentV1拒。P1原Contract.kt:65同样有本地年1..9999约束。正式域真实准入必须保留此门，不能拿D3代替。
- 合成raw grams词法61000.00、precision=2时D3允许；原SDK同Double按真实 `HcMapping.kt:46–49`/`HcCurrentFact.kt:55–63` 的BigDecimal.valueOf(...).toPlainString()输出61000.0，并须与原g文字/precision/sidecar一致。此处正是D3文档明确有限合成、非真正SDK raw decoder的范围，不能据其宽词法“修正”原记录或伪造真实原raw。

依D3原README，其有限合成目标已完成，不另开D4；原SDK JSONArray/metadata(真实lastModifiedTime、recordingMethod、device tuple)/raw bits取得、实际SourceMoment/P1及各域限制、源保存时间证据来源及精度、真实权限/alias/归档与恢复、目标真实domain validator/多修订跨组原子交易/网络decoder/receipt、睡眠/日步数/其他类型全部保持未验未接线。F1等真实合并宿主、设备和用户明确批准，禁止直接将A的摘要当完整raw/许可。

## 复现

从source-map逐blob导出平铺，准备并验证A原锁12 jar，CP为其已验证路径拼接。原D3完整编译：

```sh
cat CanonicalFinal.kt D3FixturesFinal.kt.inc D3Final.kt.inc > Final.kt
java -cp "$CP" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -Werror -jvm-target 17 -no-stdlib -no-reflect -classpath "$CP" Final.kt D3Harness.kt -d original.jar
java -cp "original.jar:$CP" od1canonical.D3HarnessKt weight-vectors-final.tsv > d3-original.out
cmp d3-original.out evidence_kotlin-green-final.out
cat Final.kt NarrowBoundary.kt.inc > Probe.kt
printf '%s\n' 'package od1canonical' 'fun main(){reviewNarrowedBoundary()}' > Smoke.kt
java -cp "$CP" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -Werror -jvm-target 17 -no-stdlib -no-reflect -classpath "$CP" Probe.kt Smoke.kt SourceTimeEvidenceV1.kt SleepRules.kt -d audit.jar
java -cp "audit.jar:$CP" od1canonical.SmokeKt > observations.out
sha256sum d3-original.out observations.out
```
本归档不改旧候选，不新建任何可运行生产协议；结果已同步总负责人，停止F0轮。
