# HealthDesk SD02 后继：真实运动业务接线最小增量与 RED 验收设计（2026-12-28）

**仅设计，未实施、未授权迁移。** 父基线 354a708fda718dd2c4fb460be16a4329684bd594（实际被测源码为 0a1103b81600cb61aee8e039defa66318fadda47），独立已验候选 4a264f70f78c092baa9a9509d1561e4ea4c953e5 提供 FIT、精确比例、隔离 SQLCipher、真实 guard 组件和回执负控。main 不变。本文只给出后继文件级架构/合同、验证计划与放行条件，**不新增生产 Schema、+3200 marker、业务 IPC，不启动真实程序、Windows 重编或 D6 VM 操作**。在实际门禁通过与明确批准前，候选不得写入日用成员库。

## 1. 已证实基础与仍需跨过的断点

- 4a264f7 的 p1/core/src/sport/parsers/fit.rs 只解析已冻结的有限 FIT 字节子集，ratio.rs 保留原单位/精确有理数，非终止小数仅展示 HALF_EVEN 9 位；隔离 candidate.rs 的 Gate 已应用真实 AccessBarrier/SessionLease/OperationGuard 组件，SQLCipher scratch 账本、9表落账与回执、实际Windows预览/重放退出验权和事务前后撤权验证通过：候选11/11、合同3/3、OFF各0。它使用合成 SessionKey、CandidateDb、CandidateEvent，**不是真实 Accounts/Vault/ActivityEvent 接线**，不能直接变为产品 API。
- 354a708 记录实际 Windows/MSVC/Rust/SQLCipher 完整 lib 边界：真实 Accounts/Vault/旧 ActivityEvent RB01–08 全过，另10条既有 activity/manual/TCX/账户/备份针对性过，共18/18；默认 OFF0。两个连接的真实测试不等于跨独立进程暂停/并发；旧成员恢复和异常 layout 拒绝并不证明新 sport schema 或旧 EXE 拒写。
- 当前 activity.rs:85/98/166/174/200/255 是严谨、单一的现有活动历史。ActivityEvent 严格序列化 edit/at/tcx?，validate 统一目标 revision、全局 operation ID、有效记录的分钟区间重叠；activity/tcx.rs:255+ 在真实 Vault.db(token) 开 IMMEDIATE、构造 TCX 事件、validate 后插入并两次守卫。save_activity 和 change_tcx 都自己拥有事务，**绝不能在新 sport transaction 中调用它们**。
- accounts.rs:349/357 已有 native-only MemberAuthority，含真实 account/actor/member/epoch/token/OperationGuard；current() 约束最早 idle deadline；共享成员 lease 阻止另一进程 edit/archive 的 exclusive 操作，多个连接仍可同成员打开，必须在实际成员事务内重读最新活动历史。
- 另外两个消费者必须同步：ordinary_export/temporal.rs:15 当前将 source_imported=true 固定输出 TCX；p4_weather/history/store/journal.rs:24–36,73/79,112 Change 枚举与日期/作废规则只认识旧动作（TcxAttach 不换活动日期，TcxUndo 无 row 时移除当前项）。新增 sport action 如不改这两处，导出会误标、W12 可能拒绝读取或误归日。
- 当前 docs/sport/candidate.sql 是文件级声明方案：sport_activity_head 强制 primary_source_id NOT NULL，只能表达 sport 主来源；manual/TCX 为主且 sport 仅附加时无法套用。sport_import_batch.receipt_sha256 只绑定首次 commit，当前 test-only stored_receipt 也只认 sportImport；后续 Undo/Select 必须有各操作独立的不可变 digest/receipt，不能改写首批回执。

## 2. 最小可交付域（设计冻结点）

第一步仅保证一个当前已开成员、用户明确选择的一份有限 FIT、一场运动、明确 UTC 日界或已确认原时区/偏移、原始 bytes 摘要及解析器版本和完整已支持事实、**新建独立活动 + 可审计撤销**。仅准入运动类型、时长、距离、缺测、HR/cadence/power 等现有有限 parser 可表达者。原始数据精确毫秒/原单位/比例；旧 Activity row 是有明确定义的分钟及公里显示投影。位置、GPX/TCX 新解析、长实物FIT、未知时区/类型、轨迹、云/设备、批量、多来源attach/select、业务同步、原件下载均暂不开放；无法表达则明确待核或不支持，不截断、不虚构日期/值。

