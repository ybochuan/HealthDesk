# A / D 第二轮共同合同输入：实际冻结原生来源与OD1 F0交叉审查

## 判定范围

只读审查 [A H8-F0 712ebd3](https://github.com/ybochuan/HealthDesk/blob/712ebd356abed5b968693f20bc564396c4a729f1/mobile/health-source/native-f0/README.md) 与 [D H9-A F0 5fd4340](https://github.com/ybochuan/HealthDesk/blob/5fd43403fd7dd4ecc08fc8332cc8879a632b5b4f/docs/quality/od1-h9a-f0-20261229/README.md)，同属总纲 `dbf92bee6eb8e7eea8519c3637f696a08f2797d6` 的独立test-only候选。本项不产生第二交换协议、canonical bytes实现、实际许可或发送；未修改两份冻结代码、既有合同或产品。两路已有F0结果保留原范围，不称已互通。以下是 **正式canonical/真实H8接线的P0否决门**，不是宣称原F0设计漏标其已声明的限制。原A已清楚限定只读摘要；原D已清楚限定模拟ADD/EDIT、可比较正整数、每批一组及伪证据token。

## 实码交叉结论

| 维度 | 实际来源及差异 | P0进入下一轮条件 |
|---|---|---|
| 原稳定身份、同源alias | Android `HcPlatform.kt:129,236–254`、`HcLedger.kt:14–21,35–41,81–119`（`b34ecaff306678acbdfecf8f33edacfe5873b059`）真实source key是 [space,"android.hc.v1",kind] 并在原成员sourceStore内；没有全局稳定store/region字段。原SDK issuer=dataOrigin.packageName、id=metadata.id、可空client anchor，删除也按type scope。A CurrentSourceEvidence只包含Identity及Weight/Sleep种类，没有经认证的opaque主体/跨端原store/region、alias或交换权。f866 unified Source.kt:11、Reader.kt:206–239、Binding.kt:9,125：当前Source结构包括transport，Reader仅在一个Permit内按origin+id看头；P1 Contract.kt:28–40按source/instance/issuer/id/member/kind精确判重。D Types2.kt:3–9区分manual/provider/file及粗OBSERVATION/SESSION，但Provider字段未表示原record type和client anchor。| 共同稳定origin要按真实原typed namespace及原store证明，不从locale/当前时区、目标owner、bridge/transport、batch/sourceInstance或binding/generation推原region/instance。原record ID不替换为client ID。client锚保持原值/null并严校变化，不把换client直接变新origin。跨通道只有真实同一原身份及alias证明才逻辑关联，否则分开待审核。未知原身份或region不能自动准入。|
| 可比较源版本与原修订 | `HcSdkEvidence.kt:22–24`只在非空client、正Long时比较，`HcLedger.kt:198–211`发生旧版/不可比/同版冲突/退休不同状态；原raw metadata仍存原始SDK版本，A只保留可比Long?。A原23 SQL witness中 `native-long-version=9007199254740992`、`native-long-id=97字符`、`native-no-client/native-unknown-revision=null`。P1 Contract.kt:16,27、Reader.kt:209旧门上限2^53−1、ID≤96。D Types2.kt:18源版Int且LedgerFinal.kt:28–31,94正数/单调。| 版本字段来自原生，区分原raw声明、比较资格和源revisionRef/parent；精确表示或明确不支持，不经Int/double、剪ID、补0/1/猜rev ID/时间/目标CAS。未知version不可自动advance；完全原证据相等可讨论replay，但本地可见首条不等于交换准入。保留旧域上限和原reader；正式新格式尚须双语言明确数值编码和预算。|
| 原时间、精度及域准入 | A用f866 SourceMomentV1（UTC精毫秒、分钟offset±14h、zone可空）及SourceIntervalTimeV1；真实HC没有原IANA，Weight必须有原offset；Sleep允许起点UTC_ONLY/终点OFFSET_ONLY。P1 Contract.kt:56–66,93–142允许已知offset无IANA的local点；wire shape即使true也可能local REVIEW/candidate false。原f866 Source.kt:133–149,167–170却要求Point强IANA和Sleep端点zone；D尚无typed time payload。| 共同标签容纳已证状态并保留null≠零、源UTC/offset/IANA/精度/源时钟；具体domain validator决定准入（不能用共同形状放宽旧门）。不得猜原IANA/偏移/日期，receiver时间不能顶替源时间。point < until；完整interval end=until可，窗外/截断不得冒完整原事实。亚毫秒/不支持offset留本机，不修正原。|
| RawProof / FactRevision / restricted projection | `HcMapping.kt:15–18,38,47–49,51–79`的原raw包括完整metadata、lastModifiedTime、recordingMethod、device、SDK double bits、阶段代码及原端点；A只释放受限g文字及时间、身份，Sleep仅端点，不提供原stages、原metadata/raw envelope、源保存时间、完整父链/operation。当前g来源是SDK Mass grams 的 `BigDecimal.valueOf(grams).toPlainString()`，不是原物理显示单位或器械尾数；同投影值不等于同raw。| A摘要绝不能充当full body、原字节hash、完整revision/parent或“无阶段”。原raw仍由唯一真实账本持有。原证据与受限投影各有独立版本/域摘要；只有获准范围可投影，未批准原文或原hash均不外发。source timestamp与source savedAt/接收时间分开；RawProof、FactProof、GroupProof与BatchProof不互代。|
| 墓碑、缺测、step裁剪 | 真实Ledger `hc_sdk_deleted(source,record)`（81–91,281–307）独立ID-only删除；旧source范围/other-source隔离，未知issuer不能猜。A NotCurrent同时覆盖删、未见、hidden、过窗、stale cursor；A不提供可发送墓碑。HcMapping.kt:70–105、HcSdkEvidence.kt:7–18、HcCurrentFact.kt:94–100：clipped segment仅时间索引，raw=null；真实aggregate缺完整优先级/来源zone不产生有效步数，A没有count。| status not current/no record/gap/source-incomplete/review互不等同、也不等于0或delete。原墓碑只有确证的typed源作用域/原身份/真实动作证据才候选，缺原issuer保留native。不得用源空页、撤权、设备不在线、段裁剪、聚合raw0/1234猜完整值或自动删除。|
| 组修订顺序 | D LedgerFinal.kt:32–34,49–57,88–98 的sameGroup按set，批比较按List，commit按List逐项父链；实际新微探针证实 fresh reverse为MISSING_PARENT（零写）、reverse先stage失败后正序同组被RECONCILE_ORIGINAL、已核正序组的reverse为OP_REPLAY。原79向量的stage-list-reorder/same-operation-members-set-reorder仅后到旧组，不覆盖首次reverse。Rust原源同结构（rust-ledger-final.rs:31,43–49,72–82），本轮没有重跑Rust。| 明确一个语义：完整组可按唯一父链拓扑规范排序（独立节点稳定键，不能假排序形成父链）或原顺序有语义并严格进入组identity。优先按总纲“不可变成员集合”选择唯一、无环、父在子前的规范顺序；canonical wire必须唯一，原已冻wire重排不能成同batch。处理缺父/外域父/循环/重复/同原rev异proof与部分历史已确认的组必须完整审核、整组零写；不丢成员，不按header/digest token作授权，不以单条已应用偷换整个组回执。|

此外，`SourceMomentV1` 类型存在不等于真实源权限，`CurrentSourceEvidence` 类/Identity对象相等也不能作为跨端稳定键。实际F0 mapper只有与原 `withVerifiedSdkFact` 同步回调及最终scope/lease检查中才可消费。未来F1由真实owner证明scope/serial/epoch、绑定身份和原raw访问许可，不应额外扫描旧历史、复制native账本或生成新源协议。P0任何缺证使该事实保留本机只读/待核，不将整个采集端误判失效。H8与H9分开验收，真实设备/厂商、R0、06f、原生产权限仍不变。

## 可复查合成见证

实际读回并编译 `source-map.tsv` 的7个精确Git blob，依赖为A原锁12个JAR（`mobile/health-source/native-f0/jars.sha256` SHA256 `bda6e6561775802d877d80f25b38090e7dd88f202e536cbfbba9e1a305fde2cb`），重新逐jar校验。JDK21.0.13.1、Kotlin2.0.21、JVM17。原 D Kotlin 79/79 输出 SHA256 `ae1b1776845755c9f6640869f672dbda6b3332bbe25e0a01caf65c7a4d014418` 原样；另在同一编译输出运行 `CrossCheck.kt` 的8项**当前行为观察**，exit0，见 `observations.out` SHA256 `31df569fcfd200cea810294e188b84c48774b752287624f3635af885c9abf845`。其8/8不是8条新设计验收通过；逆序结果正是现阶段设计缺口。原A 13/13/37/37与SQL witness SHA256 `5a04c60c565a3f3217d6362462b5a927f1bf508837a3b6b334c6e26830c294ef` 为A原独立实跑证据，不重复计为本次。此轮不重新运行Android、SQLCipher、真实HC或Rust，也不构造真实Wire/签名/票据。 

独立临时目录中准备source-map所列SHA文件至其target平铺名，逐Git blob核验；`deps`含A原锁的12个jar并已逐个核验。以下为实际编译命令（PATH JDK21，`CP`为12个jar的路径分隔符拼接，`CrossCheck.kt`来自本独立目录）：

```sh
java -Xmx768m -cp "$CP" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler \
  -no-stdlib -no-reflect -jvm-target 17 -classpath "$CP" \
  Types2.kt LedgerFinal.kt Harness2.kt HcSdkEvidence.kt SourceTimeEvidenceV1.kt \
  SleepRules.kt CrossCheck.kt -d cross.jar
java -cp "cross.jar:$CP" od1fixture.Harness2Kt vectors-final.tsv > d-original.out
java -cp "cross.jar:$CP" od1fixture.CrossCheckKt > observations.out
sha256sum d-original.out observations.out
```

`followup-vectors.tsv`列出12组新golden需求，**全部待D/H8后续正式实现与真门验证**。不定义新wire字段或编码，不要求目前仅共用概念的旧fixture出现新产品行为。正文及该表已发送D负责同一OD1 canonical合同，避免另造规范或改原freeze。
