# SD02 T03-B 正式持久引用：设计冻结与验收清单（2026-12-30）

状态：**只读源码审查、设计候选；本阶段未实施、未执行新测试。** 基线 `f9f3ae54ff6a4179dc26647ffddcd2ba2e044e67`（tree `0046be1b45e9d9a7b9b00ceebee2649e9690ae26`）。T03-A 已有 Windows 原生 4/4、联合 43/43、默认681条注册中运动候选0、旧域5/5，marker/schema 检查通过；这些不是正式新布局、合法提交、旧发行 EXE 或跨端同步证明。原始证据见同树 `sd02-t03a-native-ref-rollback-windows-evidence-20261230.md`。T03-A 唯一非法旧事件 INSERT 只是合成显式 rollback 负控；不将其计为合法持久写。

## 1. 冻结证据与架构决策

| 源码/基线 | 实际约束 |
|---|---|
| f9f `p1/core/src/activity.rs` blob e5d6f2e92558bd966fe732fddb266eda121cdd99 | ActivityEvent deny_unknown_fields；edit/at/tcx?；validate 统一 operation、expected revision、TCX、有效分钟半开区间；list 严格解码后回放；manual_in_tx/append_checked 已存在，外层负责唯一 IMMEDIATE。 |
| f9f `p1/core/src/accounts_sport.rs` blob 8dbb66efdca06c36ed2ff41f21c8559af963d6e8 | T02 原生 preview、source/file/fact/projection digest、真实 member authority、固定 deadline 与比较票；T03-A StagedSportRef 源 revision=1 暂定；proof 与 RejectLegacyPayload 两模式无 Commit；legacy_tcx_present 仅 test-only 参数，不是持久互斥证明。 |
| f9f `p1/core/src/lib.rs` blob ee1b7eb5f8f7e017c82eb53f2fbf17d2b36b7070 | profile_schema 先检查 archive/header/version/layout，已存在成员/药柜/ingest schema gate；copy_verified 按已知 schema 重建，拒任意 trigger/view。现有公开 schema/marker 不认识 sport。 |
| f9f `docs/sport/candidate.sql` blob 37a1eae4520765792addf5f2c0b2b55008115479 | 声明草案八表，source/session/stream/interval、batch、link/head、operation；primary_source_id NOT NULL 不能表示 manual/TCX 主源，batch 初次 receipt 与后续操作分开；不可直接运行或宣称正式 DDL。 |
| f9f `ordinary_export/temporal.rs` 879fd914dc75c23f2d9cba68630917c8a4d502a3、`p4_weather/history/store/journal.rs` 3de02dacc0fbefead5d77b5be08c93d37c5936a8 | source_imported bool 当前活动仅 TCX/手录；W12 Change enum 及归日折叠仅现有行为。新活动读路径不能把 FIT 显示为 TCX 或让 W12 未知 action 漏验。 |
| SD02-B `b89ca718ef402336227b33be1c9867e529aa1e1b` `docs/sport/sd02-b-weather-family.md` 38d550e0499c3a77f342e07901366aaa10f03b5b；`family_backup.rs` 5c1eed5046309cba6c3dc0c916c58bc0b4a713cd | Linux 90/90（含新增7）及独立 W12 容量1/1、旧核心6/6；0x53443241 是库测试/合成根哨兵，不是正式 +3200。scope_v2 Full/HealthOnly、固定 manifest、逐 member 恢复、W12关闭、暂存/发布退出和旧核心负控有参考价值，但与 f9f 的 activity/lib/family 路径并非同树；不能移植证据或将本地 partition remap 当原始 receipt 重签。Windows该树未验。 |
| H9 `d57d5cc57a4ee068a742c7eabaf890de77db2fb7` `p1/core/src/r3_delivery.rs` 03d600e730a2180958ea2794adf79793c65f5ccb；`ingest_ledger.rs` 7337fae992124bb523986a62471812381335027a | R3 check_batch 仅 weight、sleep_session、daily_steps，g.capture、grant、namespace/instance、UTC窗口有限；confirm 消耗 exact ticket，在同 IMMEDIATE 成功后才回应；R2 append-only receipt/fact/head，已有+400/+800/+1600标记组合。Linux H9单一手录体重场景实证不是 sport 接收协议，也不是 Windows/双机真实网络。 |

