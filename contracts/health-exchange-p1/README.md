# P1 采集与两端独立交换资格：纯合同候选（2026-12-28）

基线 main `60c81e0c5292b1539a0c7206244ca6dab2437584`。仅新增本目录，不修改 R0 v1、桌面数据库/IPC/网络、Android 原生账本或 ManualBatch/WeightOutbox。手机与桌面继续为独立离线程序，本候选仅对未来授权交换的资格做相同判断；不建立通信通道，不生成待发送任务，不执行数据库写入，不支持双向同步。**production_send 永远为 false。**

## 依据和边界

- Android 05e 冻结 `b7f422619aef3fff37c2aed776514a12c32821ea`：HcMapping/HcSdkIdentity/HcLedger/MemberGate；文案候选 `30d92ffcb4ea1db69ced1b533937889b47a8014c` 不改变这些语义。真实 Health Connect 的日聚合在两个独立合成 AVD 冷态暂缺，诊断分支 `811a5ea966c6f6ea411ba64431e8391298058ef8`；不可用分段推断零或总和。
- M7 `2ee80914946f2d26746c0b0aae02f4e790fa50d9`：合成 BLE 回调围栏，尚无真实设备事实持久化。vendor `3e09dc8f993c1dae0963a740899824766f3e3aca`：仅测试源集的合成角色/权限/分页。统一来源 `7a7bc09a9b31ee5997414bc3c2fae41c40139647`：独立 JVM Reader/BoundPort/Owner/Storage 候选，非生产连接器。
- R0 原结构支持 weight, sleep_session, daily_steps 的 upsert，现有 namespace 与 M4 手工体重限制不变。这里的 `wire` 表示 **R0 数据形状可表达性及必要识别字段**，不表示 R0 接收、现有真实 source namespace 已批准、平台数据可发送或桌面已入账。虚拟 `candidate.hc` 不被 R0 授权，是独立 fixture 标识；把系统来源改标为 `android.manual.weight` 明确拒绝。
- 本候选不实现构建一份可传输 R0 批的职责，不将原始 SDK ID 哈希替换为新的身份，不替代现有 SDK ID-only 删除规则、可靠版本判断、SQLCipher/原子回执、或源适配器权限。生产集成后必须由各端的独立授权 owner 提供经验证的 source/membership/epoch/generation/metric/read/export 界限及持久化上一版本，而非相信输入中的声明。

## 合成决策

共享 golden/negative TSV 是测试向量（含测试预期、合成授权上下文 fixture 名），不是设备输入/传输协议。两端测试 harness 将 fixture 转成与测量分开的固定 Grant（明确源、实例、成员、epoch、授权代次、指标、允许操作、半开时间窗和签发者），传给纯 evaluator。这里没有真实凭据或授权票；平台权限及原始 handle 证明留待下一阶段。接入前须通过真正 owner 验证，禁止使用 fixtureGrant 作为生产授权。

原始记录字段在不可变输入中保留：source/instance/issuer/id/client/revision、metric、raw decimal text/unit、绝对 UTC、原始 offset 秒、可空 IANA zone、时间区间及睡眠阶段、闭日/来源质量、成员与授权代次。没有可靠身份、日期、时区、来源证据或版本时保持待核对，不能补造。各端纯函数产出六列：

|列|含义|
|---|---|
|local|ACCEPT = 候选本地事实可投影；REVIEW = 仅保留证据待核；DENIED = 不允许读取/处理；SKIP = 重放/过期/无记录不生成事实；TOMBSTONE = 仅候选本地删记录证据；没有实际写入。|
|wire|R0 v1 payload 时间/单位/类型/身份形状在此子集内可表达。不代表原 R0 允许该 namespace，缺失来源证明或真实授权时依旧不可发。|
|candidate|在前两列合法，且可信合成授权允许本次交换的前提下，仅标记未来候选资格。|
|production_send|固定 false，无生产路径。|
|normalized|仅纯数值/时间跨度展示证据；保留原值和单位，不替换原始事实，不得用来绕过 REVIEW；无记录、gap、亚毫秒的睡眠时长不生成值。|
|relation|NEW/DISTINCT/REPLAY/ADVANCE/STALE/CONFLICT，用来源、实例、签发者、稳定原ID、成员、指标分域；DENIED 的 relation 永远 REDACTED。完全相同幂等，可靠同client正版本才可以推进；冲突保留待核。|

