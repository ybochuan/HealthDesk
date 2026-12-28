# M5 原生事实 → 统一数据与同步合同承接边界（合成对照）

本目录只做跨模块兼容性测试。父候选 `10150133290f2c69fe38ac3abed83a0539ee2b26` 已有 P1/P1b 与六类 P2 测试合同，原实现/fixture 不变。M5 源事实冻结 `caf9db2fbd6cb42bbdd024fd7a339b3506f54e7a`，真实 API36 16KB SQLCipher+新增 Android19/19 见 `af7856560ec042333b2ff927b57d9047380e72b2`。统一源冻结 `7a7bc09a9b31ee5997414bc3c2fae41c40139647`，P1b 原冻结 `3b4adc15fed07dd37d2d808bb8789d773df4b9bd`。没有导入或复制生产存储、Reader、权限、SDK 或发送代码，没有变更默认构建或 main。

## 实际承接矩阵

|源数据 / 状态|现有 M5 已证视图|统一源 `7a7bc09`|P1 / P2 / 交换|下一门禁|
|---|---|---|---|---|
|weight|已接纳 head 的 SDK 原 origin/record/client/version、十进制平台克、UTC/已知 offset、IANA 为空。|Point.zone:String；Permit.decimalPoint 强制已知 IANA 并与偏移相符。真实 SDK offset-only 当前 **不能忠实表示成该 Point**。|P1 合成权威 grant 下，确证 reliable revision、范围、shape 的 offset-only 可得到 synthetic ACCEPT；真实 android.hc.v1 不符合 candidate.hc 测试 grant，生产发送固定 false。P1 另有 >0、≤1000kg、±14h 偏移、ID 长度与可靠版本等准入；M5本地事实与交换资格不同。|未知 IANA 用独立 raw-evidence/可空字段保留；不能凭 +08:00 选择 Asia/Shanghai、不能伪造缩短源ID/版本。明确哪些业务投影可采用 offset-only，同步单开 source namespace/授权/双端版本。|
|sleep|只读返回已接纳起止绝对时刻及原 offset（可能有空），**没有开放阶段原文**。|SleepInterval 的归一化要求两端已知 IANA；当前真实HC视图不满足。即使未来支持 offset-only，也必须区分 "stage absent" 和 "当前视图刻意不披露 stages"。|P1b 原规则支持 offset-only 原始记录形状；本次不把展示端点改写成无阶段的完整交换记录。|按照同一成员/游标/原 revision 在原加密账本读取完整获准事实；保留原 stages、未知 stage、wake-date 与 reviewed reason，再验证规范、授权和 UI。|
|daily_steps|NoRecord（授权窗口内既无 aggregate 也无可见原区间）、AggregateGap（有区间无 aggregate）、SourcesIncomplete（官方 aggregate 缺来源证明）、NeedsReview。没有值步数类别。|DailyStepRules 对官方缺完整来源、排序/贡献区证明的 0/正数/缺失均 REVIEW；统一源不生成 DayTotal。|P1 的 literal zero 只有已证明来源完整、确证闭日和可靠 revision 才有测试资格。当前 SDK 不具备。|独立冷 AVD 的官方 SDK aggregate gap=2 仍 RED；不以 raw segments 相加、不补0、不擅自构造来源优先级、版本或时区。|
|删除 / 历史|源独立 SDK 删除墓碑为 type-scoped record ID，未知 ID 的迟到也拦；已移出窗或已删除的当前查询均可 NotCurrent，原 event 保留。|Reader 的 Delete 要当前权限、已有 head 和可比 version，原生 SDK ID-only 删除无法如实满足。|P1 本地合同要求可靠 revision 且 ADVANCE；NotCurrent/无记录不构成 tombstone。R0 v1 仍不支持 delete。|保留SDK原始删除事件语义，独立授权和同步删除合同；只从真实 durable tombstone 发明确定义的事件，不用显示缺失推删除或伪造版本。|
|BP/SpO2/bodyfat/temp/pulse/glucose|05e M5 真实 SDK 未接这六类。|bodyfat/pulse 有部分统一源合成形状；不能认为 SDK M5 已接。|P2 两个真实 evaluator 对这六类的正例均仅为自身合成 grant 的 ACCEPT；M5真实 namespace 被 DENIED，不披露、不留存；缺 source_proof 不能 ACCEPT。|每个真实适配器独立证明数据组、来源、方法、原单位/时间、授权及本地加密持久与恢复，逐类接线。|

## 承接方案（不另起底座）

