# SD02 T04-A 正式持久化设计评审稿（2026-12-30）

**只读审查 / 尚未批准实施 / 不放行持久写。** 基线 `b848169e0a75cce0512d743918432a18df0735c2`，不合并主线。继承 T03-B 原设计冻结 3537abcf；本稿仅细化落地门、接口边界、验收依赖，不分配数字 marker、不提供正式 DDL、不修改生产 Rust/Android/IPC。无新增运行结果。

## 1. 证据与决定

- T01 Windows 19/19（2518352）；T03-A Windows 4/4、联合43/43；B1/B2 Python 6/6、7/7，仅模型；B3 Linux native 2/2；B4 Linux native 4/4（90 marker 枚举、默认 OFF 681 条注册），证实 marker11+sport 声明表和哨兵的旧 Rust **只读**入口接受，但精确 copy layout 拒绝，fixture-only gate 拒绝。这不是旧 EXE 拒写证明或产品修正；B5 Linux 三新增、72/72 选定回归，R3 仅现有三类接收，原普通恢复不生成 grant。不得相加不同测试树或将 Linux 算作 Windows。
- 独立旧候选 b89ca718 Linux90/90、frontend420/420 为参考，不是本树的持久化实现证据；`candidate.sql` 八张表只表达结构草案，NOT NULL 主源不能涵盖既有 manual/TCX，operation/receipt 与 batch 必须分离审查，不把草案直接作为迁移。
- 决策：唯一活动账本仍是 activity_events replay；原始运动事实不可变；来源引用/索引与事件/回执同一成员 SQLCipher 连接、同一 IMMEDIATE；不新增独立业务数据库、跨库补偿或以历史同步状态代替授权。T04 第一正向场景固定 FIT 单文件、单场、明确日界、独立活动创建，无附加、选择、撤销、GPX、轨迹、供应商、运动 wire 或日用发布。所有未实现动作拒绝。撤销未来另批追加事件，不删除事实/回执。

## 2. 现有 marker 及严格 codec 落地边界

实查 lib.rs 333–383、member_records.rs 9–27、cabinet_links.rs 102–145、ingest_ledger.rs 141–229：
- 旧接受集合为 1–10（历史迁移）加 11–15 × {0,100,200,300} × {0,400,1200,2800}，90 种精确数字；后一组代表基础记录/药柜位，与 ingest、device、manual receipt 顺序依赖。现有 +800/+1600 是已有 ledger receipt 状态，不能据空表推断。旧检查的数字范围也不能证明内容对应。任何 sport 正式 marker 必须独立批准、与全旧集合不交叠且保留每种合法组合的一一对应，不指定 +3200、6404 或 0x53443241。
- 建议统一的内部版本解码器（名称仅示意）以有限映射表达 base+各域能力+sport codec；明确区分 live/归档 header 和 readonly/write；unknown 拒绝，不能用 modulo/范围将 sport 降级成旧版。全局搜索所有 PRAGMA user_version 读写点，特别是 member_records::base_version/set_base/ensure、cabinet_links::ensure、ingest_ledger::ensure/mark_device、各基础域迁移、copy/restore。把编码更新集中到同一已审函数，使后续普通记录/药柜/device/manual 变更保留 sport 位，禁止旧 helper 重新算 marker 时丢失新能力。B4 的枚举只用于回归，不是正式分配表。
- profile_schema 现检查 W12 archive header/layout、已知 marker，再检查三个扩展域，旧版 v1 有前置迁移等例外；正式 gate 必须在任何既有 DB 写/迁移前检查 sport 命名空间、精确表/索引/外键/触发器与 codec、layout/marker 双向一致，检查大小写、影子 temp、attached DB、reserved header。拒绝旧 marker+任一 sport 对象或事件、新 marker 缺任一必须对象、额外未知对象及混合版本；不自动修复、不默默删表。旧布局内 inactive 状态不新建 sport 表。T04 第一合法事实写入时才安装已批准精确新布局，把 marker 与事实/事件/回执一并原子提交。
- 如需老 v1–10 升级，走独立既有迁移且完成回归后才可开始 T04 业务事务，绝不把 legacy 数据升级与首次 sport 导入混为一次成功证明。
- ActivityEvent 当前 deny_unknown_fields、edit/at/tcx；activity::list（176–199）先逐行 serde 再全量 validate；copy 目前重序列化和重新 INSERT，不保证 raw seq/payload 原字节不变。新严格 decoder 必须按已验 layout 选择旧/新版，旧版不接受 sportRef，新版拒未知/重复字段、非法组合和无引用的运动动作；保留旧事件现有语义，不将缺 ref 降级。正式 native copy 需专门保存旧/新 event seq 和原 payload 精确字节，证明历史与 raw digest 不变；现有 list(copy) 不能凭名称宣称做到这一点。