选择 **现有活动单一 replay + native immutable fact resolver + 同一成员连接的唯一事务**。拒绝三条捷径：旧布局直接写 sportRef、独立运动业务库异步补偿、直接合并 b89 或将其合成 marker 变产品。先只支持单一明确授权 FIT/一场/已确认日界的新建独立活动与未来经审撤销；复杂附加/选择、供应商/GPX、真实设备、位置轨迹、账号间主动搬运、运动同步均不开放。

## 2. 持久身份、事实及事件合同（设计，不分配正式常量）

- 区分原始 provenance（历史 origin account/member、provider/transport、文件 digest、locator/事实 revision、parser/codec、原时区证据）与当前 local owner（实际 native account/member）。初次来源 ID 由冻结身份域、真实文件 SHA-256、格式与稳定 locator 派生；同文件不同成员隔离；禁止调用方指定 owner/source、将外部帐号声明当本地授权。跨成员恢复保留 origin/source/fact/receipt 的历史字节与 digest，不以重算 opaque source ID 冒充原证据。另保留经授权、验证过的本地 adoption/restore proof（archive digest、源→目标映射、范围、操作结果）与 owner-bound index；它不是原始授权或原始回执。导入同文件/locator 先对当前成员已合法采纳的 origin 做精确核验，跨成员同源不泄露；映射歧义、重复 adoption 或事实碰撞拒绝。
- source/fact 不可变，原始 file hash、精确时序/值、原单位/比例、缺测、来源与解析/编码版本分开；事实 digest 覆盖 canonical bytes、session、稳定 locator、各 chunk/interval 的序号/数量/顺序/范围/codec/digest、汇总清单及质量。投影 digest 单独绑定 source/file/fact、projection-rule 版本、明确 day/offset/boundary 和旧 row；绝不因界面舍入、时区数据库升级覆盖原事实。是否保留原始文件全文必须另有加密、容量、授权与恢复决策；仅保存 hash 不等于保留原文件。原内容相同但不同 parser/投影版本或不明确日期不能默认为同一可提交请求。
- 正式 typed SportRef 必须由 native resolver 根据完整已核源事实生成，至少版本、origin source ID、source revision、file/fact/projection digest、真实 event operation/batch 关联。仅新精确 layout/受控 codec 才认已支持版本，严格未知字段/重复 JSON key/未知枚举/缺字段/空引用/错 revision/错 owner/错 digest/空或缺 chunk 拒绝。不接受 staged claim、caller identity、裸 hash 或空 resolver 当凭据。旧 ActivityEvent 序列/语义保持；strict legacy decoder 不变，不能按缺省 sportRef=none 把残缺运动事件降级为普通记录。
- 单一 activity replay 仍为活动 truth，source/link/head 是事实和可重建索引，不能成为第二份可写活动记录。新 sport-primary 仅允许 native sportImport（后续审议 sportUndo）；既有 manual/TCX 语义不动。TCX/ref 在同 event 互斥，并从该 activity 完整历史、有效源集合与 index 检查跨 revision 冲突，不依赖 T03-A 的布尔。sport 目标 manual correct/TCX attach/select/reinstate 等未审动作拒绝；撤销追加并保留来源、原始事实和原回执，绝不物理删除以逃避精确重导。精确 millis 与统一分钟半开重叠共同通过；仅分钟重叠也待核，不移动时间/拆分伪精度。疑似同值不自动合并。source/current activity revision 分离，跨 source/活动版本、同 op 跨动作及同源多个有效 activity 均检查。
- 版本化 canonical intent digest 包含 action、原生授权域及 actor/member、operation ID、目标与 expected revision、owner/adoption ref、source/fact/file/projection/day证据、版本；临时票/token 不作持久 identity。每个 operation 独立 immutable receipt + 精确 intent digest、event seq/revision、源摘要、结果。先确认旧操作是否已经存在，**只允许当前合法 owner 的只读 reconcile**；同 ID/different digest 冲突，旧票不复活、不自动 commit。未提交明确失败可由新的确认流程在新票上重作；真正提交结果未知冻结发送/提交，不据当前 head 推断成功。恢复旧回执只证明历史，不产生新 live grant，不消耗/重置发送授权；新 owner 的只读历史 reconcile 仍需验证 adoption 和当前权限。

