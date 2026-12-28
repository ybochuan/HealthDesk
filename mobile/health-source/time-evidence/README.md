# Source time evidence V1（只读承接候选）

基线 `7a7bc09a9b31ee5997414bc3c2fae41c40139647`。延续 M5/统一合同核对 `c2888e7b79fc03e883c8cc59960ffc9ca4c89fab`，参考 M5 原生冻结 `caf9db2fbd6cb42bbdd024fd7a339b3506f54e7a` 与原实证 `af7856560ec042333b2ff927b57d9047380e72b2`。仅新增独立的 `SourceTimeEvidenceV1.kt` 和此离线测试目录；旧 Source/Binding/Reader/Owner、HRS/运动、手录、日界、R0/P1/P2、M5 source ledger 均未修改。没有加入任何厂商 SDK、权限、UI、自动读取、数据库写入或生产发送入口。

## 设计及可接入边界

`SourceMomentV1` 保存已经由来源提供的 UTC Instant、原 offset seconds（可空）、原 IANA（可空）；模型版本恒1，字段不可变，构造与普通 data copy 不对外开放。它做的是**结构一致性检查**，不是授权或真实性证明，也没有自动读取系统时区。仅允许能精确代表当前合同的四位 UTC/local 年、整数毫秒、已知偏移为整数分钟且 ±14小时。亚毫秒、非分钟历史 offset、超界、时区与 offset 不一致或者只给 IANA 无原 offset 等返回 null；原始 provider 资料仍由其加密账本管理，不截断、补造或写第二份。

|证据|V1 结果|后续解释|
|---|---|---|
|UTC，offset 和 IANA 均原始明确且一致|IANA_AND_OFFSET|只是形状一致，必须由实际来源证明字段真实性。|
|UTC、原 offset 已知，IANA 未知|OFFSET_ONLY|本地来源时间证据可读，不按偏移猜 Asia/Shanghai。|
|UTC 已知，offset、IANA 均明确未知|UTC_ONLY|仅保留真实 UTC，不生成自然日、当地时刻或历史时区。|
|UTC 或 offset 不可精确表示、zone 伪造或冲突|拒绝|原记录由来源保留待核，不扩大任何既有合同。|

`SourceIntervalTimeV1` 用冻结 `SleepMoment` 与 `SleepRules.evaluate` 校验严格正向区间，仅保留两端时间证据（含独立 offset 和 zone）。调用时间规则的 null stages 只表示**此次校验不携带阶段**，不证明原 sleep 无阶段；本类无 stages、wake-date、日步数/分桶或医学结论字段。UTC_ONLY endpoint 可作为原始时间证据，但不能因此进入当地日期/睡眠/运动业务投影。

本候选在**合成测试**中直接调用实际 M5 `decodeSdkHead` 获取已接纳事实的原始字段：
- 体重：61000.0 平台克、SDK原源 ID / client / revision 不变，+08:00 与未知 IANA 保留为 OFFSET_ONLY。M5本地允许的 +15:00 偏移在V1拒绝，不宽化合同；零值、未证明版本等不同语义仍由原有 M5/P1 阶段决定。
- 睡眠：原起点 offset 未知 → UTC_ONLY；终点原有偏移 → OFFSET_ONLY，未知 IANA 不补，阶段不重建。
- 已删除/不在授权窗、no record、aggregate gap、source incomplete/review 都不是 source clock 或数值事实；不将 raw step segments 加总、不虚构零或 tombstone。

两个新类型都不实现 Body/Change、不产生 Sample/Reader Commit 或同步包，没有 adapter 注册。现有 `Point` 和 `SleepInterval` 的强 IANA 路径依然严格拒绝 offset-only；这是有意保留的边界。本批只完成忠实的时间证据表达，不等同于业务数据已接通。

## 真正接线门禁

1. 未来同一 M5 `MemberGate`、同一授权窗口及游标/原 SDK revision 下，以 `HcPlatform.readFreshWithFact` 的真实受控摘要映射为 V1，随后仍需要显示/消费时同一成员的重新授权，不缓存到锁后，不重复持久化原账本。SDK origin/record/client/revision 和真实 app source identity 独立，不把 SDK ID 当成员/手工测量/业务结果 ID。
2. 本地新投影若接受 offset-only，单独列出可接受的指标、质量、显式“来源时区未知”状态和日期规则。不得统一放宽 hand-entered IANA 约束、运动轨迹、闭日步数、生理类型/单位、P1/P2 形状或现有 Reader。睡眠完整阶段、SDK ID-only 删除、历史恢复、本地有效 revision 另做有界授权读取与双端合同。
3. 真实 SDK 权限、native verifier / owner、授权绑定、来源冻结、有效事实与显示、交换回执需 Android/桌面实际验收；不以 fixture Grant 或此时间模型自证权限。现有 M5 冷 AVD 官方 aggregate gap=2 仍独立 RED，不自动重试、不用后启动/已播种状态关闭门禁，不启实时传输。

## 实测

- TDD：仅同签名中性实现 4/11，7项预期正证据失败；真实实现11/11。补数据类的值相等/普通 copy 不公开/输出不泄露原日期断言，12/12。未添加待核事实的值推断。
- 冻结 M5 真映射代码、原生 fence 与真实 LeaseArbiter 直接编译并执行既有 `HcCurrentFactTest` 9/9、`HcFactFenceTest` 5/5；冻结 P1/P2+统一源承接 `CurrentFactHandoffTest` 11/11；连同新12条，共 JVM **37/37**。冻结 M5 当前原位 SQL 查询探针 **12/12**。
- 完整原统一源 `BoundariesKt`（原始13个 main Kotlin、18个 test Kotlin 文件均保持原 blob）运行成功，原运动 fixture SHA 完全一致；35行PASS包括 fixture hash 和原统一源34项通过输出；其中 FTMS 54001/54001 合法、11535/11535越界拒绝，原 scalar、sleep、daily steps、源码授权/撤权、HRS、运动、文件、JSON等既有断言全部通过。这是原 suite 的输出组数，不伪称为 35 个独立单元测试。
- JDK21.0.13.1、Kotlin2.0.21，冻结 jar + Jackson2.16.1，最终离线脚本退出0。完整日志 SHA256 `d4bbf70e57584d7df54d1e789315f49dd7412733fb64fed1b81969ccb300c532`。
- 本批没有重新构建 APK、实机/模拟器、SDK读权限、真实数据库或 UI；M5此前官方16KB 19/19 与冷 aggregate RED 仍保持各自独立既有证据。

### 复现

`frozen-sources.tsv` 55条原始文件 blob、commit、路径与独立导出路径；同一项目不同冻结快照只导出供合成编译，不复制进产品。测试脚本核验每一个冻结 blob 和测试 jars SHA256，编译真实代码而仅抽取 MemberGate.ExperimentLease 等 Android 壳的精确签名。全部离线，无读取真实健康数据。

```bash
D=mobile/health-source/time-evidence
T=$(mktemp -d)
while IFS=$'\t' read -r commit blob path target; do
  mkdir -p "$(dirname "$T/$target")"
  git show "$commit:$path" > "$T/$target"
done < "$D/frozen-sources.tsv"
python "$D/check.py" --frozen-root "$T" --deps /path/to/locked-jars
```