## 3. 事实 resolver / owner adoption / operation contract

1. Accounts native capture 当前 account/actor/member/epoch/token；ticket 只在当前 Opened 与有效期限内。现 accounts_sport::Held/SportPending（160–200）、same_authority（214–220）、SportPreview（112–128）已有 file/fact/history/projection digest 和明确日界；StagedSportRef（130–155）locator=session/0/revision=1 只是合成声明。新 resolver 不能接受 caller ref、staged claim、裸 hash 或历史 receipt 作授权。
2. 区分历史 origin identity 与 current local owner。冻结来源 identity 域（origin account/member、source kind/namespace/instance、file digest、locator、parser/codec version），规范化并分离 source revision、event revision。文件同名不等同、同文件不同成员不串；历史 same-origin 仅限当前合法 owner 查询。经恢复建立本地 adoption proof（已认证归档 digest、源→目标唯一映射、授权范围、原事实/receipt digest），不得重写原身份/原回执或把 mapping 当 send grant。歧义/缺 proof/重复 mapping/跨 owner 拒绝。原文件保留不是本批承诺，hash 不能冒充原件。
3. native resolver 必须读源事实行+全量有序 chunk/interval manifest，检验序号、范围、时间/精度、单位及比例、计数、上下界、codec、digest；缺样本与零区分；source revision、fact digest、projection digest（明确 day/offset/rules）与活动事件绑定。严格重建、有界解码、无歧义；检查持久 proof 和实际本地归属，不仅比较调用方提供的摘要。暂不激活未分配的 schema_version。source/stream/interval immutable；可重建 link/head 不是第二份 truth。图表、检测或 TS 不自动填补事实。
4. 活动仍复用 activity::validate（100–165）、manual_in_tx/append_checked（212–238）、原 tcx::check/unique；另有 sport 校验分支必须读同事务的完整历史并核对有效源/退役源、同 ID 不同 revision、跨历史 TCX/SportRef 互斥，而不是 T03-A test-only bool；现 sport_legacy_history（339+）是只读前置参考。第一动作 sportImport 必须在 version=0、未 active、真实 source 及投影一致；manual/TCX 仍旧语义，但任何 scope 对 sport-owned activity 的普通 correct/void/reinstate/attach/select 等未审动作全部拒绝。精确 UTC millis 半开界与旧分钟半开约束同时检查；两者任何冲突都进入人工核对，不舍入出虚假精度。事件 expected revision 与 source revision 独立。
5. batch/operation intent digest 绑定动作、owner、actor、目标、operation/batch ID、expected event revision、origin+adoption proof、file/fact/projection、明确日界、codec；瞬时票/token 不存为身份。每个唯一 operation 的不可变 receipt 绑定精确 intent digest、已提交 event seq/revision/source digest。先以当前授权查询 operation，不使用旧票重试；完全相同且已经完成仅只读核账，同 ID 不同 intent 或跨动作拒绝。同源已撤销不自动新建。UNKNOWN 不依据当前 head 推断，必须只读 reconcile，历史 fact/receipt 不重签。

## 4. 唯一事务与失败语义（实现顺序）

沿用 Vault::save_activity 242–266 唯一外层 IMMEDIATE + guard、R3 confirm 501–557 exact ticket 消耗与 guard 检查、ingest_ledger::commit_tx 原子 receipt/fact/head 的模式，不直接复用 R2 数据表或 grant；所有新 helper 只接已开启的同一成员 transaction，不调用 open/commit、无另一个 DB 的业务写。

