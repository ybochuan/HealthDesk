# P1b — 冻结源事实 → 独立本地投影与交换资格的只读桥接（合成候选）

父候选：`258c889232e1aff6b0a41e85ea8946e45848eed5`，其基线为 main `60c81e0c5292b1539a0c7206244ca6dab2437584`。单独新增本目录；原 P1 分支、R0 v1、ManualBatch、手机/桌面原生存储及协议不变。仅纯测试，不新增生产 source adapter、指标、相互依赖、数据库或发送路径。手机/桌面独立离线运行，只在未来认可的合同边界交换数据。

## 冻结实码与最小接线设计

|职责|冻结文件 / 精确函数|未来承接及不可越过的边界|
|---|---|---|
|SDK 证据|05e `app/src/m5Hc/.../HcMapping.kt` blob b503441feb12264517d7d1c3bfc3ad66d36a0e72, `HcPage.add/day`；`HcSdkEvidence.kt` blob 1177b4f79b8fc134b9a190b492c2f18d24ecc22e, sdkComparableVersion/sdkStepIndex|原 origin package、record/client ID 和可靠版本、原 g decimal 与UTC/offset（IANA 可空）、sleep endpoints/stages、闭日 step aggregate 来源。不得填充 zone、伪造 client/ID、宽化版本、将 clipped index/count 补零或相加。真实 SDK 平台来源无 priority/zone 证明时待核；冷态 gap 不是无记录。|
|授权/账本|05e `HcPlatform.kt` blob 2384727f2c2325be2d720b0076bae2bc4d6a9881, inspect/read；`m5Lab/.../HcLedger.kt` blob 710bb8ff43c4eaf20b479c5f8e82665904593b46, write/missingAggregates/progress|保持当前真实 MemberGate.experiment / lease.commit / 实时权限复查与加密同成员事务。按原键和当前授权窗读取 **已确认本地事实**（不是从 SDK callback 直接发），通过只读 mapper 保留原始证据+本地 assessment；此前墓碑、检查点、回放逻辑不得复制。当前 scope 失效时，不读取历史；P1 DENIED 固定 REDACTED。实际跨进程与锁的检查本次未运行。|
|手机本地投影|05e `m5Lab/.../HcWeight.kt` blob cda4a5338346c1bc53bbefdf9e85775986d540c0、`HcSleep.kt` blob a505d6f50465c32debd098e32dc415c3635e99f9、`HcSteps.kt` blob 8e0a079450bcb8394fb60f0eb8e926658aec036d；共享纯 `SleepRules.evaluate`、`DailyStepRules.window/evaluate`|保留源本地 active/review/no record/provisional/缺口/删除语义。SleepRules.Valid(wakeDate=null) 仍需 review；仅闭日、已验证来源 DailyStepAssessment.Fact(value) 才讨论候选资格，provisional 不发。实际 HcLedger 与 Android SQLCipher 未在 Linux 编译。不得因 wire 可表达把本地未核事实升为业务记录。|
|交换授权/通道|05e `contract/ManualBatch.kt` 及 `app/.../WeightOutbox.kt` blob 7c69d0f0ca2a90e8c1d1f7f1ee6416d62bdfc152, freeze/claim/recover；main `p1/core/src/r3_delivery.rs` blob 03d600e730a2180958ea2794adf79793c65f5ccb|原 M4 只允许手录 android.manual.weight 当前有效 revision；不得将系统来源改标手录，也不调用原 WeightOutbox 传系统事实。P1资格恒禁止生产发送。未来单开源 namespace 与双方授权/接收待核、binding/generation/batch/digest 回执和冲突机制后才接线；设备 revoke/退场后拒绝。桌面端独立存储、本地业务不依赖手机。|
|桌面共享纯 R0|main `p1/core/src/ingest_contract/r0_shared.rs` blob d4c8ac933662809137fba9eaadb25e8ac72e879c, read_batch/read_with_policy/project_batch/decode|原规则仅三kind及既有 fixture namespaces/设备manual-weight；R0 v1只 upsert；系统 candidate.hc 不能被接收。通过纯 parser 不等于 R3 授权、审查、实际入账或真实设备能力。完整 R3/桌面项目未编译。|