### 当前三个数据kind

- 体重：十进制 g 除1000精确保原精度，kg 原文本不舍入，允许证据中的真实 offset 且 zone 可空；无 offset 不确定日期待核；真实 zone 必须与 offset 匹配；非整分钟 offset、超 R0 ±14h、亚毫秒 UTC、超四位年份及不可表达 identity/revision 留证据待核。范围仅为保守候选检查，不是临床阈值。
- 睡眠：start/end 半开区间、各自原offset/可空zone；计算整毫秒跨度，不补造亚毫秒值；阶段列表最多256，合法枚举、非重叠、有序、在授权区间内。没有可靠结束日期、来源/版本时待核。实际 SleepRules 的完整业务投影与实际账本复验是下一阶段；这个子集不声称替代 SleepRules。
- 步数：真实闭日必须同一明确 IANA zone，起止当地00:00相邻日期、实际时差可23/25小时；明确0与 null/no_record/gap/来源未证明区分。存在分段但平台合计暂缺，不推断合计，不产生 wire。如源优先级未证明，即使 count 形状可表达也保持 REVIEW。未知类型（如 pulse）保留待核，不进入此三种合同。
- 删除：本候选只演示已知源键和可靠版本的本地墓碑，晚版本冲突；现 R0 不转发删除。真实 HC 的 ID-only 墓碑仍由实际 HcLedger 处理，不套用此 fixture 的可靠版本假设。
- 目前语言端的完整原生存储、跨进程授权、设备/厂商/体脂/运动以及 pulse/BP/temp 等新类型均未接入。未来双向交换需新增相应数据kind/version及授权/冲突协议，各端仍离线独立。

## 可执行证据

只运行在独立 Dot Linux 云工作区；不占用 Windows/D6、模拟器、真实手机。JDK21.0.13.1，Kotlin2.0.21 JVM target17（十个复用jar SHA逐一与 b7f4226 的 verification-metadata.xml 一致），Rust1.101.0 最小工具链官方 init SHA校验。Rust chrono0.4.46/jiff-tzdb1.0.0/tz-rs0.7.3 与冻结 main 相同；autocfg、num-traits 等全部5项最终依赖版本和 checksum 与主线Cargo.lock一致。Rust 使用IANA2026f TZif，Kotlin 使用JDK ZoneRules；向量仅对已测 zone/date 证明两边一致，不宣称所有JDK/设备TZDB版本一致。

```sh
# 先备齐锁定JAR及Cargo缓存（脚本不下载）
export KOTLIN_DEPS=/path/to/verified-jar-directory
export CARGO_TARGET_DIR=/path/to/isolated-target
bash contracts/health-exchange-p1/check.sh
# 原样执行已有R0 oracle
python3 -B p0/verify_mobile_contract.py
```

|阶段|Kotlin|Rust|
|---|---:|---:|
|初始拒绝基线 RED|6/51（45失败）|6/51（45失败）|
|第一轮 GREEN|51/51|51/51|
|增加6条独立审查负控，再运行既有实现|51/57（6失败）|51/57（6失败）|
|修正指标身份、睡眠亚毫秒、矛盾步数、授权代次/指标范围|57/57 exit0|57/57 exit0|
|锁与JAR校验后 check.sh 全量|57/57 exit0|57/57 exit0|

Rust 使用一个测试驱动所有向量，计实际逐案比较而非同数量的Cargo test。未对 Android Gradle 工程或桌面完整 Rust 项目计分。

旧R0 oracle 自冻结main按Git blob SHA分别核对原脚本及4份fixture，前后均通过：IANA2026f、schema、10投影、26非法批、18 raw JSON +5 wire、7序列30尝试。R0文件不入本次提交，不改变原断言。

## 日志摘要 SHA256