阶段：native capture → 消耗一次当前确认票（过期/变化亦失效）→ 用正式 guard 取已验证成员连接 → 开 IMMEDIATE，在事务内重读精确 marker/layout、owner/current authority、完整 legacy/sport 历史、operation/revision 和 source/receipt → 重新解析持有的有界 bytes 并等值比较 frozen intent/history projection，验证全批（单场） → 初次已批准 layout+marker、immutable facts、event、derived head/link、operation receipt 同一事务内写入 → 重新读取 resolver/replay/receipt 与完整 proof，核验所有派生索引可由事件/事实重建并无额外/遗漏记录，最终 guard check → 唯一 commit → 提交后再 check，才交付 receipt。回执不得先于 commit。不要在生产中输出 raw 健康事实、密钥或 ticket。
- pre-commit 失败/撤权：rollback 全部写入（包括首次 marker/layout）。用真实 SQLCipher 重开验证逻辑、原事件字节/hash、marker/layout、事实/receipt 数量、无孤立行；WAL/sidecar 有控制记录，不能把 SQLite 页面自然变化直接解释成数据改写。不存在跨账户库原子保证。
- commit 返回后撤权/失去回复：真实提交保留，只抑制 late delivery；再次授权后固定只读核账查 exact receipt，不自动重放。commit 返回不明：冻结 pending；禁止重试或自动发送，只有独立核账证据确认未写后重新人工确认。
- 并发：真实两成员连接/同 owner 双连接竞争，事务内 stale revision/history digest/owner/operation 冲突，最多单一成功；同 source 不同 operation 不得形成两条有效活动。撤权屏障、deadline、member A/B/A/账号切换独立验；不同成员不泄露是否存在该文件。

## 5. 备份、W12、旧发行、移动同步门

lib.rs::copy_verified_with_policy 493–515 固定源读 transaction、先 w12_copy::preflight；copy_rebuilt_known_core 521–627 重建已知 DDL，最后 extend/commit/reopen/compare。现 activity::list(copy) 先于 extend；因此正式 sport copier 必须调整为两个阶段：先锁定源与严格 resolver 完整 proof，受控建目标精确 layout、按依赖复制事实及 raw seq/event/receipt（目标 mapping 另存），同一目的事务 verify/commit/reopen；不能简单把 sport 放进 extend 后才处理有 ref 的旧活动 copy、也不能任意复制 schema。same_layout/verify_copy_layout 保留并按归档/恢复 scope 明确映射，而非宽松允许差异。
- Family backup 采用现有逐成员 scope_v2 Full/HealthOnly、固定 manifest、逐成员验证与隔离 stage；策略必须明确运动事实归属与隐私、是否纳入活动及完整依赖，不能省略损坏域或将 scope 推高。未批准运动 scope 前拒全部新布局备份/恢复而非生成不完整归档。历史原 receipt/owner provenance byte-preserving，本地 adoption mapping 新建且可审计；旧 grant、票、待发送请求不恢复。中断仅清理本次 stage，原包/原账户不变、原子发布后恢复 receipt，丢回复只读核账。
- W12 `journal.rs` 24–37 Change 尚无 sport，63–115 Ledger 依赖 activity::list 与 context_revision；必须明确 sportImport 新 day/revision 以及未来 sportUndo(row=None) 退役逻辑，不能假装为 TCX 或未知 action 悄然跳过。W12 live layout 和 archive-only header 不混；Full weather 权限单独核验、HealthOnly 无 weather、不恢复 live grant，旧历史链接保持原 revision/day。普通导出 temporal.rs 7–17 当前 source_imported bool → TCX 误标；正式新活动需 typed provenance FIT/TCX/manual，旧输出逐项不变，不默认输出轨迹/敏感 raw。
- 旧 EXE 是独立实际 Windows 发布构件，冻结 SHA+工具链及原布局控制样本。确认旧布局正常旧动作/备份/恢复；新 marker 合法持久 DB live open/edit/backup/restore/family full/limited 均拒，且合成目录及 DB/archive 原字节及 WAL/sidecar 无业务变化。B4 只读旧 Rust 的差异不能代表旧构件。新构件 runtime OFF 同样拒绝 sport 带入/写入/降级；OLD gate 未通过不得持久写到可被用户访问的 Vault。
- Android 与桌面独立程序、独立 DB，仅将明确获授权且版本协商成功的合同同步。现 R3 check_batch 200–248 只 weight/sleep_session/daily_steps，未知 kind 明确 DENIED；B5 证明旧三类与重复精确 receipt 不退化。Android main 82bbc8e 的 WeightOutbox.kt 92–98/134–179、OutboxTables.java 73–74 据 B5 分树静态核对：FROZEN 才 claim，UNKNOWN/PENDING 只 query 无 body；现 weight 无 body CANCELLED 的重新确认语义不能用于 sport；运动必须新版本/能力/明确 scope 与 grant，禁止 CANCELLED/UNKNOWN/历史 receipt/恢复 mapping 生成发送任务、补发、补签。不得扩旧 grant、借用 weight 发送、重用旧 outbox 或提前发送。双端真实 Android/Windows、同源 op/digest/receipt、撤权、未知版本、重复、传输失败、恢复重连另批验收；运动 raw/轨迹/附件非默认同步。