## 3. 未来 T04 前置（不执行）

1. 审批精确新 schema/codec marker 设计：先枚举全部已支持基础版本与 +100/+200/+300、+400/+800/+1600 组合、W12 live/archive header、空布局及未知组合；再为 sport 分配不冲突、可逆 decode 且严格验证实际已知 schema 的 marker。不得按范围或加法猜测、默认 accepted，也不得直接使用 +3200 或 b89 哨兵。未批准前保持当前 marker 未变。新 marker、首条合法 event、facts/索引/receipt 必须同事务成功或一并 rollback；不能在旧 marker 留新事实。若迁移含原空布局，单独事务与旧兼容审查，确保旧数据逐 seq/raw/canonical 语义保留，不静默降级。
2. 审批唯一成员 IMMEDIATE 的合法提交能力与最小闭环：外层 native Accounts capture/revalidate 当前 authority + ticket + digest，内部使用真实 OperationGuard（最早期限）和事务内重读历史/事实/receipt；已有 manual/TCX tx helper 不自己开事务/commit。先验证全批，再写事实、event、派生索引与每操作 receipt，重新读取完整 proof + guard，最终唯一 commit；事务释放后重新 revalidate 再交付。过程中失败/撤权 rollback；真实 commit 后撤权禁止回执交付但保留事实。提交未知只允许只读核账，不盲重试。无 account→member 跨库原子声称。正式 schema/合法写/撤销等需单独授权、独立候选和真实 native 测试，而非在 T03-B 实施。
3. 审批备份恢复和旧 EXE 拒写前置：完整验证显式选择 member/scope、当前 native guard、精确布局与所有事实/ref/receipt/derived index、源归属、逐文件字节/摘要。Full 与 HealthOnly 分开，不能从包内容自动提升范围或因 damaged optional 域而省略；重建已知布局，不复制任意 schema，持久历史 byte-preserving，restore adoption 另建新 local proof；旧 grant/token/pending 不恢复，重复 mapping/旧备份或源身份不匹配拒绝。W12 的真实天气授权另证；普通 scope 不泄露私密。恢复中断/失败只清理本次受控 stage，保持源包与旧 profile 字节、原历史、最终原子发布后才生成恢复 receipt。已发布但失去回复不得创建第二份。
4. 正式旧生产 Windows EXE（独立冻结 SHA）在合成隔离根证明：旧布局可读/写原合法动作；新布局 live open、编辑、备份、restore/家族 full/limited 拒绝，而且已存在数据库、归档、账户目录 byte-for-byte 未变（受控无 WAL 遗留/记录 WAL 与 sidecar）；新程序运行时 OFF 同样拒写而不是迁回旧布局。不得用 schema predicate/同构件 feature OFF 代替旧发布 EXE；b89 Linux 旧核心6/6仅参考。
5. H9 手机/桌面独立程序/storage，先保持现有 weight/sleep/steps 合同和 wire/grant/receipt 语义。未来专门 version/capability migration 才接收 sport，每 owner/source instance、授权/保存/发送/接收分开验证，源 op+source revision+canonical digest+receipt 不复用旧 outbox。UNKNOWN/CANCELLED/历史 ticket 不得补发；现接收端拒 unknown sport kind、旧协议、范围外、同 op diff digest 和无明确权限。备份恢复的映射不创造 wire grant；未通过双端一致性与真实 Android/Windows native 验收，不发送任何 sport 数据，不给旧客户端通用 grant 扩权。原始文件/轨迹/私密附加数据不默认同步；需独立版本与授权。
6. 同一合并候选必须验普通 exporter 的 typed provenance（FIT 不再误标 TCX；旧显示逐项保留）与 W12 Change/action/date/void/undo replay（如 sportImport 新日期、sportUndo 无 row 才移除，有明确旧状态），否则禁止读入新 event。原 schema rebuild、活动页面、日历聚合、备份及共享药柜独立域回归；不激活 UI/IPC 或联网。