第一步必须实际证明旧 manual/TCX 仍正确，新 source 不绕过同一重叠、操作、revision及原历史。最早公开候选需安全 undo，撤销追加事件而非删除原事实；针对新增 sport 活动的 manual correct、TCX attach、sport attach/select 等**未完全验证的动作先明确拒绝**（不影响既有不含 sport 引用的任一手录/TCX 活动）。第二批再扩统一跨来源选择及编辑语义，既有旧动作及产品边界不变。默认 feature 的日用程序不能识别/写入 sport 数据形状。

## 3. 事务入口与权限生命周期

### 3.1 事务所有权（禁止嵌套）

建议在 activity 私有子模块抽出类型化 tx-level replay/plan/append 内核，只接收由 native 层建立的 &rusqlite::Transaction<'_>，它不自行创建/提交/回滚事务、不捕获外部身份、不通过任意 SQL 扩散。

    Accounts::capture_member(token) -> MemberAuthority
      -> 原生选文件（未来入口） -> 解析/算真实摘要 -> 原授权再验 -> member-owned ticket
      -> commit(authority,ticket,immutable operation intent)
          revalidate_member(authority), expiry/review/session/member/source proof
          { 取当前 Vault.db(token)，建立唯一 IMMEDIATE tx
            authority.check()
            replay 当前真实 activity history + native verified sport source index
            检验 canonical request digest & global operation & 当前 revision/overlap
            写 immutable source/session/interval/stream facts
            调统一 Activity tx-level append：构造真实 ActivityEvent + 完整回放
            写派生 link/head 和每次操作独立 receipt，验证 owner/seq/digest/链一致
            authority.check()  // 真实同一 guard，最后事务边界
            commit()           // 仅由 outer owner 执行一次
          }
          revalidate_member(authority), authority.check()
          -> 只给仍有效成员交付结果

revalidate_member(&mut self, ...) 在取得成员事务前和事务释放后调用，避免同时借用 Accounts 和内部 Vault；事务内只用事先捕获的真实 OperationGuard（OS barrier 不等待锁、weak lease、冻结 deadline），成员 lease 的归档排斥照用。没有 account→member 双库“同一原子”或新加共享事务；当前成员原有业务、sport事实、派生源头、receipt 均在同一个成员连接与事务内。在任何写/完整回放/外键/摘要失败时 rollback；真实 commit 已成功但返回前撤权，返回 session.locked，不交付回执、不再写，后续同一合法成员可只读 reconcile。这不同于真正 I/O 提交结果未知，未知状态冻结盲重试，通过同一 durable intent/digest exact reconciliation 处理。

### 3.2 文件票据与来源身份

- 未来在候选 Opened（真实 Vault active）放置不序列化的 bounded SportPending。打开新成员或 lock 直接 drop；保留合成 Stage 限值20票/16MiB/4MiB文件/300s单票。ticket冻结 native MemberAuthority 的 member/会话及最早 deadline，bytes 用 Zeroizing，取消/到期/切人销毁；不延长 idle，不把 token、路径、真实明细写日志。native期内核验实际 bytes hash、locator、解析及投影规则版本、原时间依据，昂贵解析后再验权。R2 accounts_ingest.rs 家庭菜单票据/跨库预留不是此成员授权，只参考有界原bytes/销毁，不复用权限和两提交。
- 人工确认只能选择当前 preview 已合法候选及明确 day evidence；不允许 caller 决定目标 member/source hash/事实/单位/时区/版本。第一步不注册IPC，测试调用 typed native entry。future native picker/原始bytes request 需主窗限制、真实选定与权限/摘要证明；从 renderer 收 bytes 不证明 OS 文件选择可信，拒绝 caller 任意文件路径。
- 源 ID 从 native 确证原所属 scope + fileSha256 + stableLocator + source kind/version rules 派生；不从时间/同值、品牌/UUID或 ticket 随机生成全球身份。不同成员相同文件是独立事实。恢复为新成员时不能改写既有源身份/hash/receipt；**origin provenance 与本地 owner scope 分离**，合法复制由新本地 native 恢复证明/授权确认，而非历史旧 partition 获得新权限。重新导入同文件/locator 时，当前成员须考虑已有合法恢复的来源，避免因本地 member ID 变化重复。具体跨账号恢复映射是未来 gate，未审批不放行。
- request digest 冻结版本、action、actor/account/member授权范围的可验证分区、global operationId、target/activity预期revision、sourceId/fileSha/hash/locator及 projection/day证据；ticket是易逝权限证据，不作持久来源身份。持久 receipt 独立绑定 exact request + digest + action/result + 来源/活动revision/事实摘要。reconcile(op,digest) 由当前合法 member 原生验证，不用旧 ticket 复活权限；相同 op+不同intent必冲突；只返回原 receipt，不根据当前事实推测“成功”。

