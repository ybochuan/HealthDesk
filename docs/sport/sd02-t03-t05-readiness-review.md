# SD02 T03–T05 · 来源、事务回执和旧消费端接线审查（只读准备）

**本轮不实施新运动业务。** 依据设计 `d7236fb053034a65c6bc917b3c53c19ba5bff9f7` 与当前 T01 代码 `2518352212ec5e0c0941e72a15eb86c5c0161a16`。T01 只完成旧手录/TCX 事务内核抽取以及云端 SQLite/SQLCipher 探针，真实 Accounts/Vault Windows 门禁尚待该负责者实跑；T02 当前 member/ticket 原生预览与 FIT 夹具实证由另外专项负责。本文件和声明性 `:memory:` 负控不打开成员库、不增加 schema、+3200 marker、IPC、设备读取或日用版，不将旧 Windows RB18 算为 T01 或 T03–05 成绩。

## 1. 实际结构断点及最小后继

|实际文件和位置（2518352）|事实 / 问题|后继最少改动，放行前验证|
|---|---|---|
| `p1/core/src/sport/parsers/fit.rs:4–27,119+,263–301` | 实际 Session 仅 span(start/end UTC ms,timer)、optional distance_cm、laps span、samples(at_ms,HeartRate/Cadence/Power,optional u16)。序列原始空值写 '-'；canonical 中 Z Z 不是设备提供 IANA 证据。无运动步数、设备稳定记录 ID、GPS；serial 丢弃。 | 沿用解析与 canonical；native 元数据原 bytes SHA、版本、已证明 locator 另生成。用户明确 ConfirmedUtc 后才投影。不得把设备名、serial、canonical 内容 hash 或 preview ticket 冒充 source record ID。 |
| `sport/candidate.rs:15–29,110–147,170–193` | scratch 使用合成 partition、固定 `LOCATOR="fit:0"`、source_id=domain+partition+原 fileSHA+locator；Receipt含 ticket_hash，request_digest 列举首次 sportImport/new/confirmed-utc；实际 reconcile(op) 不要求 digest，仅在 scratch guard 下读原 receipt。 | 真实 owner 推导稳定来源分区及版本化身份，独立事实摘要/原解析版本；首次票据只做瞬时权限证据。正式 reconcile(op,digest) 与会话验证分开，必须覆盖后续 Undo 及错误 intent。不能搬旧 CandidateDb/Gate。 |
| `activity.rs:14–70,75–166,176–239` | 旧 Activity 是分钟 Moment+公里十进制、steps 字符串、midnights **offset 列表**；ActivityEvent仅 `edit,at,tcx?` 严格 serde；validate 核全局 Activity operation、目标 revision、有效行重叠；append_checked 本身只 validate 给定 vector，再追加 first_new 后的行，旧两 caller 保证 vector 来自同 tx 当前完整 prefix。 | T03 原事件字节不变；下一步私有版本化 SourceRef/typed action，必须证明原事实和准确投影，TCX 与 sport 引用互斥。T04 禁止盲调 append_checked 传旧/外部 prefix 或错误 first_new；同成员 IMMEDIATE 内生成并读当前真实 prefix/事件seq，统一回放后一次提交。 |
| `activity.rs:220–238,241–267` 与 `activity/tcx.rs:153–327,329–345` | 旧手录仅先拒绝 action.starts_with("tcx")，之后依旧 validator state；TCX select 原 event operation、Undo 原 batch reason，当前 TCX 入口可对有效 row attach；各公开入口仍各开 IMMEDIATE。 | 若将来 validator 接纳 sport 动作，必须同时对 legacy manual 入口显式限四个旧动作，sport action 未有原 native ref 一律拒绝；对首批含 sport 主源记录的旧 modify/attach/select/undo 明确封闭未验证动作。禁止在 sport 外层事务调用 save_activity 或 change_tcx；只用审计过的 tx helper。旧无 sport 引用的手录/TCX 精确行为和两重 TCX 去重不改。 |
| `docs/sport/candidate.sql` 与 `sport/candidate.rs:196–249` | scratch DDL 的 sport_head 强制 primary_source_id NOT NULL；FK 只关联 source/link/seq 存在，不能证明 link active/seq关联选中来源。check_overlap 只 JOIN scratch sport_activity_head，不看旧手录/TCX。stored_receipt JOIN batch.commit_operation_id=op，不能读同批另一个 Undo/Select。 | T03–05 必须有原语义完整 proof；首批限新建 sport-primary + 独立 Undo，附加/主选跨源延后，先不创建新表/改DDL。后续同成员唯一 tx 写事实、真实事件、派生索引、各操作 immutable receipt，授权/失败整体回滚。 |
| `activity.rs:271–335`、`ordinary_export/temporal.rs:7–17`、`ordinary_export/contract.rs:75` | 当前导出 fold 的 primary 是已选 event。source_imported=primary.tcx.is_some()，temporal 固定输出 TCX/Manual。未知新动作若 validator 放行后落到默认 fold 分支，会错误改 primary/active；当前 validate 仍拒新形状。 | T06 前明确 typed effective primary（manual/TCX/FIT等已批准值）及每个合法动作；读取经过 native fact proof 的真实快照，不给旧 consumer 未知 sport event；普通导出仍只有效摘要，链接按 activityId/revision，不导出原文件名、路径、轨迹、series 或凭证。 |
| `p4_weather/history/store/journal.rs:22–46,63–121,434–442` | W12 Change 枚举只知旧动作；context_revision 给 edit.expected+1、row.start.date。TcxAttach 不改当前日却增加 revision，Undo 无 row移除 current，旧 link 不重绑。day/rev 方有当前 live Target。 | 不简化为“row存在即改日/primary”。sportImport 新建 start day；首批 Undo 无 row 移除 current，若将来 attach/select/Undo有row 按有效主选转换。历史天气链接保持原 revision/day，stale 不重绑，不触发天气新读/授权。未审动作继续 fail-closed。 |
| `lib.rs:419–428,560,606`、`activity.rs:176–198` | 旧恢复先严格 schema，活动 copy 按 seq 顺序反序列化/重新 INSERT 事件，不显式复制物理 SQLite seq。现有 copy 比活动事件数组，W12 链接逻辑键为 id/revision/day。 | T07 前不启 marker。未来 receipt 优先绑定不可变逻辑活动ID/operation/revision与规范事件 hash；本地 seq 仅是重建并验证的索引。若决定把 seq 写进 immutable receipt，须另证恢复保留物理 seq，绝不可为恢复重写历史 receipt。 |
| `web/src/activity.ts:4–53`、`tcx.ts:116–131`、`TcxPreview.vue:53,60,123,150` | 旧 TCX 是 renderer 计算 SHA/解析行传 native，由旧 Rust重新核合法行但非 native 原文件选择证明；TS union只知旧 action，未知新 action 有 row 将被当 primary。 | 不复用 legacy TCX 作为新运动权威；未来 native picker/bytes proof 自己验授权及摘要。未完成的 UI/IPC 不能收到新 event、也不能凭 renderer labels/时刻重建事实。保留旧 read generation。 |
| `web/src/activity.ts:59–97`、`activity-overview.ts:48–60`、`ordinary_export/temporal.rs:11` | 运动时长按冻结午夜拆分，运动距离/steps计活动开始日，导出明确 Exercise steps。 | FIT有限 decoder 无 steps；首批 row.steps=''（缺测），不可从 cadence/RR/时间生成运动步数，更不可合入 M5 HC 全天步数或把缺测补成0。 |