## 6. 可执行分批及签核表（全部待执行，建议逐批独立审批）

| 批次 | 必需真实验收 / 结果门 |
|---|---|
| A0 独立设计评审 | 明确原始事实保留/范围、审批正式新 marker 映射和逐 PRAGMA callsite 审查、确切 schema/codec manifest 与兼容计划，约束冻结版本和旧 EXE SHA，禁止未授权写；本稿不替代审批。 |
| A1 native B1 | 专项 cfg(test) 声明性 scratch，真实 Rust/SQLite 正确 resolver 完整事实只读 proof，坏/缺/未知/重复字段、chunk 顺序/范围/摘要、错误 source revision/owner/projection/codec 拒；B1 模型仅对照，至少一条可观察 RED→GREEN（既有行为可直接 GREEN）。 |
| A2 native B2 | 两真实合成 Account/Vault/MemberAuthority，合法同 origin readproof / restore mapping readproof，校验原 receipt 字节，不写产品 adoption；跨成员、不同 origin、伪 alias、重复 mapping、错误 scope/op digest、过期/撤权、UNKNOWN/CANCELLED 全拒或只读核账。B2 模型不能代替。 |
| A3 layout/codec | 审过的精确声明仅隔离 fixture，完整旧90 marker、所有新批准组合、所有扩展域变更保留 marker、unknown/partial/mixed/header/影子/旧marker新对象拒；旧 seq/raw/旧动作不退化。B4 test-only gap 须产品 gate 修复评审；真实 schema/marker 变更另授权。 |
| A4 archive/W12/old EXE | 最小合成的新布局 fixture 上新旧入口、Full/HealthOnly policy、旧 EXE 独立冻结实测、runtime OFF、正确/坏 manifest、跨 owner、W12 链接/来源、普通 exporter；逐文件/逻辑核验并保存失败时原字节。无旧 EXE 或正式 scope 审批，不通过。 |
| B1 唯一持久事务 | 仅另行批准后，在隔离真实 SQLCipher 成员新布局作首条合法 FIT 写；每个写入点、撤权前后、commit 不明、双连接、同源重导、旧动作、时间冲突、scope/batch/op、重开完整 replay 与 receipt 核账；默认 OFF 和旧域回归，Windows native 真运行。 |
| B2 独立恢复与读面 | 完整运动归档/restore/adoption 正负控/中断、W12、报告/日历/活动导出、普通记录互操作、拒旧 EXE，Windows 实测；不可用/不可验证则维持关闭，非 B1 自动放行。 |
| 后续 | Sport undo 与复杂选择、IPC/UI、Android/Windows 双端 wire、vendor 与真实设备、T05–T08 分别评审；不得由上述合成通过数推断。 |

验收产物：固定源码树与 blob/工具链/EXE 哈希、隔离 synthetic manifest、测试名单、退出码、原始日志、前后 marker/schema/layout、逐事件 seq/raw digest、事实/receipt/link/head 及原归档 proof、旧域回归、default OFF 注册/执行分别统计；Linux、Windows、Android、模型分别报告；no remote CI/no device/no release。无证据不判通过。

## 源码位置（均为基线，另注明分树）

- p1/core/src/lib.rs 333–383、401–435、493–627（schema/copy）
- p1/core/src/member_records.rs 7–27；cabinet_links.rs 102–145；ingest_ledger.rs 141–229、539–620（marker/ledger）
- p1/core/src/activity.rs 87–199、201–267、274–359；accounts_sport.rs 112–220、509–595、622+（legacy replay/readproof）
- p1/core/src/family_backup.rs（scope_v2/FMT2、member manifest 与恢复）；ordinary_export/temporal.rs 7–17；p4_weather/history/store/journal.rs 24–115
- p1/core/src/r3_delivery.rs 200–248、501–557；docs/sport/candidate.sql（仅草案）
- docs/sport/sd02-t03b-persistent-ref-design-20261230.md；B4 2b97404；B5 b848169（main 82bbc8e Android 静态路径行号参照 B5，未独立编译或设备复核）。

**本轮状态：设计可供独立评审，但 T04-A 尚未闭合。** Native B1/B2 尚未落地；正式 layout/marker 未分配；真实旧 Windows EXE 未测；W12/归档/正式 sport wire 未实现。禁止开始生产持久写、合并 main、CI、设备和日用版覆盖。
