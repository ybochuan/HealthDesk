# H8-A / F0 · 原生 M5 当前事实 → 共同只读证据（2026-12-29）

## 范围与冻结基线

承接独立总纲 `dbf92bee6eb8e7eea8519c3637f696a08f2797d6` 和[三端 H8/H9 方案](https://github.com/ybochuan/HealthDesk/blob/2975410a567a1bddf72da8b1d9c6fe88f2a7ddcf/docs/quality/p5-h8-h9-three-end/README.md)。本批是 **F0 独立编译合成候选**，不改 Android App/Gradle/sourceSet、HcLedger/原始SQL、Room/SQLCipher、MemberGate、旧原生测试、R0、P1/P2、统一来源 Body/Reader/Owner/Storage、新协议或任何生产权威/发送。当前M5产品以 `b34ecaff306678acbdfecf8f33edacfe5873b059` 精确源为审查输入；独立统一来源 `f86611719c006665aa76f2d3c4000604153ae2de` 与六类型合同 `10150133290f2c69fe38ac3abed83a0539ee2b26` 保持原字节；原CurrentFactHandoffTest来自 `c2888e7b79fc03e883c8cc59960ffc9ca4c89fab`，R0 oracle来自 main `3a028883af3fdcb542fd90e47a155d7b21e8b132`。逐文件Git blob锁见 frozen-sources.tsv。

**不是另一个来源账本，也不是OD1或任何新wire。** 不创建授权/source instance/主体、出站任务或回执，不调用真实HC、真实SDK、原生应用权限、设备、Windows、真实成员数据。仅当将来H8真实接线明确批准后，实际native owner才能从原 `HcPlatform.readFreshWithFact` 的已确认当前选择、真实cursor/MemberGate/权限下使用这种证据映射。严禁缓存到锁屏后、跨线程泄露旧事实、把本地回调结果写进业务记录或发往其他程序。厂商/BLE/私密06f继续禁止。M5现有冷SDK的历史RED及后续独立合成GREEN证据不变；此F0不重跑任何实际SDK或宣称新APK通过。

## 唯一原始权威与F0的最小职责

原 `HcLedger.kt` blob `f81c530d956033913c4669d80b254f10557b5242` 的 `HC_CURRENT_SDK_HEAD` 只读SELECT同时固定source（成员/SDK/kind）、origin、record、当前serial、完整page、active event、当前seen并排除deleted/head和SDK ID-only tombstone。实际 `HcCurrentFact.kt` blob `d40b1ad52398fabd8f226de6681588b90f13f2f4` 则解码当前Weight/Sleep受限摘要、比对真实SDK client ID/可比version及原raw/时间证据，保留半开授权区间。原 `HcFactFence.kt` blob `394a978c06945026fb06c6220235ebe6e4587573` 的 `withVerifiedSdkFact` 在两次权限刷新、短 lease.commit、checkScope 内选择和同步消费；真实 `HcPlatform.kt` 的 checkSelection 再检查当前cursor serial、日期及本机成员/真实权限。F0复用该函数，不绕过、不延长权限，不自己生成SELECT或写新存储。

此次真正新增一个小而有界的本地证据mapper `NativeSourceEvidence.kt`：

1. `withCurrentSourceEvidence` 仅围绕现有 `withVerifiedSdkFact` 的同步回调调用私有投影；先核原选择key类型、精确原origin/ID、原client/可比较revision，再复用f866 `SourceMomentV1` / `SourceIntervalTimeV1`。映射完成、交给消费者前再调用相同checkScope和lease.live，不在短事务里加网络请求，不捕获或改写授权失败。不得把不明来源数据直接传入；此处测试的read只来自真实冻源decoder或合成步数状态，非实际平台授权。真实native接线应使用原有回调的已验context，而非新增可任意传入proof的公共API。
2. `CurrentSourceEvidence.Weight`：原 `HcLocalFact.Identity`（不可变SDK issuer/origin、record、可空client、可空native-comparable revision）直接引用；literal grams、unit g、已验证的原offset/UTC原封保留。HC来源本来不提供原IANA，即使外界提供“正确”的region也不认作原SDK证据。已真实native可比较的9007199254740992保留，不扭曲成旧协议上限；超过R0/P1 ID长度的源ID也原封不动。仅本地证据，未调用合成Grant/生成wire。当前decoder摘要没有原始不可比SDK numeric revision，保留它的null语义，不从其它值推断版本。
3. `Sleep`：保留实际native identity与UTC_ONLY/OFFSET_ONLY两端及独立offset，不输出阶段数/阶段列表/当地醒来日，因为原摘要不释放原stages；不把未知当地日、亚毫秒、超V1整分钟±14h的时钟强行改为合法日期。UTC_ONLY/offset-only仍不进入旧统一 `Point` / `SleepInterval` 强IANA路径。
4. 日步数仅 `NoRecord`、`AggregateGap`、`SourcesIncomplete`、`NeedsReview`；只有Day key可释放这些状态。原M5实际聚合没有完整优先级证据时，raw count 0、1234、未返回等都不是有效日值；clipped原分段只有交集证据、绝不加总/补零。本候选没有count字段、业务日界、阶段或新Tombstone对象。record key的 `NotCurrent`（可能被删、过窗或serial不符）不证明具体原因，禁止推断可发送删除。
5. 任何实际clock/identity/key不能忠实表达或不匹配皆中性NeedsReview，不放宽已有decoder和P1/P2；授权失效则原fence拒绝消费，不将授权失败混为“无记录”。读取权限绝非交换许可。Evidence非Body/Change/Measurement/Storage，不是新native持久schema，更不是可传输样本。

## 新增直接见证与复验

`emit_sql_witness.py` 导入**原**冻结 `current_sdk_sql_probe.py` Admission fixture、使用其从实际 HcLedger 取出的精确 DDL/SELECT，在内存SQLite仅加入不可识别的合成测试行；从实际SELECT结果（缺失或raw/current revision/client sidecar）导出23个synthetic witness，交给实际 `decodeSdkHead` 和新mapper（不是自己重写原SQL或伪装Room）。此23是数据行数量，不是23条额外JUnit。实际编译13条F0 JUnit（其中多例共用一个断言组），包括：

- 原生当前可见事实、原始g文字/单位/原始身份与offset；未知client/revision、不被P1/R0限制偷偷截断的原native长ID/Long版本。
- 真SELECT过时serial、进行中的baseline、原source/origin/record不符、review-only、retained历史、deleted-head、同源SDK-ID墓碑都不产生值；同版本合法已接纳值不被另一源墓碑或未证明的高版review替换。
- SELECT已有head但真实decoder因排他窗口point、sleep超窗而返回NotCurrent；raw形状矛盾、亚毫秒和+15h偏移不得扩大V1语义、空sleep区间保持review。
- Sleep终点等授权exclusive边界允许interval半开语义：保留start UTC_ONLY/end OFFSET_ONLY；不制造stages；错查询key/kind、虚构zone、伪可比revision皆拒绝释放。
- `classifyClosedSdkDay` 真代码区分no-record/gap/source-incomplete/source-proof；实际 `sdkStepIndex` 裁剪交集keepRaw=false，仅影响gap见证，不生成任何值。
- 使用冻结实际LeaseArbiter和HcFactFence，授权前、读后撤销、第二次权限探针失败、cursor选区变化均不消费；新增映射后同步scope复查负控，已证实缺少这一复查时测试失败，真实合法回调只消费一次。

### 测试结果（2026-12-29 云端）

TDD 初始中性mapper 4/12（8失败，真实编译）；将类型断言明确并增加映射后scope失效负控后，第二轮 RED 4/13（9个明确断言失败）；最终正确实现13/13。**最终一次全量check.py退出0**：

|实际执行|结果|
|---|---|
|源和依赖身份|71实际Git blob、12锁定JAR SHA256；JDK21.0.13.1/Kotlin2.0.21/JVM target17|
|本次新F0|13/13 JUnit，23条实际冻SQL→解码→mapper数据见证|
|既有冻结CurrentFact、V1、legacy handoff及fence|37/37 JUnit（12 V1 +9 native事实解码+5 fence+11 legacy bridge；本轮实编的是当前b34/f866具体源，不加计为新功能）|
|原实际SDK current selector合成探针|12/12 SQLite （原测试未改）|
|f866完整统一源BoundariesKt|exit0，原34组PASS输出全部通过（另原18合成运动文件SHA核对、FTMS54001/11535正负断言）；不是34个新单元测试|
|1015013共享Kotlin|P1 92/92、P2a107/107、P2b126/126，原raw retention/字节边界/不可变通过|
|main原R0 oracle|IANA2026f 10投影、26非法批、18 raw+5wire、7序列/30次尝试通过|

脚本真实编译原冻结 Scope、LeaseArbiter、SleepRules、DailyStepRules、HcCurrentFact、HcFactFence、HcSdkEvidence、f866全14个unified main及18原tests、P1/P2 Kotlin/runner等。与原time-evidence验证一样，只由实际MemberGate/HcAuthority/HcLedger取三段确切原生类型签名，**未编译真实Android MemberGate/HcLedger/HcPlatform/Room或调用任何真实SDK**；HcCurrentNativeLedgerTest与HcMapping仅引用供核对，不声称这两个Android源码已编译。SQL witness用精确DDL/SELECT及标准SQLite内存，不是原生SQLCipher/实际成员库。Rust未重编，旧Rust P1/P2结果只属原1015013。无设备/业务数据、无原生APK测试、无CI。

|冻结证据|SHA256|
|---|---|
|初始12项RED|73cc53ace5f7c9943d1d5b51e9008fb3be84034c12dcfcb291d1645e90ae5143|
|第二13项RED|fed9cf1fd71cc72bf965f6ebe223f89a09b40602c961b6f73a69a6d16a7e1314|
|最终全量GREEN stdout+stderr|744149266fa879abd36579b88ba0f7ba39bcf76601187bca562db27783f5a183|
|固定合成23组SELECT witness（可重生）|5a04c60c565a3f3217d6362462b5a927f1bf508837a3b6b334c6e26830c294ef|
|新mapper|864829132e1386ec7bab88221183af272d8bf496eaf3070fed964ade6ccae972|
|新JUnit|854af8ea39e1ac587617536467ac4f68bd2e3078a6dcd2c76cab812437280575|
|71源清单|19b26c40385cdee00b4f3f69494ebec4de2d0a53999ab618a267ef32b66bc8ba|
|原12 JAR清单原字节|bda6e6561775802d877d80f25b38090e7dd88f202e536cbfbba9e1a305fde2cb|

## 复跑（请勿在实际App/设备或真实数据目录执行）

仅独立临时目录，先备齐固定JAR及Python jsonschema、tzdata2026.6 / IANA2026f。脚本禁下载、保持原源输入逐Git blob与JAR SHA校验。完整仓库已有各冻结对象或可以从已授权私库按精确ref离线导出，勿使用当前分支冒充被冻结版本：

```sh
D=mobile/health-source/native-f0
T=$(mktemp -d)
while IFS=$'\t' read -r commit blob path target; do
  mkdir -p "$(dirname "$T/$target")"
  git show "$commit:$path" > "$T/$target"
done < "$D/frozen-sources.tsv"
python -B "$D/check.py" --frozen-root "$T" --deps /path/to/verified-locked-jars
```

`--focused-f0-only`仅局部新JUnit调试（真实RED使用），不作为完整回归结果。最终GREEN必须按无该flag的完整命令。没有真实Android或Rust toolchain实测时保持原真实门禁未通过。

## 下一门（F1/H8-A 后续）

先复核PR20已合宿主精确源和构件，选只读合成实际 .m5hc native callback接续，保持 `HcPlatform.readFreshWithFact` 的同scope当前owner、现有授权fresh检查/serial选择和生命周期，无额外扫描、无读取私有SDK历史、无第二写库、无真实用户权限。用实际Android Room/SQLCipher原成员、已冻结的4/16KB合成fixture再次核对观察语义，同owner过期/锁/切人/撤权后**不释放任何值**，源墓碑/原cursor/原history未改；原H4真实SDK语义和旧RED不作回填。只有F1实际native门禁通过才评估本机受控显示、显式来源授权、后续完整睡眠原阶段/值和已证实步数的实际只读证据。统一OD1、真实source binding与协议/发送由另一路独立门禁，F0不承担也不先启。普通独立程序各自本机权威，06f不进入普通合同。