## 4. ActivityEvent 及所有既有消费者的单一回放

- ActivityEvent 未来受严格版本约束：旧 edit/at/tcx? 序列化与语义逐字/逐事实兼容；仅受控候选允许 optional source-ref，如 sportRef{schemaVersion,sourceId,sourceRevision,factHash,projectionRuleVersion,operation/batchRef}，deny_unknown_fields 保持。引用与 tcx 互斥，native 验证引用确有 immutable fact、hash、source revision、准确 projection 与 event op。不允许 renderer 组装或直接接受 CandidateEvent；没有 source proof 的任何 sport event 拒绝。旧格式继续独立可读，不要求新表存在。
- 单一 replay fold 统一 operation（manual/TCX/sport）、目标 revision、active/void、当前主来源及活动行、可选 sources/已撤 batch。现有 TCX uniqueness/select/undo 与 manual 行为先被 tx-level helper 原样复现。现有 UTC minute 半开区间重叠对所有有效活动统一；sport-sport 另按真实毫秒核源事实。manual/TCX只有分钟，不提升为猜测的秒级；若分钟投影重叠但原精确源不重叠，先待核/拒绝，不移动边界。距离旧投影按现有规则，时长按原半入/跨日切分，详情明确原精度，运动步数不混入全天步数。
- sport_source/session/stream_chunk/interval 是原始事实与精确投影不可变层；sport_link 与 sport_activity_head 只是从真实 activity_events + refs 推导且可重建/验证的索引，并非第二份活动状态。manual/TCX 主源不制造虚假 sport primary；方案第一批 sport_activity_head 只覆盖 sport-primary 活动；以后扩附加时再评估统一 primary kind/target字段或独立活动头。sport_import_batch 首次 receipt保留历史；撤销/选择等各自在 immutable operation receipt 绑定独立请求/结果hash。均需正式 schema/迁移评审，不照搬当前 candidate.sql 隐含限制。
- 读取校验完整 associations：source refs/活动seq/revision/operation/batch digest、hash、范围/块数/点数/时序、合并事实摘要、当前 head 重建一致。activity::list(db,copy) fail-closed：旧布局只走旧 replay；未来合法候选布局才能经 native SportFacts lookup 完整验证；不能传空 lookup 跳过 proof。ordinary_export 与备份消费已验证 snapshot/同 fold，不从 renderer 列表信任事实。冻结投影不因 tzdb/显示精度更新修改旧事实。

### 文件级实施矩阵（顺序即门禁）

