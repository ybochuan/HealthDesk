# W-S3-B1 · 备份/恢复范围合同与 Full 前置拒绝（闭锁候选）

基线 `79b6f1a9ae15998bc8338dd2b1ba36f7dd4951da`（[S3-A 历史完整性/动作门证据](w12-integrity-s3a-evidence.md)），设计根基 `1cd42b9849488c9a17abb1dfcff5e6c86b6c56c1` [W12 §3–7](https://github.com/ybochuan/HealthDesk/blob/1cd42b9849488c9a17abb1dfcff5e6c86b6c56c1/docs/p4/weather-service/w12-transfer-review-v1.md)。本轮为 B1 受限工程前置，**不是 HealthOnly 已实现、真实接收方已核验或商业/供应商权限开放**。仅程序自有合成账号、启用已有隔离测试权限及临时 SQLCipher 文件；无真实资料、外部请求、安装、主线合并。

## 1. 从真实代码明确的当前边界

- `p1/core/src/lib.rs::copy_verified_with_policy` 的旧逻辑发现 W12 reserved layout 才检验 Restore/Backup 意图，普通档案的错 typed mode 被忽略；W12 `transfer::copy_guarded` 在通用 copier 已创建目标密文并拷贝健康域之后才执行当前 Full weather 权限和恢复 manifest 校验。没有产生发布回执不等于未创建/写入目标。不改变外层暂存/清理策略，将这些已知拒绝前移到通用 copier 创建目标数据库之前。
- `transfer::Manifest` v1 含 source_account/member/backup_id/family/created/schema_version/全域 typed-cell digest 及 W12 digest，无 requestedScope、覆盖/遗漏和接收者授权；`verify_backup/check_known` 仍为只读完整性校验，`record_backup` 才将 exact 文件与 manifest hash 持久绑定。`StageProof` v1 绑定固定 policy=1、源 manifest、文件/逻辑摘要和目标成员，无 scope/合法提交许可/接收方映射。此批不把旧证明重新解释为部分备份，也不更改持久格式。
- Family v1 `Packed` 每份只含原成员、加密 archive_key、文件长度/哈希，`family_manifest.complete` 描述封包完整；`family_backup::backup` 冻结选中成员 lease/账户元数据并复制一份共享药箱，`restore` 创建全新账号成员然后逐份通过统一 copier/StageProof，再 exact directory publish。旧缺成员确认不是“省略某成员天气”，外层不得声称部分成员内容完整。当前保留全部这些边界。
- W12 可选四表由 `p4_weather_history::layout/create` 比对固定 DDL/索引/列约束。现行 `domains` 按 typed cells 扫描封包全部表；`same_layout` 与核心 copier 只允许受控重建。普通 Session/export/AI/R3 不应直接拿到天气 payload 或恢复验证里的明文事实。S3-A 观察到通用 writer 接收 renderer 任意 rows 的既有风险另属 WA27，本轮不扩改导出。
- 单成员 `create_member` 仍先登记后发布；家庭 `check_stage` 在最终 publish 前。S3-D 的合法提交点/动态策略与接收者权威 fence 尚未实现，不放宽这些现有动态动作门。

## 2. 本轮工程合同

`RequestedScope::{Full,HealthOnly}` 是封闭意图（没有 Default）。既有 member backup、family backup、member restore、family restore 四个实际调用点显式 `Full`；低层普通旧 `intent=None` 仅用于已知原有非 W12 路径（不代表 HealthOnly，随后仍执行严格完整性与核心布局检查）。

保留一份独立的 v2 意图解析器（**尚无注册 IPC/生产设置入口**）：

```json
{"schemaVersion":2,"requestedScope":"full"}
{"schemaVersion":2,"requestedScope":"healthOnly"}
```

精确 256 bytes 上限、schemaVersion=2、required requestedScope，严格拒绝未知版本、缺字段、重复字段、null、错误大小写、额外字段（包括 recipientAuthorized、includeWeather、targetAccount 等授权/目标主张）。解析只产生请求意图，**不**产生 native member/account 权威、源/目标证明、许可或可复用 handle。现有外部调用 schema 不增加字段，不接受旧 payload 默默进入新范围；旧已有原生路径保持 Full。

`CopyIntent::Backup / Restore` 必须显式携带 scope；同一 `Transaction` 上 `transfer::preflight` 在目标文件创建/写入前校验当前 mode、身份 ID 形态、scope；HealthOnly Backup 与 `Restore(scope=HealthOnly)`（HealthOnlyRestore）始终 `internal.unavailable`，既不尝试普通 copier、不写空备份、也不自动改 Full。W12 Full 还需精确已知 layout、正确 archive_kind（当前档案备份/原有包恢复）、已审核当前权限及 Restore v1 manifest 的来源身份/完整性与新目标成员 ID。仅此构造内部 `PreparedFullCopy`（绑定实际 source read transaction，私有字段、无 serde 或对外 handle）。`copy_guarded/verify_output` 只消费此受检类型，仍重复原 Full 动作/源 manifest 及发布、StageProof 校验。普通无 W12 仍要经过原核心全域 verify/same_layout，None 不是部分成功或未知 schema 放行。

此次不注册新错误码；无法实现的明确 scope 返回现有 `internal.unavailable`，不混同结构非法或“已备份成功”；Scope UI 必须待后续有安全实现和清晰说明后接入。

## 3. 后续 B2/B3/C/D 完整落地契约（**设计，当前未实现**）

### 3.1 三层源核验和范围复制

1. 验源文件认证、cipher/SQLite 完整性、确切 schema 和核心表集合；备份来源还须严格按 v1/v2 分流核对 manifest、typed-cell digests、文件/外层 hash/size/chunk/结束标记。错误口令、缺表/未知表、布局漂移、核心损坏、包原摘要不匹配均拒绝，禁止范围模式被当数据抢救。
2. Full 还需每个实际将复制的天气历史来源（包含历史修订、作废和关联依赖）的已受信证据及当前 FULL 转移动作授权；同号/不同接收方未核实仍不得打开真实来源。源无 W12 group 不加天气授权门。
3. HealthOnly 的业务许可仅需实际账户/成员核心档案权限+显式 scope；weather 源未知、当前撤权、过期署名不阻业务，但不跳过上面的整体认证/清单与必须的 typed-cell hash。v1 已存在 Full 包做 HealthOnlyRestore 时，可在 native 内有界计算原天气单元的 hash 来核原全域 manifest，**不要调用要求已知 weather 历史证据的 Full 语义或复制/展示天气值**。现有 `manifest` 内的 `journal::verify_all` 等应再分成原始认证/核心与 Full 天气语义两条调用路径；本批没有绕过该函数。
4. 固定核心白名单（依据当前 schema/migrated version，由各原生 copier 逐表清单产生；包括报告原件、私密封装、日常/睡眠/运动/药箱引用及既有账本）而非 weather_* 前缀黑名单。用原 `copy_verified_with_policy` 核心域重建、校验、源/目标一致性、cipher/附表验证；native 仅传受检 source/target，不提供任意表名/SQL。新 HealthOnly 目标若源有 W12 精确四表，可用 `create` 产生 **disabled / revision 1** 空骨架：三个内容/关联/事件表必须 0 行，不带原 source_key、天气值、引用、actor、地点、历史修订/作废、来源原件或计数。禁止写原库、删原 W12 或重写旧包。核心与共享柜仍正确，单成员恢复不回滚共享柜。

### 3.2 版本、覆盖与加密清单

- 严格 v1 reader 不放宽、保持原 Full 恢复和旧无 W12包。只要原 v1 包来自未知接收方，校验成功不授予 Full 天气转移。明确 `HealthOnlyRestore` 是源已存在 Full → 目标精确 HealthOnly 的另立动作，非 Full 失败自动重试；源 v2 HealthOnly 不能误选 Full。
- v2 结构在新版本严格分流，`requestedScope`（Full/HealthOnly）、`includedWeather`（NoWeatherPresent/Complete/OmittedByExplicitScope）、受限 `omissionReason`、source/backup/account/member、选定核心域摘要、实际包含域摘要及包版本，强制字段一致性。NoWeatherPresent 仅源真正没有 W12 域或历史来源清单明确无天气，不能将曾有 W12/先前省略的空骨架改称源完整；HealthOnly 且源有 W12/已省略 lineage 必须标 OmittedByExplicitScope 并验证三张内容表全空、初始 disabled。v2 Full 不能带 omission 标记。
- **尚待冻结的关键持久位置决定**：有 W12 的内包可复用加密 `weather_history_settings_v1.backup_manifest` 承载严格 v2；只有核心且无 W12 的包也要保存用户显式 scope（否则空普通备份不能区分原 Full/HealthOnly）。建议下一批统一采用**确切已知、仅归档包**的 member scope-v2 manifest/header 表作所有 v2 包的作用域权威；W12 存在时内外 manifest 必须一致，或采用一份统一 header + 现有 registered StageProof 互相绑定。该新表需单独冻结 DDL、格式标记及预期目标布局，`same_layout` 必须按原生精确目标集合验证，不能按泛前缀过滤或执行源 SQL。不得在 live 健康库创建它/将 backup_manifest 循环纳入自身 hash。可选更保守先仅支持“有 W12 的包”用既有 4 表 header，源无 W12 的新 scope 路线继续拒绝；两种不可混认。本批不抢先实现任一未冻结格式。
- 来源原始 Full 文件/全域摘要只进入经过 native 核对的**源侧确认计划与受保护审计**。HealthOnly 接收包保留选定且实际包含核心域摘要、受保护 lineage/opaque 操作 ID 和明确遗漏，但不带被省略天气源或天气原件 digest、count、ID、关联、actor 这类未授权内容/可跨人关联侧信道；来源 Full 包原 bytes/核心/天气全部保持。不以缺天气权限记录或传送天气原始摘要。
- Family 外层 v2 每成员准确 scope/coverage、密文 size/hash、内部清单摘要、原/目标成员映射、精确所选集合与一份柜；`complete` 只表封包完整，不表达未选成员或成员天气完整。每个已选且需省略天气必须明确显示；未选档案不打开、没有天气内容/计数外泄。主账户选择/单成员恢复均不能借范围操作抹柜或重复柜。
- 恢复后账户事件/StageProof v2 持久保存真实实际 scope/覆盖/旧包 lineage、Core/包含域预期逻辑摘要及合法提交 proof，旧源包/原档不变；目标 scope 没有授权遗留，W12/提醒禁用，私密独立凭据保持锁定；已遗漏的历史日后可建立新记录但不能宣称原天气恢复完整。

### 3.3 显式确认和权限证明

Future native `prepare_*` 返回短时、一次性、源账户/成员/目标/selected set/业务 scope/实际文件与 digest/当前授权代次/MONO期限绑定的意图计划，仅受权 source owner 及确切 scope/真正接收方规则能确认；任何源/范围/目标/切人/锁/撤权/版本变化立即失效。新的跨账号完整天气恢复另做真实接收者授予和认证；已受信核心私密恢复/明确 HealthOnly 不需要复制天气的权利，但仍须依据现有核心所有者授权/账户菜单/备份密码，以及新的明确 scope。绝不接受 renderer 自报 recipientAuthorized、同名、关系、一次密码当身份。当前不注册新 prepare/confirm IPC 或默认改变业务路径。

B2：冻结 v2 内清单及 source/core/copied layout digest，先用 actual SQLCipher source/target 小样本证明完整与明确 HealthOnly（无天气原件/关联/审计、含核心报告/私密原件、既有 Full 源/旧文件不变）。B3：v2 per-member 家庭封装、明示范围预览/确认、共享柜一次及旧 v1 backward compatibility。C/D：权威接收条件、可撤销/一次性 native 计划、真实提交线性化点与中断 proof、UI一致文案。每批先 RED 再 GREEN，不通过一项就保留 B1 的 HealthOnly unavailable；不得以本稿代替实际完整发布验收。

## 4. 实际 B1 RED → GREEN（第一轮保全证据）

- 精确 `79b6f1a9ae15998bc8338dd2b1ba36f7dd4951da` 独立Git工作树。复用经过 A 核实的官方 Rust 1.101.0 和原锁版本，仅复制自己的 CARGO target 至全新独立目录，无共享写入。Linux core-only 真实 SQLCipher 副本：同 A 排除 Tauri、rapidocr-core/tauri-build、构建脚本和 1 个独立 OCR 引擎测试，lib.rs 两行 OCR 入口仅在该临时副本删去；本候选的实际 lib.rs 修改与副本（去掉确切2行OCR）逐字节相等。保留原 Cargo.lock 所有选中版本/checksum、bundled SQLCipher、系统OpenSSL 3.5.10。无测试 mock 取代实际库/成员/备份；未尝试产品完整 GUI/OCR 或 Windows。
- 实际原始 **RED 0/3，exit101**：只新增三条对原版真实 copier 的负控，`cargo test --locked --offline --manifest-path <隔离副本>/p1/core/Cargo.toml --lib w12_s3b_ -- --test-threads=1`。普通成员错 Restore intent 返回 Ok、期待 schemaUnsupported（line459）；Full 取消 backup 权限虽错误返回但已创建目标 SQLCipher（line487）；live 误当 Full 恢复也创建目标（line512）。39.87s编译，2.90s测试。原始日志 SHA256 `875e7afc30ef076e4788eb5cef9a43373e04d24fc496b7a809f4714c08a07c0e`。
- 实际 **GREEN 5/5，exit0**：同步上述五个实际修改文件（其中 lib.rs 仅临时副本按 A 剔除 OCR 两行），相同命令执行，0失败/忽略、618过滤，28.67s编译，4.23s测试。上述三条原始问题修复，另两条严格 v2 请求/危险 HealthOnly 拒绝、真实旧 v1 兼容。实际验证普通、有效 W12 当前档案、已认证旧 Full 包的 member/family Backup 与 Restore 明确 HealthOnly 全部不创建目标、不静默降级及源字节不变；普通显式 Full 真正重建成功，旧 v1 无 scope 可核验、加未登记 scope 字段即拒绝恢复，而旧包原字节不变。日志 SHA256 `478e0b280536afd3b51d125c3fe7eed26b81dacb1927ce5f5b3255d659e77965`。
- `git diff --check` exit0。公共错误码检查实为 exit1：唯一差异是新合成测试非错误字面量实例计数 1426→1428；没有新错误码/类别/新增旧串。按分工不擅自改公共注册表、同步测量白名单或扫描逻辑；S2/Q等最终整合按实际合并源码运行 `--sync` 与 `--check`。
- 保全当前真实 GREEN 源码/证据后仍需实际扩展回归；不预报尚未运行的结果、不标 WA25 通过、未合 main。S3-B2/v2加密真实 HealthOnly 写入或恢复、接收者证明、完整发布线性化点及真实来源权限均保持未实施。

## 5. 实际追加全部默认核心回归（B1 代码未修改）

同一 B1 精确产品源码、同一 A 派生的独立 Linux SQLCipher core-only 副本：

- `cargo test --locked --offline --manifest-path <隔离副本>/p1/core/Cargo.toml --lib -- --test-threads=4`，**623项，619 passed、0 failed、4 ignored、0 filtered，125.24s，exit0**。包括实际 W12 以及其他账户、成员隔离、家庭/共享柜、原件私密、旧格式保留、恢复中断、AI/R3 合成回归。日志 SHA256 `2878767f08d5c6421c25094796b95e31f7f59b820ab8bd34a77637ea5abfdc20`。
- 四个原明确忽略未强开：`pre_p5_perf_recent_report_and_analysis_transport`（合成性能）、`w12_capacity_pressure`（大容量压力）、`pre_p5_perf_weather_file_cache`（文件缓存性能）、`previously_acquired_public_city_samples_decode`（已有公共样本开发复验，不能当真实来源权限）。测试故障注入中的预期 SQLCipher HMAC/磁盘错误不等于失败，最终退出码/统计如上。
- `cargo check --locked --offline --manifest-path <隔离副本>/p1/core/Cargo.toml --lib` 非test默认 Linux 原生库 exit0，11.28s；预留 `ScopeIntentV2/parse_scope_intent` 没有实际注册入口产生未使用警告属预期。日志 SHA256 `3a094b36bc295ffd8c46374f2ebf47dab8829d63b812713fd25ff17e65f16ac2`。
- 一条真实 OCR 引擎识别测试和 Tauri GUI/native Windows 显式feature没有编译或执行；4 ignored/原OCR/Tauri排除不能写成已完成。临时 core 副本不保留真实用户数据，不触碰日用 Windows、网络接口、主线/远端CI。本批公共错误码 inventory 仍需总整合按实际 union 同步，仅多2个非错误字面量出现次数，不修改错误语义。
- B1 的“拒绝前不创建目标数据库”实测为统一**成员** copier 的目标数据库。旧家庭外层依然先建立自己的合法加密暂存容器/新账号暂存，再逐员预检和复制，失败无发布，不能宣称整个家庭包没有写过此前许可的暂存内容；B3应在写外层及共享柜前完成确切所选集合和逐成员预检，保留故障后只清自己的半成品。

## 6. B2 存储方向决议（已同意规划，当前 B1 不实现）

统一一个加密**归档包专用** v2 scope header 作为唯一权威，适用有/无 W12 域的所有新格式包。Live profile 禁止出现该表或相关未知/伪造 schema 对象；既有 v1 包继续按严格 v1 读，旧路不接受凭新增字段伪装的 v2 范围。以下是下一批冻结/验证的候选DDL，不是此版现有表：

```sql
CREATE TABLE member_archive_scope_v2(
 slot INTEGER PRIMARY KEY CHECK(slot=1),
 payload TEXT NOT NULL CHECK(length(CAST(payload AS BLOB)) BETWEEN 1 AND 131072),
 digest TEXT NOT NULL CHECK(length(digest)=64 AND digest NOT GLOB '*[^a-f0-9]*')
) STRICT;
```

候选 canonical digest 采用 `SHA256("HealthDesk-member-archive-scope/2" || NUL || canonical manifest JSON)`（明确与 v1 域分离），schemaVersion/format 固定2，不接受缺字段、未知字段/重复键或伪造目标身份。Core 域白名单由现有原生实际版本 DDL 与 copy 验证器限定，manifest `coreDomains/coreDigest/includedMemberDigest` 对真实包含范围做 typed-cell 摘要；header 自身和精确已验证的 W12 manifest pointer 从递归 digest 中剔除，不能按任意名称/前缀过滤。若 W12 四表存在且归档 kind=1，既有 settings.backup_manifest 只保存严格 v2 header digest 指针，不能保存第二套相冲突范围。

Coverage 使用封闭带标签枚举，避免缺值默认：
- Full + NoWeatherPresent：已验证源无 W12，目标无 W12；或 Full + Complete：含全部受权 W12 原件和历史/关联/audit，含四域实际摘要。
- HealthOnly + NoWeatherPresent：明确用户请求 HealthOnly、源真无 W12；仍有 v2 header，不被还原成旧默认 Full。
- HealthOnly + OmittedByExplicitScope：有原 W12 或继承明确省略 lineage，目标保留严格初始 disabled 空四表；受保护 omissionReason 封闭枚举。**只含固定目标空骨架及健康域摘要，不能包含原气象 payload/原摘要/原数量/源与记录 ID、关联及事件**。原 Full 包/源档字节不改；源侧计划与原封包验证内部有界比较原 Full 摘要，不把原气象摘要迁入新 HealthOnly 包或接收方回执。Core 摘要、实际包含域和覆盖应与 manifest 相互证明，不能靠自报布尔/范围。
- 所有 v2/HealthOnly 路线在本批 B1 保持 unavailable。B2先代码化精确 DDL、header解析/实际SQLCipher合成负控、live/旧路拒绝及 v1兼容，未验证同一账户受权范围和 per-member Family manifest 与 source/target+提交 proof 时绝不启用 partial API。
