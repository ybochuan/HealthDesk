# W-S1 / WA20–28 · W12 成员天气档案与私人备份、恢复专项落地审查

## 0. 基线与边界

- 文档冻结基线 `9854057874e4cc86f994a37ffc88f8069468fb50`（[§7 天气应用级服务账户方案](../28-E2天气应用级服务账户与气象代理改造方案.md#7-w12-成员档案与家庭备份迁移)），代码和 S0-C 契约核对基线 `47bee0a853de40c659a4610ed33b38bf1cd63d91`，详见 [共享策略与契约](README.md)、[独立设计复审](design-review-v1.md)。
- 用户 2026-12-26 明确批准统一应用级天气服务、家庭私人加密备份、明确接收方授权的跨账号恢复、保留来源署名、不公开再分发，并确认已取得相关许可。本方案落实这一产品方向；不把用户确认自动扩大为五家供应商、每一产品、每种存储或传输动作均有无条件许可。供应商的具体能力与证据仍逐项核验，S0-C 的全部生产策略仍为 deny/pending。
- 本文件为**源码审查及实施计划**，未执行新实现、测试、真实联网、生产部署、个人档案读取或 Windows 实机验证；未修改应用、现有 S0-C fixtures、共享进度或主线。下文接口、字段、测试均为拟定契约，不是现有能力。实际开发单独建立后续候选，先 RED，再实现，独立评审后验收；不把本审查或 S0-C fixture 自查写成 WA 通过。

目标：将 W12 的成员情境记录与公共天气显示、运行缓存、供应商账号分开，保住已经合法保存的历史原文和关联。合法且明确授权的完整私人备份/恢复可继续；没有天气许可时仍能**显式选择健康档案范围**，不会因此误删源库、旧备份，不会悄悄省略而显示“完整”。

## 1. 源码盘点与修复等级

以下严重性是针对按新产品要求开放 W12 的阻断级别；并非指已有默认关闭的生产功能已发生数据泄漏。

| 优先级 | 精确现状与冲突 | 改造决定 |
| --- | --- | --- |
| P0-1 | [history/store.rs](../../../p1/core/src/p4_weather/history/store.rs#L15-L109) 的 validate_projection 调用 check_policy，再调用当前 NativeOrigin::archival_rights；[journal.rs](../../../p1/core/src/p4_weather/history/store/journal.rs#L185-L205) verify_all 依赖该校验，而 [transfer.rs](../../../p1/core/src/p4_weather_history/transfer.rs#L167-L219) 在备份及恢复都调用 verify_all。撤销当前许可后，既有格式正确的历史也会被归为失败，阻断整个成员当前档的备份。 | **旧档结构/内容完整性**与**当前动作许可**拆开；当前许可不决定旧数据真伪。拒绝新动作，但保留原档。明确 healthOnly 不依赖天气的许可、署名或时效。 |
| P0-2 | [transfer.rs](../../../p1/core/src/p4_weather_history/transfer.rs#L9-L36) CopyIntent 仅 Backup/Restore、manifest v1 仅全域与天气摘要；[copy_guarded](../../../p1/core/src/p4_weather_history/transfer.rs#L210-L317) 从源到目标逐行复制全部四表；[lib.rs](../../../p1/core/src/lib.rs#L381-L414) 严格 same_layout，[共同 copier](../../../p1/core/src/lib.rs#L473-L581) 严格复建与验证。现有 [h43](../../../p1/core/src/p4_weather/history/closeout_tests.rs#L96-L151) 明确只证明撤权后旧 pre-W12 普通包仍可恢复，未实现当前档部分备份。 | 不允许全量失败后自动“保健康”裁切。新增强类型范围、受权计划、加密内清单 v2，复用四表精确 DDL，部分包写入空且禁用的 W12 骨架；严验核心数据，源库和旧包保持不动。 |
| P0-3 | [accounts.rs](../../../p1/core/src/accounts.rs#L685-L701) 单成员恢复仅验证已认证家庭菜单、文件口令；[check_known](../../../p1/core/src/p4_weather_history/transfer.rs#L385-L416) 找不到本账号回执即验包内 manifest；[family_backup.rs](../../../p1/core/src/family_backup.rs#L388-L441) 新账号恢复主要验证口令、外层摘要及新用户名。均未建立独立真实接收者证明和逐来源家庭迁移许可。 | 同账号恢复和授权家庭跨账号恢复分离；备份密码、同名、亲属标签、设备号、WebView boolean 均不是接收授权。先做源账号已认证所有者批准的本机新账号恢复候选；异机/外部不同账号没有原生可核实收件人授权时拒绝完整天气恢复。 |
| P0-4 | [native origin 与 Rights](../../../p1/core/src/p4_weather/history.rs#L77-L124) 只有 policy/terms/credit，真实五源均无 archival_rights；[freeze](../../../p1/core/src/p4_weather/history.rs#L126-L204) 与 [admitted](../../../p1/core/src/p4_weather/history.rs#L247-L255) 不区分 archiveNew/retainExisting/备份/家庭恢复等能力。 | S0-C 八能力与实际 native 判定一致；现有 fixture 生产者仅合成，不能把网关 resultId、签名、当前显示许可或旧缓存升级为 W12 保存许可。 |
| P1-5 | [family_backup.rs](../../../p1/core/src/family_backup.rs#L19-L41) Packed 与 Manifest 只记成员/密码/长度/hash/complete；[validate_manifest 协定](../../../p1/core/src/family_backup.rs#L70-L89) 要求 complete=true；[preview](../../../p1/core/src/family_backup.rs#L139-L142) 不显示每成员天气范围与省略。已有 unavailable 其他成员确认机制，不等于天气部分范围确认。 | family 外层 v2 每成员明确范围、内清单摘要、核心/W12覆盖情况；包结束/完整性与业务选定范围正交。独立展示未选成员、不可用成员，以及已选成员省略天气的区别。 |
| P1-6 | 单成员 [create_member](../../../p1/core/src/accounts.rs#L185-L238) 先提交注册再搬移已验证文件；[StageProof](../../../p1/core/src/p4_weather_history/transfer.rs#L418-L515) 确认字节/逻辑摘要、目标 member、固定 policy=1，没有新能力、范围/接收人批准及其权威时点；[staging.rs](../../../p1/core/src/staging.rs#L48-L87) 会在登录恢复已登记 stage。现有 guard 检查与实际提交是不同步骤。 | 保留已承诺事务和精确目录恢复能力；面向新供应商操作定义权威提交点，纳入许可代次、范围和接收者判定；禁止用恢复清理复活曾拒绝的任务。提交后合法完成的密文不得因迟到的锁定被误删，不交付旧会话结果。 |
| P1-7 | [runtime](../../../p1/core/src/p4_weather/history/runtime.rs#L303-L426) 与 [Page/Detail/Resolve](../../../p1/core/src/p4_weather/history/runtime.rs#L518-L563) 只按会员 session/启用与 view 处理，结构校验混杂现行许可。 [store.rs](../../../p1/core/src/p4_weather/history/store.rs#L38-L79) 固定深圳、时区和候选时间约束；[history.rs](../../../p1/core/src/p4_weather/history.rs#L390-L540) 的 synthetic_owner 固定合成来源。 | 真实历史另行实现受信原生 producer 并按实际产品/来源/观测语义验证；不要为了接入而删除合成校验、放宽时钟或把所有公共结果当历史。历史显示、读码、跨窗关联计数及新建关联同样要有适用许可且绑定成员/代次。 |
| P1-8 | [main.rs](../../../p1/core/src/main.rs#L551-L574)、[家庭 IPC](../../../p1/core/src/main.rs#L845-L869)、[Desk.vue](../../../p1/web/src/Desk.vue#L992-L999)、[Gate.vue](../../../p1/web/src/Gate.vue#L135) 和 [FamilyBackup.vue](../../../p1/web/src/FamilyBackup.vue#L41-L99) 只有旧备份、恢复入口和字符串/清单摘要回执。 | 扩展 native 预览和一次性授权计划，改造为明确选范围后确认，严格解析封闭枚举；设置中心校验结果也显示实际范围。缺权限解释原因，不将备份成功或校验成功等同于全量。 |

## 2. A：历史结构验证与当前动作许可

### A1. 两层独立验证

1. 保留当前 W12 可选精确四表结构、所有索引和约束，见 [p4_weather_history.rs](../../../p1/core/src/p4_weather_history.rs#L6-L104)。历史行的规范 JSON、旧版本、冗余索引、source_key、完整 digest、来源时间类型、时区/当地日、历史事件序列、容量与健康记录关联历史必须仍可校验。完整备份保持历史修订、作废、关联及历史 actor；不使用新政策改写旧记录。
2. 将历史来源分类为 knownHistoricalEvidence / unknownOrUnsupported 等内部结果；保留受信历史 policyId、termsVersion、署名规则及签发来源证据的闭合版本字典。历史值不能因现在撤权而自动变成坏库，也不能靠 payload 中的自报 policyId/署名证明过去获准。结构合法但来源未证实时，保留密文，不将其用于合法新归档、普通显示或再次分发。
3. 动态动作门使用当前受信策略（实际范围与历史来源版本、授权证据及期限匹配）。保持 [S0-C 策略注册表](policy-v1.json) 的 display、operationalCache、archiveNew、retainExisting、privateBackup、authorizedFamilyRestore、derivedExport、rawRedistribution 八项独立判断；有缺项、未确认、过期、策略修订不一致、证据不适用当前源产品时，该动作失败关闭。不能靠接入网关成功、免费额度、所谓同一家庭或用户意愿自动开放。
4. 当前不合法显示时，Page/Detail/Resolve、睡眠/运动反查及任何关联存在提示/数量都不应泄露被限制的来源或内容，采用明确的不可用状态与恰当的本地说明。已有成员档案保持不变；不以 revoked 为由删除密文，或自动用另一个源替换历史。旧版历史长期保留、受限展示与新传输是不同动作。
5. 保存仍要求 origin 权威、产品/来源时间语义、当前 archiveNew **与** retainExisting、明确本地成员确认、真实原生单次/限时封存收据，绑定成员代次、策略修订、冻结摘要、签发/过期时间；在实际写入、发布前复核。网关 receipt/resultId、签名、renderer 字段、缓存、批准过的旧包均不产生新保存凭据。参见 [history.rs](../../../p1/core/src/p4_weather/history.rs#L126-L204) 和 [runtime.rs](../../../p1/core/src/p4_weather/history/runtime.rs#L364-L408)。

### A2. 动作矩阵（最小可执行判定）

以下继承 S0-C [validate-fixtures.mjs](validate-fixtures.mjs#L234-L243)，实际 Rust 不能用合成 checker 或 UI 状态代替判定。

| 动作 | 最低门槛（此外现有 account/member guard、保护边界及数据正确性不变） |
| --- | --- |
| 公共显示 / 短期缓存 | display / operationalCache 独立允许，不建立 W12。 |
| 新成员快照 | archiveNew + retainExisting + 有效证据窗口 + 原生单次收据/当前确认，其他绑定如 A1。 |
| 读取已存历史 / 复查 | 历史结构证据与适用留存/展示策略；充分保护锁定、切换、撤权状态；未知或不允许则隔离并保留原件。 |
| 完整私人备份 Full | 所有将复制的天气来源（包括作废、历史修订和关联依赖）均满足 retainExisting + privateBackup、当前适用授权；加密、清单、署名、范围和原档保留全通过。一个源缺权即拒绝此范围。 |
| 同账号范围恢复 | 确切原来源账号与当前账号一致，显式选档，验证备份授权、当前 retainExisting/privateBackup 及相应恢复范围；新成员、新密钥、保持锁定，不复活原许可。 |
| 已授权家庭跨账号完整恢复 | 所有将复制的天气来源满足 retainExisting + authorizedFamilyRestore 及当前有证明的接收方授权，保真保署名；当前 archiveNew 不允许不等于禁止合法恢复原历史。 |
| 明确 healthOnly 备份 | 核心档案授权、显式范围、已知可信 schema、核心健康内容及文件加密/完整性验证、原档保留即可；天气源未知、许可过期、未确定署名等不得成为该模式的业务拒绝原因。 |
| 明确 healthOnly 恢复 | 另立契约，本方案新增；源为 Full 或 HealthOnly、目标必须显式 HealthOnly。先验来源包及核心完整性，不将此模式解释为完整恢复；不要求天气原始内容的再次复制许可，不输出原天气值。 |
| 普通导出/AI/手机同步/公开或无关方原始数据 | 本阶段全部拒绝 W12 原始 payload、来源记录批量输出或通过恢复迂回输出。以后 derivedExport 需独立许可和明确二次授权。 |

**重要边界**：健康范围不受天气业务授权缺失阻断，不等于允许绕过未知 SQLite 布局、缺失成员文件、整个加密包损坏、核心表损坏或未通过的密文认证。对这类冲突保持失败关闭，必要时另设计经授权的档案抢救；不能冒称标准备份/恢复成功。没有 W12 历史的普通成员不因增设天气策略被阻断。

## 3. B：范围化成员复制与元数据

### B1. Native 强类型合同（提案，不是现有 IPC）

```rust
// 示意：实际生命周期/所有权由实现确定，不把下列结构直接反序列化进授权路径。
enum RequestedScope { Full, HealthOnly }
enum IncludedWeather { NoWeatherPresent, Complete, OmittedByExplicitScope }
enum TransferPurpose {
    MemberBackup, FamilyBackup, SameAccountRestore, AuthorizedFamilyRestore,
    HealthOnlyRestore,
}
// 只有 native 校验器能建立；从 renderer 收到的只是意图，不是授权断言。
struct TransferPlan {
    operation_id: String,
    source: VerifiedSource,            // 原账号、备份/文件标识、选中成员和精确范围
    target: VerifiedTarget,            // 备份目标槽或已授权的新账号/成员映射、接收者证明
    requested_scope: RequestedScope,
    purpose: TransferPurpose,
    frozen_manifest_digest: String,
    policy_evidence: PolicyFence,      // 每源产品/能力/适用历史证据/修订/截止时间
    session_fence: SessionFence,       // account / member / principal / session / generation
    expires_at: MonotonicDeadline,
}
```

在当前 [CopyIntent](../../../p1/core/src/p4_weather_history/transfer.rs#L9-L22) 中携带经过 native 校验的计划；不接受任意 scope、recipientAuthorized 布尔或任意文件/账户 ID 作为批准。旧调用如果不提供范围只能按严格 Full 处理；若该范围不再可用，返回可解释的拒绝与明确可选范围，不自动发起部分备份。UI 修改选择、目标、范围、源文件/摘要、成员名册、当前许可修订或锁定后，原计划失效；执行需要短时且一次性 handle，重复提交不得产生第二个文件或账号，不盲重试未知结果。

### B2. Full（完整选定范围）

- 仍通过原 copier 对源读取事务、trusted DDL、域级校验、目标新密文、复读、文件摘要与发布进行完整证明。每一个被选择的成员必须全部合格；未选成员仍不打开。共享药箱继续按账户域唯一一份，单成员恢复不改共享柜。
- 完整模式保留 W12 的全部历史 payload 字节、原来源标识/署名/时间/修订、稳定 source_key、行摘要、作废状态、关联历史与事件。不可按当前许可只抽掉少量条目却称 Full；选择部分范围必须显式 healthOnly，首批不增加按供应商裁切。
- [transfer.rs::domains](../../../p1/core/src/p4_weather_history/transfer.rs#L78-L161) 原有 typed-cell 逻辑摘要忽略物理插入顺序；完整模式对原规则、精确布局、核心+W12域计数和摘要保持等价证明（恢复后仅允许既有明示转换，如 reminders/W12 disable 和已审计的身份恢复）。不因新权限方案取消旧清单篡改、缺域、触发器等负控。

### B3. HealthOnly（不包含本次 W12 内容）

最低侵入实现：在源已经具有**精确已知** W12 四表布局时，临时新库执行 native `p4_weather_history::create`，形成 settings 初始 disabled、revision=1 的空骨架（weather_history / weather_context_link / weather_history_event 全部零行，备份阶段 settings 加内清单）。这样保留严格布局比较和现有 stage 验证机制，又不复制任何天气原始值、来源记录、关联或审计事件。源没有 W12 时，不必为普通成员强造 W12；其覆盖为 NoWeatherPresent。注意：W12 骨架空、未开启，与“有历史但当前被许可隔离”是两种不同状态。

- 不动态 DROP 源表、清理原件或改变原 W12 journal；不复制链接 ID、地点、历史天气 payload 或原件摘要到普通明文回执。来源保留路径只向当前有权限的源所有者在本机解释，授权接收方仅看明确遗漏范围与理由。
- B3 数据拷贝应使用**确切允许的核心表集合**和固定健康域 copier，不能把任意 `weather_*` 前缀过滤后宣称健康完整。复用同样的 `same_layout`、`verify`、报告原件检查、私密文件检查、健康域读回一致、加密及 guard；天气内容可跳过动作权限和语义复验，但认证、已知布局及必要的源清单约束不跳过。不可借部分模式导入未知表。
- 若源为已存在的 Full 备份而需 HealthOnlyRestore，先验证原包认证、成员身份、已知 layout、源 manifest、核心摘要/包文件摘要及外层完整集合，再由同样的明确确认计划写空 W12 骨架的目标。对旧 v1 全域摘要，如需读原始单元计算受保护的逻辑摘要，仅 native 内部有界读，不解析为可显示的天气值、不输出、不保存到新库；缺失天气授权不应使该结构核对失败。保持源包不变。源为 HealthOnly 则仍只能确认目标范围为 HealthOnly（不可将零行骨架当“原天气完整”）。
- 既有旧正常文件可以保持 v1 格式，由严格 v1 reader 按原 contract 解析；不降低 unknown-field/版本校验，不把无新范围字段的旧包推断成新接收授权。新包 preview 和目标恢复审计保留省略原因、选定范围、来源包 lineage；下一次备份最多宣称“当前已选档案范围完整”，绝不能追认被省略的原 W12 已整档恢复。日后 W12 合法新保存，与旧数据缺失区分。

### B4. 清单 v2、校验与兼容（建议）

保留现有 SQLCipher 及负责原生生成清单的表结构，不从外层文件读取任意 SQL。冻结新格式后再编码：

| 位置 | v2 字段及校验建议 |
| --- | --- |
| 成员内清单 | `version=2`、sourceAccount/Member、backupId/family、created/schemaVersion、requestedScope、includedWeather、omissionReason（封闭枚举，无值/精确轨迹）、coreDomains+coreDigest、includedWeatherDomains+digest（完整复制或可验证的空骨架）、includedDomains/memberDigest、受保护 provenance/许可证据摘要（仅获准复制范围）。源快照与目标均复读；不存在的域必须显式 NoWeatherPresent，W12 省略必须为空骨架且禁用。 |
| 账户备份回执 | 在 [record_backup](../../../p1/core/src/p4_weather_history/transfer.rs#L359-L384) 既有绑定基础上，持久化真实范围、内清单 hash、精确已加密文件 hash、账号/成员和操作标识。回执写失败不发布可见包；普通成功日志失败按原规则处理，不复制第二份。设置核验给出真实通过的范围，而不是显示“已验天气完整”。 |
| Family 外层 | 新格式标记与**按格式**摘要域分隔；[旧 FMT 与 fingerprint](../../../p1/core/src/family_backup.rs#L14-L41) 不自动混认。Packed 每个成员包含内清单摘要/无W12标识、requestedScope/includedWeather、文件大小和 SHA-256 等；验证 exact selected set、每份密文、顺序、chunk 总数/尾标记、共享柜摘要；complete 仍证明封装未缺件，不表达业务范围完整。所选部分范围/缺失其他成员不是整个家庭档案全量。 |
| 恢复 StageProof | 在既有 `source,file,logical,member` 上增加 source/target account+member 映射、scope/coverage、plan+许可版本/合法提交回执绑定；目标若局部，证明确切核心摘要及 W12 空禁用；若完整，验证合法历史和应保留内容的期望逻辑摘要。清单/证据字段须有上限、严格版本、相互一致，未知版本拒绝。 |

可采用按成员标注不同覆盖的家庭包，但首批更简单且不易误操作的 UI 默认采用一个全局选择（Full 或 HealthOnly）；后续若支持逐成员混合范围，每一项同样显示和明确确认，未授权成员绝不能被暗中选中或被统计。

## 4. C：用户流程和接收方授权

### C1. 统一接口分离预览与执行

建议在旧字符串返回接口之外冻结新 DTO（此处名称建议，现有调用点见第1节）：

- `prepare_member_backup / prepare_family_backup`：输入意图（已解锁成员/家庭菜单会话、选择列表、请求范围），native 返回有界 plan handle、允许范围/拒绝原因、拟省略说明、已选/未选/明确不可用成员及当前文件保留提醒。绝不为预览打开未选档案或返回真实天气明细。预览不产生备份或延长 session。
- `confirm_member_backup / confirm_family_backup`：确认已冻结计划和独立备份口令；native 再核同一选择、同一 scope、实时 guard/策略、源当前状态；返回已实际发布的备份 ID 和实际范围。取消、切档、超时、许可变化、输入修改时停止。不能在 UI 捕获 Full 错误后直接重试 healthOnly。
- `preview_member_restore / preview_family_restore`：独立认证备份包并展示 manifest scope、源账号的可核对标识、选定目标范围、来源署名保留提示、遗漏及禁止输出说明。不输出原件、天气 payload 或私密模块原文。再由已认证 owner 准备目标/受权计划，明确确认后调用 `confirm_*_restore`；执行以计划绑定的目标与范围为准，而非 UI 自报 trusted。已省略 W12 的包不得在恢复选择页提供 Full 原档案选项。
- 设置中心“查看/验证备份”只校验对应内容范围，可单列“包完整、天气未包含”或“天气权限暂不能再次复制”。验证包完整不是向任意接收者授权恢复，也不是上传/导出。

`add_member(role=restore)` 兼容路由需确定：旧默认只完整且必须通过现有+新增判定。普通无 W12 档案的合法恢复继续按原契约；旧 W12 包未获新型接收证明时不得自动变为完整跨账号迁移。本阶段不增加原始天气下载、第三方接收或恢复到指定已存在档案的覆盖接口。

### C2. 真接收者证明不是备份密码

- **同账号**：当前真实 authenticated account 与包内源 account 一致，独立完成菜单确认、备份口令、真实目标成员创建范围。在该账号的旧回执绑定中校验来源；没有回执的外来包不是既有已批准备份。以现有安全的普通健康恢复流程处理合法核心范围，不据此给予天气转移权。
- **本机新账号**（首批可实施合成候选）：当前是经过认证的源所有者并实际拥有源档案；源账号明示将 exact backup/成员映射/范围恢复为该目标新账号；native 冻结新的目标帐号创建上下文与一次性授权，绑定源包摘要、目标规范登录名、新 accountId/memberId 或不可重放的 native 分配句柄及政策代次；创建时目标路径必须不存在。保留新账号注册密钥/新随机 ID，不把用户名本身当接收者凭据；目标用户按新账号口令完成首次登录。
- **跨设备/外部不同账号**（单独后续阶段）：需要源 owner 明确批准、可由 native 核验的接收方身份持有证明，以及可核实的一次性 recipient grant。授权需绑定源 backup/manifest、接收方控制的真实身份/设备密钥或其它可信证明、准确范围和成员映射、用途、到期与撤销状态。具体可信登记及钥匙交换方案必须另做实施/实机与安全评审。本批没有该证明时不能用同名、所谓同家庭、操作方账号、设备号、包密码或新用户名冒充；完整天气恢复保持关闭。若合法核心备份/恢复已得到相应授权，可明确选择 healthOnly，不读或输出未授权天气。
- 每个新成员新随机 memberId 和新档案秘密，新账号/主体 ID 全新。健康记录原稳定 ID、时间与 W12 内部关联引用可在同份新成员档案中随完整快照保真复制；不得按昵称、关系或跨成员记录 ID 自行拼接来源。成员身份映射只作为恢复审计 provenance，不构成访问/同步授权。共享柜仍由独立账户域管理；私密内容封装保留原独立凭据、恢复后锁定。
- 不复制旧网络授权、设备绑定、配对凭据、临时 token、原生收据、供应商密钥、公共缓存、隐私/联网设置或旧 AI/移动许可；W12 与提醒关闭，任何新启用由新账号/成员重新明确授权。恢复成功不自动登录、不自动追加网络任务。

## 5. D：事务、提交点与失败语义

**复用既有安全框架，不新增绕过路径。** [lib.rs::copy_verified_with_policy](../../../p1/core/src/lib.rs#L473-L581) 已用源 snapshot、固定 domain copier、目标事务和重开检查；[family_backup.rs::backup](../../../p1/core/src/family_backup.rs#L158-L214) 用账户事务及已选成员独占非阻塞 lease、per-member ciphertext、外层 chunk 摘要；[family restore](../../../p1/core/src/family_backup.rs#L388-L469) 在临时新目录完整校验后 no-replace 发布，并记录成员真实 ID remap。

- **授权栅栏**：当前 [access_context.rs](../../../p1/core/src/access_context.rs) 与 W12 guard 是会话校验机制；外部供应商策略读两次不意味着与 SQLite 提交/文件发布具有共同线性化点。正式实现需定义单一适当的 native 权威许可代次/事务 fence（或具证明的不可变授权快照与串行化撤权机制）；重新核准动作、真实接收授权、scope、证据有效期与代次。在提交/发布边界串行化撤权判定，测试两个顺序，不依赖裸时间戳或 WebView 标志。尚未具备权威同步时，禁止真实源/接收者路径开放。
- **备份**：写入新临时文件；边界上反复检查 guard、生效授权、源记录/范围，SQL 密文认证、清单完整集合、核心与声明的天气范围逐项复验、文件同步、不可覆盖目标、发布前授权。旧包与原档只读。错误口令、未知/撤销许可、过期、目标已存在、损坏、空间不足、中断、源变化一律不发布坏副本。Full 未获准，只有用户重新选择及批准 healthOnly 才能另发起新计划。
- **单成员恢复**：保留已登记文件阶段与 `member.w12-stage` 绑定机制；必须定义“授权合法提交点”究竟是否为登记事务还是最终文件发布。若登记提交作为合法提交点，随后精确原子文件搬移只完成已合法承诺且有持久证明的密文，不算重开旧许可；锁定/授权撤销后不得返回旧会话结果。若政策要求发布前动态许可仍有效，未发布阶段必须重新按权威栅栏复验，失败保持封存/待协调，不能推定未来登录自动批准。切勿在两个定义间混用。提交前失败不登记可用成员。恢复阶段只清理归属可证实且未承诺的自身暂存对象；旧源包、用户原档以及已合法提交的记录不可被清理器删除。
- **家庭恢复**：冻结 exact selected 集合、个人/共享柜范围及内外摘要，所有选中成员写新临时账户目录，验证完整文件集合（不只是白名单子集）、密文、manifest、作用域、来源、健康关联和目标账号/成员映射；实际 publish_dir 前经过权威授权判定，无已存在目标覆盖。提交后若系统锁定/撤权，保留已完整合法发布的账号，不交付晚到结果，不重复恢复。
- **恢复后**：重新打开新账号验证目标档案锁定、没有复活授权。进一步用户独立登录/解锁后才做逐域/逐字节比对，两个阶段不能混作一项。审计保存真实已实施范围及源目标关系，不复制源角色权限。记录结果成功/失败/不可确定时，回查操作 ID、文件/注册状态、manifest 而非自动重放。

## 6. E：RED 与验收拆解（均待执行）

在隔离 synthetic SQLCipher 档案、合成权利字典与假接收者夹具中先写真实负控再实施。源策略、时间、进程故障及授权变化只通过受限测试 hook；禁止生产 credentials 或真实业务档案作为用例。C 的合成场景表目前只含 healthOnlyBackup，需另冻结 healthOnlyRestore 的正负样例、无天气/空骨架/完整末尾清单区别；同步 A/B/C fixture 修订与验证，不直接修改当前 S0 wire-v1。

| WA 样例 | 关键 RED / GREEN 断言 | 实际测试触点 |
| --- | --- | --- |
| WA20 / 28 权利分离 | 撤销当前 archiveNew/privateBackup/familyRestore 时仍保留源密文及历史读权限按各能力独立判断；缓存清理前后 W12/核心/共享柜/AI/参考库及旧包摘要相等；不能因仅显示许可获得其他操作。 | W12 h43、缓存清理、设备设置、策略隔离测试；分不同供应商和历史版本单独撤权；旧权限状态不由内容恢复。 |
| WA21 原生收据 | 网关结果ID、客户端构造、旧代次、跨成员、过期、重复收据/移交、当前许可失效均拒绝保存，实际写入0；完整历史恢复不产生新保存凭据。 | [history.rs](../../../p1/core/src/p4_weather/history.rs) 既有保存/时钟/确认负控及跨发布栅栏测试；后续真正 broker 受信 native producer 单独验收。 |
| WA22 成员隔离 | 两成员相同天气事实各自明确确认；仅本成员稳定源键去重、旧历史修订及作废均保留；A/B/A切换、迟到结果、反向关联/条数不跨档泄漏；许可撤销后不可用项不能从 health link 反查。 | journal/runtime/history closeout 测试，真实来源尚未开放。 |
| WA23 完整成员备份 | 合成已准入 full 保存同份成员天气原文、原署名、历史和关联，先验证成功的密文包与回执，再独立解锁新成员逐字节比对；关闭 W12/提醒，不携旧授权。v1旧包严格解析；损坏/篡改 source/scope/manifest 覆盖。 | [history.rs](../../../p1/core/src/p4_weather/history.rs) 既有成员复制与回执故障、[transfer.rs](../../../p1/core/src/p4_weather_history/transfer.rs) 测试补充。 |
| WA24 授权家庭完整恢复 | 两成员不同历史与作废记录、私密凭据和一份共享柜；合法源owner批准本机新账号及 exact 映射 → 先验证新账号锁定 → 独立登录逐域核对。错成员、伪造接收者、同名、不同账号仅有包密码、未选成员、共享柜重复、scope修改及复活权限全部拒绝。真实跨设备收件人证明另验，不由合成结论代替。 | [family_backup_tests.rs](../../../p1/core/src/family_backup_tests.rs)、[account_lifecycle_tests.rs](../../../p1/core/src/account_lifecycle_tests.rs)，现有成员隔离、身份重映射与授权回归持续。 |
| WA25 明确健康范围 | h43 保留“撤权后 Full 失败、既有普通旧包可恢复”原断言；新增**当前**含W12档案选择 HealthOnly 成功，单成员/家庭、未知源/旧署名/过期许可均不阻健康域；原本机源与原完整包逐字节不变。新包三张内容表零行、内清单与外层明确省略，审计/界面拒绝“完整”；从已存在 Full 包显式 HealthOnlyRestore 成功，从 HealthOnly 包误选 Full/篡改 scope/夹带天气内容均拒绝。损坏整个包或核心缺失不得靠部分范围绕过。 | h43、成员/Families copier、manifest v1/v2、UI确认/取消/双语、设置备份核验；需要真实 RED 后改造，不只增加假布尔样例。 |
| WA26 发布边界 | 缺件、密文/摘要/清单损坏、额外目标目录/sidecar、disk-full、三处进程中断（写入中/校验后/已登记或发布）、策略及接收人撤销在合法提交点两侧、成员切换、已存在目标；失败无损源和原备份，合法完成仅一次，受保护半成品不泄露也不误删其他文件。 | [recovery_tests.rs](../../../p1/core/src/recovery_tests.rs)、family_backup_tests 等已有注入扩展；check_stage/registered 必须覆盖 scope、许可代次与收件人绑定。 |
| WA27 非法天气输出 | 使用实际合成成员历史中的唯一标记进行负控，普通健康导出、AI、手机提交/回执、诊断、无关账户、恢复预览/回执、批量接口均无原天气 payload、私密关联值及原始来源内容；合法加密完整包只能由该私有恢复路径访问。 | [h41_egress_tests.rs](../../../p1/core/src/h41_egress_tests.rs) 已有标记基线，扩展部分包、恢复与权限提示检查。 |

每项保留 checkout SHA/测试环境/独立合成数据说明、命令与退出码、真实断言、原/目标摘要或零副作用证据（不记录真实秘密/个人值）、差异与失败说明。实际 Win11/Win10/WebView2、系统锁屏/休眠、真实来源权益及接收者证明须按 [验收台账](acceptance-v1.json) WA29–36 单列，不能由 Linux 合成替代。

## 7. 开发批次、独立提交及准入

| 批次 | 责任域和最小交付 | 前置/接受条件 |
| --- | --- | --- |
| WS1-W12-A | 原生历史结构验证与当前能力分离、保留历史证据、合成逐能力撤销；不打开任何真实源。 | 先 h43/WA20/28 RED，结构完整性、受限读取和新保存未授权负控通过；既有来源/时钟/关联负控不削弱。 |
| WS1-W12-B | TransferPlan / Full / HealthOnly 范围化成员 copier、严格成员清单 v2、scope 骨架、healthOnlyRestore 独立合同与旧读取、设置核验结果。 | A通过；WA23/25+v1兼容、密文/布局/核心与空天气摘要负控。C另冻结 healthOnlyRestore fixtures 后实现。 |
| WS1-W12-C | 账户/家庭外层 per-member scope、源 owner 本机新账号批准及 remap、内外清单摘要和一份共享柜；完整跨设备默认关闭。 | B通过；WA24精确成员与接收者，旧私密/联网/绑定/临时授权不复活；并行可做 UI 契约原型但不能冒称 native 已实现。 |
| WS1-W12-D | 明确合法提交点、权威政策 fence、StageProof/注册恢复、失败注入与交付；本地 native 与 UI 完整接通。 | C通过；WA26两个权威胜序、三处中断、未知结果、原/备份不变；WA27实际外送负控。 |
| WS1-W12-E | 独立全树复审、所有相关 Rust 及前端/设置/家庭/私密/P5 回归、真实 Windows 候选验收计划；身份/供应商合规/部署分开。 | WA20–28 仅在实际用例达到时记录 passed；真实宿主/许可/跨设备接收者、实际源运行仍需独立证据与用户具体授权。 |

本文件只为后续独立开发候选，避免与当前 S0 共享 wire、broker 与 native runtime 候选抢改档案文件。合成准入不启用任何真实天气归档权限，不变更现有业务数据，也不代表真实供方许可、商业部署或正式开放。后续实施才按 [AGENTS.md](../../../AGENTS.md) 更新进度、契约、验收账本及必要的错误码注册/中英文可解释状态；本轮不预先登记未实现能力或通过记录。