| 拟工作文件 | 最小增量和限制 |
|---|---|
| p1/core/src/activity.rs（ActivityEvent/validate/list/insert/save_activity/ordinary_export_records）；计划 activity/transaction.rs | **先不增加 sport 字段或 Schema**，将现有真实 replay/append 提取内部transaction boundary。save_activity仍建立唯一IMMEDIATE并保持旧行为。测旧事件序列化/回放/返回值一致。下一阶段才设计 typed native SportRef 与同核验证。 |
| p1/core/src/activity/tcx.rs（check/unique/selectable/rollback/change_tcx） | 原TCX精确解析/附加/选择/撤销/ID/旧资料兼容不改，只将构造并追加到 tx-level helper，旧外层唯一 commit。第一批 sport 目标的未审动作明确拒绝，不改变未含sport的历史。 |
| p1/core/src/sport/parsers/fit.rs、ratio.rs、test-only candidate.rs | 复用冻结parser/ratio/facts，不复制解码；新增 typed native fact/projection（如 activity/sport.rs 或 sport/facts.rs）从真实bytes/明确day evidence生成旧Activity显示row，精确原事实不丢弃。candidate.rs 仍是 scratch 工具，不借其独立 Gate/DB 或 CandidateEvent 作为产品。 |
| p1/core/src/accounts.rs、计划 accounts_sport.rs；lib.rs Opened/Vault | native-only captured MemberAuthority 绑定当前member；SportPending 只在有效会话，账户层主持 preview 与唯一成员 IMMEDIATE/commit/reconcile。中途撤权复用真实guard。不开新数据库、无 caller identity/任意SQL、无IPC，旧成员auth不改。 |
| 未来 p1/core/src/sport/ledger.rs、sport/receipt.rs、docs/sport/candidate.sql（待批准） | 先测试专用 transaction proof、不执行生产DDL。批准后才在同成员事务持久 immutable facts + refs + derived index + independent receipts，source/op/revision 与活动 replay 一致。不得用两个库 success/pending组合冒充原子。 |
| p1/core/src/ordinary_export/temporal.rs（activity_facts）和 activity::ordinary_export_records | 来源 bool 改 typed provenance（manual/TCX/FIT等已审类型），旧显示保持、FIT不误标TCX、未知类型拒绝；保留原始语义、不自动导出GPS附件；读取已验证snapshot。 |
| p1/core/src/p4_weather/history/store/journal.rs（Change/context_revision/日期）及 W12 | 明确 sportImport/Create、sportAttach不换day、sportSelect仅有效主源切换、sportUndo无row才移除等版本化映射。核既有绑定revision/day/有效状态不变，无天气查询/授权扩大；未审action不被接受。 |
| p1/core/src/lib.rs:331/405/418/519、member_records/cabinet_links/ingest_ledger、family_backup/w12 scope_v2 | 审批以前**不改 marker/生产Schema**。正式单一Codec和exact schema；旧备份/恢复同旧路径；合法 sport marker 启用后所有 reader/writer/copy/reopen/家庭恢复/旧EXE拒写同批门禁，不先写表再补备份。 |
| p1/web/src/activity.ts、ActivityPage/ActivityOverview、Desk、HealthCalendar、ordinary export 文案 | 初期无 UI/IPC 注册。后续只消费 typed native query，不让 JS 充当事实/权限权威；旧手录/TCX展示与历史 fold 逐项无回退。 |

## 5. UI 查询合同（逻辑类型，无IPC注册、无新UI）

工作台后续查询最小必要信息，旧手录/TCX继续原有界面，颜色/中英/键盘焦点/读代次延续现有。以下名字是设计而非既有 invoke 接口。

| View / query | 内容及限制 |
|---|---|
| ActivitySummaryQuery{range,kind,cursor,limit} → ActivitySummary | 当前成员snapshot；activityId/revision/状态、主来源kind/已选sourceRef、兼容分钟/公里/运动步数、精确量及显示精度、缺测/分段/样本。按 native replay 统计日与偏移排序；无路径、凭证、原包；不混全天步数或其他健康域。 |
| ActivityDetailQuery{activityId,expectedRevision} → ActivityDetail | 当前 ActivityEvent lineage、来源确认/撤销/主选状态、事实hash/解析版本/显示源、原单位和比例、UTC/本地日证据、圈/区间及coverage；同一权限/快照，过时/错成员拒绝，不暴露其他成员存在性。 |
| StreamPageQuery{activityId,sourceId,sourceRev,metric,fromElapsedMs,toElapsedMs,cursor,limit} → StreamPage | keyset cursor 绑定当前成员/快照/源revision/metric/范围；有界点数/字节（现有256每块、4096有限fixture为已验边界），核块hash/count/order/bounds，返回缺测及覆盖、原值/单位和独立显示投影。下采样只展示、不回写/截断原事实；位置/地图当前 unavailable。 |
| OperationReconcileQuery{operationId,canonicalDigest} → ReceiptState | 原操作持久提交/未知/冲突/不存在（当前成员授权内），exact receipt/活动revision；不交付时不推断已删除，不泄露他人。持久回执与页面当前统计状态分开。 |
| WorkbenchCapabilities | 主窗编译门控＋运行可用性（source、每种action、单位/精度、series/轨迹/附件、只读/导出），planned/unsupported/review_required分开；编译true不是许可。 |