## 4. 冻结的最小测试序列

所有以下编号均**待实施/待验**；只使用独立合成根、真实 native Account/Vault/MemberAuthority 和审过的固定 fixture；原 T01/T02 A/B/C/T03-A 43 条不改。无新命令/DDL/测试在本阶段执行。应先批准每个小批，固定源、布局、fixture、工具链、原始日志、exit、测试名单和 Windows/实际旧 EXE（需验时）SHA。已有行为直接GREEN如实，缺失能力真实RED后最小实现。

| 次序 | 正/负控与不变式 | 放行边界 |
|---|---|---|
| B1 strict_ref_resolver | 独立声明性 scratch 或内存真实序列样本：完整合法 source+view 仅 readproof；缺 source/revision/owner/ref/chunk、坏 codec/hash/重复 key/unknown action、错 locator/时区/projection 均拒，旧事件字节与 T03-A 负控不变。 | test-only 无业务 commit；不得旧布局写合法 sportRef。 |
| B2 owner_adoption_reconcile | 两真实合成账号/成员、同文件、恢复映射以及同 op/different digest；合法历史 adoption 保留逐字节摘要，不变原 receipt；未授权/重复映射/伪 alias/旧票/未知结果只拒或只读，不发送/写入。 | 独立 scratch 声明性验证，不创建产品恢复 proof；跨库不称原子。 |
| B3 history_exclusivity_projection | 真实 legacy TCX attach/select/undo 与 manual 历史读，source proof 与当前有效/已退来源对照；同活动跨 revision ref/TCX 冲突、错 expected、相邻 millis/分钟半开、跨日 offset、历史变化后票据失效。 | 原有历史 readproof；禁止新增真实 sport event。 |
| B4 marker_and_layout_inventory | 枚举全版本+schema组合、未知/重复 marker、partial new layout、旧marker+新事实、新marker缺表、归档头当 live；旧历史复制/原序列严格校验；严格拒绝且字节不动。 | 仅设计和将来批准的 fixture-only gate；正式 marker/API/DDL 不变。 |
| B5 restore_and_wire_contract | 构造冻结源/映射/receipt/范围合同和未知版本 matrix；错来源/范围提升/隐私泄露/old binding 拒；现 H9 sport kind 必须拒、原权重/睡眠/步数接收不退化，UNKNOWN/CANCELLED/旧receipt不授权新发送。 | 只读合同，非真实运动同步、非产品 restore。 |
| T04 gate A | 独立审批新 layout/marker、FactResolver+event proof、同事务合法写与每操作 receipt；所有 B 测试通过；旧 EXE/备份兼容实现与验收计划完整并评审。 | 未通过不得开启合法持久写；可先在独立新声明性 scratch 进行经批准的事务证明，不进入产品 Vault。 |
| T04 gate B | 在批准的真实成员新 layout 单一 IMMEDIATE：正常一次提交→重开完整 replay、每个写入点故障 rollback、同源重导/跨动作 op conflict、双连接 stale revision、分钟冲突、撤权前不留痕、commit后不给晚回执且只读核账。保留旧域/旧EXE/默认 OFF 门与 backup rollback/restore/同步版本拒绝，输出逐序列与字节断言。 | 另行授权与证据；无 active IPC/day-use 发布，未满足 T05–T08 不得称完整。 |

后续独立正式恢复、旧 EXE、真实 Windows/UI/多平台同步与 T05–T08 原计划仍是未验；不得将本设计、新接口草案、Linux或旧树证据计入通过数。主线、知识库、CI、日用版、现有产品 schema/marker、H9 Android/Windows 行为均未改变。
