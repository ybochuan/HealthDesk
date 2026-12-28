# M6 F0 第四批 · D1a 病程/症状事实纯合同

2026-12-29｜独立父 `425d61e001b9b7c838791ff9a72d041f4d0f16e5`（C3，旧候选不动），统一总纲 dbf92bee、普通七域 234b591。**仅 docs/quality 合成候选；不改产品、真实store、UI、原生权限、OD1/网络/生产发送、不建新持久账本、不执行CI/设备/Codex。** 目前无手机端D1a生产仓储；不宣称病程/症状、就诊、报告或复查可同步。

## 精确源码基线

桌面 main `f5d10138c05d48da6768c974a9eb23e71c717dda`（源文件逐blob与3a相同），Android PR20 `2352bd011de9ce7bcd2713e4cd856ca9ee56db54`（5实际Care源和b34逐blob相同，依赖校验XML已重新按2352完整冻结），父C2 fixture 类型 f903。16精确blob见 source-lock。真实 Rust episode.rs 2eabae5 原文 2–253 行（Episode.check、validate、ordinary_export_records、原类型）；sleep.rs a8c7431 Moment原文9–35，lib.rs Result/is_id及完整error_codes。实际 TS episode.ts 9cdba06 原字节运行。实际 Kotlin CareTasks.kt d9ac92a及CareJournal/CareReminders/FollowWorkspace/LeaseArbiter 原字节编译，`NativeMoment.kt` 仅在同module调用现有 CareMoment.checked。原件、Vault、SQLCipher、IPC与OS/MemberGate完全未实例化。

## 已对齐的事实、生命周期、资料边界

- Course 原字段 name, source(self/visit), start/end?（日期型、inclusive）, note；Symptom 原字段 parent/name/date/time/zone/offset/utc/level/note。source=visit 是现有自报来源标签，不等于真实就诊记录、临床诊断或已确认报告。level 仅 unknown/mild/moderate/severe/gone 五个原始类别，unknown不是0，gone不是数字0也不代表经医学判断痊愈。open end=null不造结束日期/病程日数，结束日≤查询日才有已完成天数；同一天1天，不按0；未来记录不计当前 summary（真实native字段能接受未来日期，UI原有保存日期限制，未调用UI）。
- 原生 EpisodeChange action create/correct/voidResult/reinstate；id/op32 hex, expected为本地每记录修订，每条原操作和保存at（不是症状观测utc）独立保留，源/目标版本不混。真实 validate 直接拒重复op为input.invalid；Vault::save_episode 另有 exact-op幂等/异义冲突和事务guard，未在本轮运行。纯fold只读已供合成历史、验证源修订与父闭包，不产生目标CAS、网络回执或新的保存历史。
- 病程父、症状子各自版本；父修改日期不能使任何当前活动子出界，包含同一自然日的边界。子不能重新指定parent或替换类型；父作废使其所有子从普通导出/摘要隐藏，但子自身原revision和历史/void状态不被删除或改变。父失活时不能新增、修订、作废、恢复子；父恢复后原合法子可见。先作废子后可缩短父范围，但不能恢复仍位于新范围外的子，扩展父范围后才能恢复。实际 source prefix append语义由native保存保证，单独整链validate不是原生事务证明。
- TS cases 包含授权档案的父子历史；本候选在当前合成scope内保留原事件，并将 ordinaryCases 过滤父/子失活。错成员/账户/捕获旧epoch/锁定、混入他人记录、未证关系整个投影拒绝，不返回正文、摘要或部分记录；重新授权可读取自身历史却不复活旧lease。C2 fixture Subject/Lease复用仅为合成负控类型，不是真实权威。
- Episode 结构本身 deny_unknown_fields，未增加外链字段。实际 encounter.rs 4d2d597 认可 episode/symptom/report/plan:id 并查同成员当前有效关系，follow.rs f88443b 使用 measurement 或已确认报告行的具体版本；本轮只静态锁这两源，不运行它们的关系判定。测试隔离的 unverifiedClaims 一律返回NATIVE_REFERENCE_REQUIRED且不投影；这不是拟议wire字段/新OD1。不得因 source visit、报告ID、就诊名称或症状标签伪造临床证据，关系与原件/复查完成须D0/D1b实际闭包后再验。

## P0 新发现，禁止以当前native“接受”直接开放同步