### 不可混淆的源身份与时钟

- 建议冻结独立的身份派生版本，如 source_id_v1 = Hash(domain + length-framed(originPartition, sourceKind, rawFileSHA256, stableLocator))。具体编码需审定，不是本轮代码；partition 必须来自 native 原账户/成员而非 caller，活动 ID 是另一标识。相同原 partition+file bytes+locator 视同一来源，再导入不凭新的随机 ID 添加；不同成员保留独立来源；不同字节即便同 content hash 也只能待核，不能自动合并。旧 TCX 的两套旧键（hash,index 与 device,id,sport,laps）原样冻结，不推广其 heuristic 到 FIT。解析版本与规范内容 hash 独立留存；同一身份重解析差异应走受控 revision/审核，不用 parser 版本变化创造另一个活动；身份规则迁移也需专项，不默默改变 key。
- 区分 **origin provenance** 与当前本地成员 scope：恢复/复制后当前授权只能由新 owner 提供，原 source_id/origin/hash/receipt 不因 new member 改写；未来以获准的新 scope→已验证恢复来源映射识别重导。新本地 member ID 不能自动使旧 origin scope 授权生效。
- 首批仅 ConfirmedUtc。实际 `Projection` start_minute=floor(start_ms/60000)、end_minute=start+round_half_up(elapsed/60000) 至少1、distance 按 cm 半入到米后表示三位 km、midnight_minutes 为绝对 UTC 分钟切点。旧 Activity.midnights 所需的是每个 midnight 的原 offset i32，不可 cast/复制切点！明确 UTC 时应逐切点验等价的 offset=0 和原 Moment date/time（兼容显示 zone=明确 UTC）；`sleep::Moment.minute()` 旧实现只检查 zone 非空、offset ±840 等，不能替代新 source 时间证据。强规则不扩大旧 Moment 通用语义。展示行只能承接 kind=cycle、intensity=unknown、distance缺测空、steps缺测空、note空；原生毫秒/timer/原单位/laps/样本留独立事实，不能借一分钟展示改写原始时刻或虚构运动步数。
- 所有活跃活动使用旧分钟半开重叠校验；运动-运动还应核原 UTC 毫秒；若旧分钟投影相交而实际毫秒不相交，保持待核/拒绝，不挪时刻、不按数值合并。旧手录/TCX 原语义不变。