每次查询前、完整读取后/交付前复验 authority；UI端 session token/read generation/request id 阻断晚回执；锁定/退出清空detail/series/cursor。只读查询不自动续期/联网/修改资料。普通导出仅明确可分享的摘要和正确来源；原序列/原文件/位置分别授权，不默认一起导出。

## 6. RED-first 方案及分批门禁（未编写新测试、未执行）

依赖已通过的354a708真实RB和4a264f7隔离实证；新增真实测试不得用假Vault/Account代替。固定 exact commit、夹具SHA、原失败、最终日志与命令，不改断言来适配错误。test-only feature 使用专用 synthetic temp root，不访问真实 profile。

| ID/预期 RED | 正负控及通过条件 | 层次及放行 |
|---|---|---|
| T01 tx-level 提取 | 尚无新 helper（编译RED）；实际 Vault.db 外层 IMMEDIATE 内调用旧行为的新helper，确认不自行开始/提交事务，外层rollback 后旧活动/索引/版本完全相同。正常提交完全复现 manual/TCX 序列化与返回，精确距离时间、undo、重叠、operation/revision原断言。 | 仅新真实 Activity tx-level helper + 原有 schema；先跑RB18及原activity/TCX/account定向，名单去重，默认feature/旧序列化检查。无sport event/DDL。 |
| T02 真 owner preview/ticket | 实际 Accounts A/B/A、锁后resume、双账号同文件、错误token；真实 barrier 跨线程在解析后失效，旧ticket/旧权限拒绝；preview零写，TTL不续期，day/source/bytes hash变化拒绝，交付前再验，暂存销毁。 | 只读 typed native/test-only，用真实当前member与固定合成bytes，legacy profile不变。 |
| T03 场次引用及 ActivityEvent proof | 旧 replay 拒 CandidateEvent/未知sportImport（RB06已过）；新增受控真实事件必须真实immutable fact ref，篡改sourceId/revision/hash/projection、同时TCX与sport、缺块/空ref拒；旧序列化不变。当前旧layout可以负控/rollback，不提交未知sport事件。 | 未批准marker 只能测试专用 in-memory / 独立scratch 声明性schema；真实Vault旧layout内transaction proof必须rollback，不留下旧marker的新事实，不视为产品重开。 |
| T04 一次真实成员事务及重叠/去重 | 同一成员事务写原事实、事件、索引、receipt；最后INSERT故障回滚各域；旧manual/TCX重叠/sport投影冲突拒绝；同op跨种类冲突，同源重导不重复，不同member同文件独立，第二连接 stale revision 拒绝。 | 真实 ActivityEvent tx-level 内核/native guard，不调用旧会自己开事务入口。未审批schema前只能test-only scratch+rollback 或独立声明性scratch（非产品Vault持久化），不把已验4a九表当成产品通过。 |
| T05 前/后撤权与回执 | test-only 精确 one-shot fault hook 在事实/refs写完、commit前或commit后交付前触发真实 AccessBarrier/lease：前者所有域零写，后者已落账禁止交付；合法新会话按原member/op/digest核账，旧op不同digest/错成员/未知状态不重写。模拟退出后ACK丢失与真正commit unknown分别报告。 | 真member/account owner+tx-level；获准独立持久候选库做实际故障验证。前/后撤权不冒充磁盘故障；实际crash/new process/重开另验。 |
| T06 主来源与可逆业务 | 第一批 new sport import+明确undo；旧revision/冲突/后续手工修改受控拒；历史不可删除/降rev，旧统计准确，W12 activity revision/day对齐；普通导出正确FIT且无GPS/文件。第二批才扩manual/TCX/sport attach/select/undo及其后编辑：主选不绕重叠，手工修订不被旧批undo覆盖。 | 完整统一回放、实际export/W12测试。第一批未验动作禁止，不影响旧记录。 |
| T07 统一版本codec、真实旧EXE与成员/家庭恢复 | 见第7节。旧EXE写新布局、恢复丢样本/receipt/lineage、隐式升降版本、跨成员owner泄露均RED。 | 独立真实Windows旧EXE及合成备份，**迁移另获批准后**才用正式新marker。 |
| T08 查询/UI/默认围栏 | typed view无前端声明身份；跨member/旧revision/旧cursor/迟到拒绝，series数量/精度/主源与投影一致，18固定fixture SHA、旧R0和默认IPC计数不变，真实默认WebView2可用。 | 先 native query contract，显式候选UI/IPC独立审批及真app测试；本轮不注册/开启。 |