1. Course::check 当前有效日期检查 `chrono::NaiveDate::to_string()==raw`，实测接受 `0000-01-01` 与 `-0001-01-01`；共同规范采用正四位ASCII Gregorian年份，手机候选明确不投影这些输入。未知日期不修正、不臆造UTC。
2. 真实 sleep::Moment 只核非空zone长度/控制字符和 offsets 算术。真实 Rust症状接受 zone=local、IANA规则与offset不一致、DST gap的算术一致实例；实际 Android CareMoment.checked 拒这些。反向手机合法zone=null（当前Kotlin观察通过）不能直接投桌面非空zone字段；状态 TIME_REVIEW 只是无正文的候选判定，未来须真源权威与可核授权窗才可能留待审，绝不能补造IANA或按当前系统timezone改事实。此前F0的已有Moment行为不按新增验收累计。
3. 实际 Rust episode 的 RFC3339解析接受空格代T、`...00.0000000000Z` 和 **`...00.0000000001Z`**（10位小数秒非零值在chrono纳秒精度外被截断到0，现有timestamp_subsec_nanos检查遂通过），但当前实际Android Instant.parse/CareMoment拒绝它们；同毫秒内实测非零`.001Z`原生拒。手机共同子集限定ASCII正年、原UTC T/分钟秒00、Z及0–9位全零小数（无substring取整、四舍五入或自造时刻）；精度为原分钟证据，不将原文当作更细的实测秒级数据。源不合格/范围不可核，不继续进入有效投影；实际原始 source evidence/隔离策略另见统一门禁。
4. **真实等瞬时排序差异**：同日同绝对时刻，synthetic ID2的 `...05:30:00Z`、ID3的 `...05:30:00.000Z`，实际普通Rust导出按UTC原字面排序3,2，TS cases按 Date.parse 的实际瞬时后ID排序2,3。本候选Kotlin按真实瞬时后稳定源ID排序，与TS一致，同时保留两个原UTC字符串和两个事实，不去重或改原样本。正式接宿主前把排序口径与底层数据版本统一审明（不得偷改原UTC）。实际DST fold 01:30 两个offset进入不同绝对时刻、原time/day/offset都保留，按瞬时顺序可追溯。此轮未改桌面。

## 本轮实证（新分母）

| 入口 | 实际结果 |
|---|---|
| Rust 1.101.0 offline locked 实际 episode源切片 | **92/92**：56字段（包含上述刻意观察原native接受但共同候选拒的差异；zone=null不能构造Rust String，记录不兼容而非serde实际解码），20普通导出阶段、15历史负控、1等瞬时原字面排序观察。native stdout SHA256 `d225a872a42d0e5fcde7bc1ea98d2cfb3a6b6c07b6fec14458d153d1c7c70323`。 |
| 真实 TS episode.ts Node24.24.0 | **31/31**：20完整head/history+ordinary可见及summary阶段；11 等瞬时、fold、原类别、病程日数、未来与档案/状态观察。实际TS不代替native validator。 |
| Kotlin2.0.21 | 固定拒绝 RED exit1、132断言中60失败（stderr SHA256 `f225020bfa13a5c0ad70c94830e8eeda94bd0ca18613be9168f06b4e0af79dce`），GREEN exit0 **132/132**。其中 **118为本轮D1a候选**（56字段+20阶段+42权限/关系/父子历史/原版本/排序/日期语义），另14是实际既有CareMoment重验观察，与旧F0分母不累加。 |
| 共同投影 | 20阶段 TS/Kotlin全源操作/at、版本/原行/父子可见、病程日数与摘要 byte-for-byte 对账相同拷贝签名 SHA256 `792fada92347dc9834b851661ed822c11a651c436e16f724ea1e7d61fedf4a69`；原始等瞬时排序的native差异另保存。 |

`bash check.sh <desktop-f5-root> <android-2352-root> [candidate-reg-root] [parent-F0-test-dir]`；沿用 M6_RUST_BIN/M6_RUST_VENDOR/M6_KOTLIN_DEPS。16源blob（包括正式候选2352完整新verification metadata）、4父manifest、47crate闭包/39 Cargo.lock、10 Kotlin/JUnit jar SHA再次匹配最新metadata；临时独立编译原源切片、原TS、真实CareMoment、固定 RED 与全部GREEN证据字节回读。没有真实OS/native/DB/备份/权限或UI。

## 下一阶段硬门禁

先M567正式合并及阶段F1批准再接真实本机CareStore/MemberGate/SQLCipher。D1a无关系的普通病程/症状本地功能复用原生域/授权事务，真实A/B/A、撤权、补正与同库版本回执、故障/重启/非空备份恢复、新旧版本拒写分别验；不另建账本，不把source seq当target CAS。D1b真实就诊/报告/复查原件、有效版本、关联闭包须各自本地权威通过后才允许明确授权方向与D路线OD1；本轮不启用。父作废不等于删子事实，时间差异和等瞬时排序必须先明确定义，再逐类开放；原文永不静默更改、未知值不编造成0。
 
**当前仅D1a纯合成与源oracle证据；真实手机域/跨端/原生关系/医嘱/诊断/通知均未实施或验收。**