实际 bridge 是测试夹具组合：fixture-only `sourceAfterScope` 先通过冻结 `ReadScope.accepts` 及 SYSTEM/SELF，才读取合成 thunk，再用**冻结真实规则**得到分段/睡眠/闭日 evidence assessment；三段合成链路测试还对原日期/区/offset一致性作断言，由真实 DailyStepRules 输出控制 P1 quality（review、missing、no_record 或 literal zero），不倒置资格判断。实际生产 owner 应在持有合法原生 fence 时进行真实源查询、验证当前 scope/generation/授权窗口和重新发布前检查；此处只测一个同步已给定 scope 快照，不证明并发撤权或跨进程安全。FixtureGrant/ReadScope 测试调用不是生产授权，也没有将 P1 evaluator 引入 app。

## 执行

以精确冻结 b7f4226 Android 6个纯源码及 main60c81e0 桌面 r0_shared.rs 导出到独立目录，保留相对路径。源文件不复制进本候选，`frozen-sources.sha256` 绑定真实测试字节，Git blob 核对如下：

|源文件|冻结 blob|
|---|---|
|HcSdkEvidence.kt|1177b4f79b8fc134b9a190b492c2f18d24ecc22e|
|SleepRules.kt|f300163ade6e19504f7361d06a469bff1c62e8ba|
|DailyStepRules.kt|cb3d8b5f86d6ab4d1a3ff2545a87c3b1969cb937|
|Scope.kt|c8e175cefe4e94f62d73f210fb4ed8c30bf12293|
|ManualBatch.kt|8ff1069e282ae962c65a5587d4691d0ed1b486eb|
|R3Json.kt|17f4412c1958c4f8bd15dff665bc4b7697bee1e6|
|r0_shared.rs|d4c8ac933662809137fba9eaadb25e8ac72e879c|

```sh
export FROZEN_BRIDGE_ROOT=/path/to/byte-verified-frozen-export
export KOTLIN_DEPS=/path/to/locked-jars
export CARGO_TARGET_DIR=/path/to/isolated-bridge-target
bash contracts/health-exchange-p1/bridge/check.sh
```

Linux Dot独立环境，未占Windows。Kotlin2.0.21/JDK21/JVM target17，依赖jar SHA 与 b7f4226 相符；Rust1.101.0，独立 crate 直接 include 原封不动 r0_shared.rs（16项锁定依赖版本及 checksum 全部匹配 main Cargo.lock），最终 strict offline locked。此 crate 没有产品依赖、也不改R0原始代码。编译警告为冻源中本测试未调用的 stored/elapsed_ms/staged_ms，不能视为完整桌面工程通过。

- Kotlin 合成 scope 全拒绝 RED：15/16；添加真实ReadScope gate 后16/16；追加真实DailyStepRules assessment→P1资格串联验证，最终17/17 exit0。
- Rust 冻结原 R0 纯模块5/5 exit0：实际冻结 ManualBatch 生成共享手工体重字节，桌面设备策略解析；普通入口拒绝 manual namespace；真实 R0 fixture weight/sleep offset-only、闭日 DST 原形状验证；拒绝 candidate.hc/伪装手工/无 IANA 手录/不明类型/删除。纯 parser 不是实际收发。
- 原 P1 check.sh 92/92 Kotlin、92/92 Rust，旧 R0 oracle 全部通过（10投影、26非法批、18 raw、5 wire、7序列30尝试）。
- 证据 SHA256：bridge-kotlin-red.log 60a7476e18895048dd358780225adb7286ee5be40cd92087b23969445704f7c5；bridge-kotlin-green.log 9d3e992baf8a711b99af0e85c2e217271d3f90938927a47222bb730dbec919f0；bridge-check-final.log 479de097f21632c57ce85552930454deb23879fde975e41071e5c9c74d405a89；bridge-parent-final.log 16555fd4051ba1e3bc417918b3ac143f996c70d13230157d205b1f4361d9a596；bridge-r0-final.log de4a3ec815fcc2cd4502c5452dd8235eb1df31084eb65bcad5a72cd5888b6f1a。

## P2 typed 指标准备（不引入生产新指标）