## 7. 旧程序、Schema 与备份放行（不启动VM）

当前 profile_schema（lib.rs:331）在既有真实layout gate下拒未知schema，same_layout:405 比较 exact DDL/raw；已有 member_records::set_base 等重复 marker 更新器会丢未知位。+3200（80个提案值）仍未批准，任何测试/工程不可在真实日用成员库设置。待单一严格codec与双向绑定获批，才在专用复制合成成员库 IMMEDIATE 正式迁移实验。覆盖90个旧raw（历史1–10与11–15旧flag组合）、新marker合法组合、有marker缺表/无marker多表/未知位/中间失败、私密/R2/R3/共享柜及 W12 archive-only；拒绝非法且版本/flag变化不可静默降回可写旧格式。测试布局无对应marker不算合法产品候选，不进入日用Vault。

真实旧EXE不是当前 Rust 单元测试。用户VM已完成 D6热更新并计划关闭，本轮不重启。日后实际锁定旧EXE/依赖/签名/Hash及版本，在授权synthetic root：（1）验证旧EXE正常读写旧档及备份；（2）对批准的新marker/DDL副本尝试旧打开、写、导出/备份/还原，必须拒绝且DB前后SHA/版本/历史一致；（3）原子迁移中间失败保持旧档完整；（4）再用新候选真实Vault重开。不能借 D6升级结论推断sport schema兼容，不碰日用路径。

copy_rebuilt_known_core（lib.rs:519）当前 activity::list(source,Some(tx)):560 先验证并重建原活动事件，最终重开比较:606。新模式须在相同读snapshot 验证完整活动引用/源事实/操作回执，将已知事实及派生索引按依赖顺序同目标事务重建并重开复核：精确目标schema/marker、全部事件/原样本/序列/点数/块数/哈希/来源版本/receipt一致、cipher/SQL integrity/外键、大小限额（256MiB/member及家庭总限制）不截断。旧备份走原路径；仅用户授权跨账号/新成员恢复映射导入原provenance，不复活旧成员/设备/票据权限，原成员及其他成员/家庭药柜不受影响。W12 scoped/archive-only/家庭恢复/private/R2/R3组合均验证各自权限与备份语义；运动加表不放松其他域。

## 8. 执行顺序（尚未开工）

1. A：先仅实现 T01 真实 tx-level helper重构（无sport数据/marker），静态审查、真实Windows定向旧18/回归、防线不变，独立候选后再评审。
2. B：真实 MemberAuthority + Vault连接做 T02/T03/T04 可回滚负控，严分临时声明性布局和产品数据库；不能无marker合法持久测试时，保留RED/阻塞，不把scratch通过计产品通过；T05/T06需要真实持久候选，先方案评审。
3. C：明确迁移/旧EXE/备份测试独立批准后，实施 T07 codec/布局/真实持久候选及实际T04–T06。新事实/真实ActivityEvent/源派生索引/receipt同事务、旧程序拒写/恢复通过后，再开T08只读查询及UI，最后才考虑业务IPC/附件；未授权不安装、不启用日用。

**本轮最小结论：** 已确认18条真实原生边界是既有底座，真实运动业务接线仍有缺口。先抽一个不嵌套的原生 tx-level replay/append 入口并做纯兼容RED/GREEN，再真成员事务。不能越过未批准marker、旧程序及备份门禁直接写新型活动或注册接口。