## 2. T03 → T04 → T05 可执行新增验收清单（仅计划，真实测试尚未实施）

### T03：原 ActivityEvent 版本与真实事实 proof

沿用 `sport/real_boundary_tests.rs::rb06_old_activity_replay_rejects_unregistered_sport_event_without_schema_writes` 及 `activity/transaction_tests.rs::t01_actual_member_owns_rollback_and_commit` 的真实旧边界和素材，不重跑前序授权或 FIT parser 专项替代此项。待 T01 放行后仅在专用 candidate in-memory/scratch 或真实旧 layout 回滚事务内：

|用例|预期|
|---|---|
|原完整手录＋TCX attach/select/undo JSON序列与既有 golden|逐字节/有效行/活动revision相同，不引入可空 sport 字段到原 payload；旧 strict serde 不读新格式。|
|候选新 typed event 有完整 immutable ref：来源ID/来源revision/原 fileSHA/规范 fact hash/投影版本/日期证据与当前 owner核验；同时提供TCX、缺ref、空/错误rev或ID、未审action、篡改原或投影时间/单位/row|唯一合法组合可通过隔离 proof；其它拒绝，不让 old manual entry 构造 sportImport、也不在旧layout提交。|
|事实/refs一致但 chunk 断号、点数/字节/范围/时序/摘要、lap ordinal/边界、未知 metric 或剔掉零/缺测字段|引用 proof fail-closed，绝不能空 lookup 或仅验证 DDL/FK通过；旧 CandidateDb.detail_facts 正负控复用为原材料，追加真实 event/同scope证据。|
|未批准的 attach/select、对新含sport source的 legacy correct/void/reinstate/TCX attach/select、原已作废/undo target|明确拒绝且不污染旧 row/history/primary/date；首批仅批准的“新建 sport-primary + 明确 undo”可进入后继计划。|

### T04：单成员 IMMEDIATE、全旧历史重叠/操作冲突及原子回滚

- 实际 `Accounts::capture_member` / MemberAuthority + T01 tx-level 内核，只在同成员连接内重读当前完整 legacy activity history 并核原 scope 与 source index。**禁止直接把不可信或过时 events/first_new 交给 append_checked**；辅助内部 prefix 对应本事务实际列出的完整已验列表，错误 prefix 长度/截断/旧快照反例必须失败。生成真正 ActivityEvent 的 logical operation/revision 及 immutable fact reference，整批验证后插入所有域，检查派生索引/receipt关系；唯一外层 commit。此处不是账户+成员两个库的提交，也不调用旧自行开 tx 入口。
- 旧 manual/TCX 有效行重叠、sport的毫秒/投影重叠、边界相邻不重叠、跨日切点和缺测/零分离，重复 file+locator 不生新记录；其他 member 同文件独立不泄露 peer。重用 `rb04_same_member_two_native_connections_serialize_revision_and_overlap`，加第二连接预览后 stale activity revision、manual operation 与 sport operation 相同全局冲突、源身份并发重放；不能只看 scratch sport_activity_head。旧 TCX global expected=events.len 与单活动 edit.expected 的语义不同，新 scope冻结明确 target expectedRevision；新建0，selected existing 按当前真实 replay 校验，源revision与活动revision不混。
- 重用 `failure_rolls_back_every_domain_and_reconcile_is_read_only` 的故障材料：在事实/refs/派生索引/最终独立receipt任何一步注入失败，断言原 marker/raw旧活动/所有已写域/事件数与 seq 全部恢复，无提交或ACK、无新 primary/天气链接、无部分记录。未批准迁移时期只做隔离 scratch 或真实旧 layout **显式 rollback**，验证不写生产旧 schema。两个真实连接不是实际双进程。

### T05：请求幂等、最后撤权和独立不可改写 receipt