1. `HcLedger` 仍是 M5 原始和有效事实的一份持久账本；`HcPlatform.readFreshWithFact` 是同轮前台 refresh 结束后的单项只读摘要，不把这条摘要送进 unified Reader 再写一份数据库。需要跨类型本地展示、候选计算时先用这一原位查询；禁止在锁后缓存，显示亦需同一 MemberGate 生命周期/撤销。
2. `HcPlatform` / `HcFactFence` 负责真实短租约和 OS 权限探测，`currentSdkHead` 固定同源/成员/游标、head+seen+event+revision+anchor+墓碑。未来接入统一 `Binding/Reader/Owner` 的真实 verifier 必须从实际授权的源句柄及安装身份证明 account/member/owner/instance/generation，不能用 provider 响应或 P1/P2 的测试 grant 自证。统一 Reader 当前只有 synthetic BoundPort + synthetic/disabled Owner；本次没有构造伪生产 storage 或把 M5 视图变成授权。
3. 可优先新增统一源 **时间证据语义** 的独立候选：IANA verified / offset-only / unknown 分离，原始证据与规范投影区分；对真实 SDK 缺 zone 不能强塞已知 zone，对原始医疗/运动不合法时刻仍待核，不整体放宽手录、运动轨迹、日步数和其他已有规则。完整睡眠/删除事件另列事项；没有持久 UI/交换消费前不引入大而全 mapper。
4. P1/P2 的 synthetic ACCEPT 与 R0 解析从来不授权真实发送。R0 v1 / M4 / R3 / WeightOutbox 仍按冻结原合同；手机与桌面保有独立数据库/业务。后续增量和双端接收与冲突协调需要新源许可、binding/receipt、原子幂等和实际两端同版验收，不改通现有手录通道。

## 验证及复现

`CurrentFactHandoffTest.kt` 直接编译冻结真实 `HcCurrentFact/HcFactFence/HcSdkEvidence/LeaseArbiter/SleepRules/DailyStepRules/Scope`、统一源全部13个真实 Kotlin 文件（包括 Reader/Binding/Source）、P1 及 P2a/P2b evaluator。只抽取原 MemberGate.ExperimentLease、HcKind、HcCurrentSdkHead 的声明作为编译壳。测试中明确使用合成 SDK 元数据，不调用真实 SDK，正例 P1 绑定仅用于测试，对实际 namespace 的独立拒绝和撤权检查一并执行；没有复制或修改任何生产规则。另运行 M5 原 `current_sdk_sql_probe.py` 12条，直接抽取真实 HcLedger 的 SQL 与 DDL。

- Kotlin/JVM **11/11**（P1 offset-only 正例、真实源拒绝、局部与交换约束差、版本关系、删除负例、统一源 IANA 两项差异、步数状态、真实 LeaseArbiter 撤权、P2a/P2b 六种类型）。
- 原位查询 SQLite **12/12**（来源范围、SDK tombstone、游标/版本、review、已接纳旧事实和历史隐藏）。不是重新执行 Android SQLCipher，此轮不覆盖已验证的 `af78565` 原生结果。
- 全组合在隔离 Dot Linux 使用 JDK21.0.13.1、Kotlin2.0.21、与历史工具一致的 SHA 锁定测试 jar，确实 exit0、无失败；日志 SHA-256 `a2ce420a22faef4f678373fda9b6bbb7fbfc8fe14024de2c171bde2e0b303a4e`。没有添加生产依赖，无设备权限、ADB、Windows、日用版、真实发送或网络测试。

`frozen-sources.tsv` 四列为 commit、Git blob、仓库路径、临时导出相对路径；每个导出用 `git show "$commit:$path"` 精确 bytes 后按 Git blob hash 校验。所有三组分支源文件独立导出，不合并分支，不复制进产品。示例从已获取上述三冻结提交的授权仓库根执行（不要将私有代码导出到外部服务）：

```bash
D=contracts/health-exchange-p1/native-handoff
T=$(mktemp -d)
while IFS=$'\t' read -r commit blob path target; do
  mkdir -p "$(dirname "$T/$target")"
  git show "$commit:$path" > "$T/$target"
done < "$D/frozen-sources.tsv"
python "$D/check.py" --frozen-root "$T" --deps /path/to/locked-jars
```

`jars.sha256` 均为既有冻结项目或历史候选固定，包含 Android JSON JVM-only 和统一源既有 Jackson 2.16.1；脚本执行时离线、只临时编译，不下载，不启动 Android 环境。本文的结论是规约承接已有明确缺口/下一验收门槛，而非 M5 已完成同步或 P2 六类已启用。