|证据|SHA256|
|---|---|
|Kotlin初始RED|5c909e5ea93890dae1de741a02fec6e5a69933dd483b36a935084864232c4af1|
|Rust初始RED|823f4dc69845442e3dacaa41361aac5d9307d4051f40ec3b3dd117f286b82114|
|Kotlin第二轮RED|8b8946a8b079ff2235b0b31edb45c9ade408b17aa7bae74d9a757d9b0da5ff32|
|Rust第二轮RED|b11225becfd90bfa4ded5d6eb3d8ba2d0b6c116ea5dcaa8b0a8d8a8c4d6a370a|
|Kotlin最终|b3d9102da13f5456b02899696e3370cae10102090193ff4742c6fa7dbcea8b18|
|Rust与main传递依赖回锁后最终|9cf1d66c6ad17b7b6b01e663267b0ec460ba152f31b766b839f7b684545e74a9|
|check.sh完整最终|a93bf3034fc7f95f6efd5ce12db5e847e5b4b2c0ecb01932143179e22c260149|
|旧R0 oracle完整|de4a3ec815fcc2cd4502c5452dd8235eb1df31084eb65bcad5a72cd5888b6f1a|

下一门禁：复用而非重写现有 SleepRules/DailyStepRules/原生 SQLCipher/R3 真实授权；独立验证原始身份、时区差异、旧数据迁移、源重放、多成员授权撤销、按指标范围与本地审查 UI；然后新增合法交换 namespace 和版本协议、两端合成接受/回执测试。正式网络、真实数据、原生APK/UI、16KB及厂商/设备路径仍全部未覆盖。本P1只提交隔离合同候选，不合入生产模块。


## 后续独立复审：未授权历史不披露

对原候选提交 `79b163b7027239e86096f1699c0e68dc2b2a0949` 的两端 evaluator 复核发现原先在授权检查之前计算 relation：DENIED 也可能返回 NEW/REPLAY/DISTINCT，甚至不可读取的前史会导致异常。此行为没有实际生产接线，但若以后 UI 消费结果，会泄露前史存在性。

两端均改为先核验合成 grant 的 read、source/instance/issuer、member、epoch/generation、metric；再核验与授权半开窗相符的有效 UTC 起止。睡眠及闭日步数缺少或无法解析区间末端时无法确定授权覆盖，拒绝访问前史；提供了非法末端的其他输入也拒绝。不识别的操作同样在关系计算前拒绝。任一 DENIED 决策固定 `DENIED|false|false|false|-|REDACTED`，绝不读取 previous，也不输出本地内容、规范值或交换资格。只有通过该授权边界后才计算关系；格式可表达性、待核状态等原分类规则仍保留。

新增授权拒绝矩阵覆盖撤权、错误成员/源/实例/签发者/epoch/代次、指标范围不符、超读窗、未知操作、误用手录 namespace、缺失/非法区间末端；各类无/同/不同 previous 结果完全一致，并含一个不可访问前史的独立负控（harness 提供空 previous map，若访问即失败）。原有8个 DENIED 向量由旧 NEW 改为 REDACTED，另新增35个；共92向量，其中43个拒绝向量。

|后续复审门禁|Kotlin|Rust|
|---|---:|---:|
|新增负控、维持旧 evaluator|49/92（43失败）|49/92（43失败）|
|先授权再关系计算、固定拒绝|92/92 exit0|92/92 exit0|

前期86向量第一轮中 Kotlin49/86 暴露 REPLAY/DISTINCT，Rust 新增测试驱动曾发生 BTreeMap 泛型编译错误，修正测试驱动而未改 evaluator 后 Rust 同样49/86 实败；补齐缺失与非法末端再执行以上92向量真RED/GREEN。最终 check.sh 再核验十个锁定jar，Rust严格 offline/locked，旧R0 oracle原样复跑全绿。

|后续证据|SHA256|
|---|---|
|Kotlin RED (92向量)|9203459da637ffd7909b70fea9d9d1d275afddd605c9bd072b23cf92136c3afb|
|Rust RED (92向量)|a4665f8e46ff50b830c5eef1e555fd973cd3071e375273c934bf8533d5fc32a3|
|check.sh 完整最终92/92|453b0f69bfaffc0cc81d2f925a28e42a24ed16087e068ccb053eba65f7c1f40d|
|旧R0 oracle完整|de4a3ec815fcc2cd4502c5452dd8235eb1df31084eb65bcad5a72cd5888b6f1a|

本次只是纯合成候选中的信息边界，真实 owner 在读取上一版本记录之前仍必须先验证成员与授权；此处不证明未来 UI/SQLCipher 查询、真实权限撤销、原生构建或网络时序不泄露信息，不接线生产。