- 后继要求 durable intent/receipt 以冻结版本、action、native已验证 origin/current scope、稳定 operationId、target、expected activity revision、sourceId/sourceRevision/raw file hash/canonical fact hash、原投影规则版本和日界证据共同绑定；request_digest、receipt digest 分开。票据/短 token/变动 epoch 只证明当次权限，不拿 ticket_hash 当跨会话 durable operation key。当前 candidate request_digest 包括 ticket_hash，是 scratch 首次导入限定，不能直接套成真实跨日/新会话恢复规则。每个 action（Import/Undo，将来Attach/Select）有独立 receipt，包含实际逻辑结果 ID/最终活动revision/源版本/不可变摘要。不能更新首次 receipt_sha256/receipt 来表示新的主选或撤销；批次状态/derived head 不是回执。统一操作 ID 与真实旧事件历史交叉验证；逻辑结果与物理 seq 重建规则仍需恢复门禁。
- 精确 reconcile 根据当前合法 member、原 operationId **及 canonicalRequestDigest** 查询；先授权再查历史/键/是否存在，错scope永不返回存在性。原 op 同 digest 返回原字节（即使活动现在已撤销），原 op 异 digest冲突，未知 op 与确认“未写”的含义分离，未知状态不自动重发。无已验证 fact/receipt/head 链的一致性就 fail-closed，不靠 current head/统计推测历史成功；当前 candidate reconcile 只给 op 且 stored_receipt 只认首次导入，尚非上述合同。
- `accounts.rs:335–365` native current/signed 的两个 idle 时钟取最早；capture_member 仅当前真实已开 member，包含 account/actor/member/epoch/token/OperationGuard；revalidate_member 先验当前，再原 guard，再全部身份匹配。 `access_context.rs:7–44` 用真实 barrier、weak lease 与不延长 deadline；不依赖 UI 异步 boolean，禁旧 token revive。正确顺序：成员事务前 revalidate → 内部原 guard → write/replay/proof → **最终 commit 前**原 guard → commit → 事务释放后 revalidate/current+guard → 仅有效成员交付。旧票锁定、切 A/B/A、OS barrier 在线程切换均失效。不能持 Accounts 与 mutable Vault 同时借用、不能独立账户库先写 receipt。
- 复用 scratch `actual_guard_revokes_before_atomic_commit_and_after_commit_reconciles` / `actual_guard_revokes_during_exact_replay_before_receipt_delivery` 定向 fault hooks、真实 RB01–03/RB08 的权限场景，在正确的成员 tx 边界做真实 one-shot。前置撤权：所有域零写；已成功 commit 后撤权：保存已提交不可变状态但拒交付，新的合法本地会话可只读 exact reconcile；模拟丢ACK与真正 I/O commit unknown分离。若 commit 返回不明，冻结盲重试，核对同一 durable intent 后才可决定；不能把前/后撤权负控冒充实际断电、磁盘故障或多进程验证。

## 3. 本轮真正新增实证：冻结声明性 DDL 的5个边界反例（不是 T03/T04/T05 业务通过）

邻接 `sd02_t03_t05_declaration_gaps.py` 只使用冻结 `schema_test.make()` 的 Python sqlite3 `:memory:`；完整校验 candidate.sql、legacy-contract.json、schema_test.py 和 candidate.rs 四个 Git blob，并直接从**真实冻结** stored_receipt 抽取查询语句，不重新实现 Rust receipt validator。无真实成员根/新schema/migration/marker。

1. 同 canonical 内容 hash 不同 raw file hash 可有不同 source；同 bytes 在不同 synthetic partition独立；相同 raw身份/locator/revision不允许凭假新 ID 复制。声明不证明原 owner。
2. 退休 link 的 head 和另一不匹配 event seq 的 head 都能通过 DDL/FK，需真正事件/事实/replay验证；FK 严格表形不是业务 proof。
3. attach link 无 head 仍合法，NULL sport primary 被声明拒绝，说明现头只能用于“sport为主”的子集，不可为了 manual 为主伪造 sport primary。
4. 给同批追加独立 Undo receipt 后，冻结 import-only SELECT 查不到后续 op（原 row仍存在）；旧import receipt原样，故新动作必须有独立 exact receipt 读取。
5. DDL 允许覆盖 receipt blob，总 FK仍通过，现 scratch首次import读取的 hash 校验能发现不符；新动作必须继续不可改写和独立 digest 验证，不能假设表结构天然不可变。

云端实跑声明性负控 **5/5**（意味着缺口按预期被明确观察到，不表示缺口已修）；原 schema_test **4/4** 回归，全部退出0。复现：
```bash
python3 -B docs/sport/sd02_t03_t05_declaration_gaps.py -v
python3 -B docs/sport/schema_test.py -v
```
原 schema_test 的版本矩阵及内存回滚均是既有测试，未触实际布局。未重跑 Rust、旧 Windows RB、FIT fixture 或真实账户/天气/业务接线；本轮只读审查与合成负控不能替代 T01 门禁或 T03–05 的真实 native RED first。此后仍先 T01 exact 通过才放 T02，T03 proof+scratch 及审批后实际持久业务分阶段开展，T06 消费端、T07 marker/旧EXE/恢复、T08 UI 各自独立。