桌面 main 已存在普通测量 `p1/web/src/model.ts` Entry(kind, values[], context, date,time,offset,zone,source/batch)，kinds=bp/pulse/weight/glucose/temp，标准显示单位 mmHg/bpm/kg/mmol/L/°C；BP左右/未知与glucose空腹/餐后/未知 context；`p1/core/src/001.sql` measurements 是本地 payload，修订/作废有独立 dailyState，`ordinary_export/contract.rs` 枚举同五类。这是本地记录/手工模型，不代表其外部采集或新交换合同实现。Android冻结05e 只有系统 weight/sleep/steps；M7 2ee8091 是纯合成 BLE；统一7a7bc09 是独立JVM候选。R0 v1 不承载下列P2类型。

|指标|原始事实形状与取数证据|当前实际本地边界|P2最小验收门槛（下一独立阶段）|
|---|---|---|---|
|BP 血压|一次测量组合 systolic/diastolic；可选 mean/pulse/status/部位或袖带/用户标签，与原始单位 mmHg/kPa、测量时刻/offset/时区及设备身份同组；不能拆成不相关两条、不能把辅助pulse重复入独立pulse。|桌面已有 bp 本地双值与左右/未知；M7 SigMeasurement.kt BLS合成 sys/dia/mean/pulse/status，非产品记录；统一无BP类型。|同组不可错配、单位换算版本与原始精度保留、缺失分量待核、辅助pulse去重、时间来源、用户绑定、授权/回放/撤权/旧库、两端合同新增kind前先本地投影。|
|SpO2 血氧|原始百分比及有效/无效、测量质量/附属字段（如灌注）若存在、点式/持续观察类别、时间/源ID/单位，不由脉搏或缺值推断。|桌面普通五类不含SpO2；报告指标独立，不等于日常测量；05e/M7未接，vendor Metric.SPO2仅枚举且不允许真实读取，统一无类型。|零/缺失/异常/无效分明，范围为结构验证非医学判断，点与连续系列分隔，权限、单位及稳定ID来源、无损导入/回滚与UI待审。|
|Glucose 血糖|原始 mg/dL 或 mmol/L 及十进制精度，明确测量上下文、样本/设备来源、血糖点值与CGM间质液系列不混淆；不要根据时间自行填空腹/餐后。|桌面 glucose mmol/L、fasting/after/unknown；05e/M7及统一均无实际采集类型。|版本化单位转换（原文与规范值并存）、样本/CGM区别、缺测/时间窗/撤权/重复读、上下文未知不补、两端显示/版本审查。|
|Temperature 体温|°C/°F、原始精度、部位/方法及可信测量时刻；环境温度不是体温。|桌面 temp °C；M7 HTS合成含 site、可选设备localTime、真实采集/存储无；统一无类型。|双单位可复现原文/精度，测量部位缺失明确、不把weather时刻/数值当健康观察，异常/无效/旧版本/撤权及待核。|
|Pulse 心率|bpm点、仪器可能附 RR ticks/energy/contact；瞬时/平均/运动样本及BP附属pulse明确区分。|桌面 pulse bpm；M7 HRS合成bpm及aux，统一Point/PULSE整数bpm仅JVM；05e真实SDK未接HR。|源身份/时间不可用不补，整数/单位、附属值语义/质量、运动统计与点值隔离、同一测量组去重、失权与历史修订。|
|BodyFat 体脂|百分比原始小数、测量组与体重可关联但独立值，方法/设备、可信时间；不是BMI，也不推断未知身体成分。|桌面普通五类无体脂；M7无BCS，荣耀仅预留；统一BodyFatPoint及0–100结构规则仅JVM候选，不代表临床阈值。|保留百分比原文、与体重组不重复、不替代BMI，未知/非法/零区分并按确认策略处理、实际设备协议及授权先验证，独立本地schema/审计/恢复/UI，再谈交换。|

共同门槛：手机和桌面分别采用已审查的版本化 typed 本地模型，不打通业务调用链；官方/真实型设备来源证据、授权前无读取、权限/epoch/代次失效拒绝晚回调，原始权威单位/时刻/身份与规范投影分离；缺损或未知仅待核，跨源不猜重。后续同步合同单独批准，需双端黄金/负控、加密账本事务、恢复/墓碑、冲突、授权/回执实证。P2尚未开发。
