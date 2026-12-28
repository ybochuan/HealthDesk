# HealthDesk H9-A → F1 OD1 唯一 typed registry 承接准备（2026-12-29）

**设计/静态验收附件，不是第二套协议，不是 F1 实施授权。** 产品基线 `cae76e58754a0efd96514ecf2ce5a293b0126c17` 已合，本文以仅更新进度的主线父 `f50aacf25121cc007ac95fa923b6a50aa2444809` 及冻结独立候选为依据。总纲 P0 `dbf92bee6eb8e7eea8519c3637f696a08f2797d6` 是唯一上位仲裁。桌面、手机、采集三套独立程序拥有自己的当前身份、原生权威仓和离线业务；共用的是事实/修订、来源、质量、时间、作用域和未来确认语义。没有统一数据库、双写仓、第二个普通 outbox、明文交换、真实数据、授权或 ACK。

## 一、可交接物与冻结

- `registry-domains.tsv`：20 个**设计期**域键、原 body 家族、不可拆组、兼容标识及证据别名。所有 send/receive=false，只有体重一项为 DRAFT_MAPPING_ONLY（不是已发布 schema/version）；其余 UNFROZEN。有旧 R0 标识表示语义参考，绝不是准入/降级路由。
- `source-profiles.tsv`：30 个设计期来源实例类型，仅映射到同一 typed registry。来源 capability registry（SRC-REG 的 Source/Metric/Transport 分类）仍可枚举 SDK/BLE/API/FILE 等路由；路由不是 fact identity 或新的交换协议。
- `source-lock.tsv`：89 个完整 commit/path/Git blob；P1/P2 取原组合 `1015013`，来源底座 `f866117`、A 的原生只读证据 `712ebd3`、D1/D2/D3 和 A 终审 `423a164`、B 原普通域专项与实际冻结纯合成分支分别保留，不混入主线产品。此处锁证据，不复制源代码。
- `future-vectors.tsv`：40 项未执行的 H8/H9/F1 真实边界验收设计；V01–V05 可作为第一原生只读切片准备，其余必须等相应前置，全部 NOT_RUN。此分母不计产品功能通过。
- `check.py`：只检文档 manifest 的冻结范围、拒绝误升级/误接线及实际旧 R0 oracle 的具体兼容负控；不是 OD1 解析器、安全实现或实际业务门禁。结果另有 `evidence.txt`，不累加已冻结 D1–3 的 79/87/94。

状态语义：PREPARE_FIRST_READONLY=只具备详细下一切片计划；NATIVE_REVIEW=确有原生模型或源，但双端的字段、身份/完整性/权限未证明；CONTRACT_ONLY/F0_FIXTURE_ONLY=只有独立合成/纯模型能力，非产品；BLOCKED_PROOF / BLOCKED_REFERENCE_MEDIA=缺真实来源、关系或原件。未知域/版本/来源不能动态分配或猜测。普通 registry 是正向封闭清单；不注册独立私密域、特殊隐藏字段或其存在性，所有越范围类型仅固定中性不支持结果，不先查询目标有无。新增域版本要经根线程统一仲裁、精确源冻结和实测，不为每个品牌、方向、导入方式另造协议。

## 二、唯一身份与版本边界

OD1 是 H9 的一个拟议统一 envelope/version/规范化/确认合同；H8 是按域来源注册与原事实证明；B 原生业务模型各自负责本机 CAS、原始字段，E 负责旧 reader 拒新及档案真实保全。registry 的字符串不是已冻结的 canonical bytes、schema ID 或 wire discriminator。未来同一 envelope 下 domain/type schemaVersion、canonicalVersion、mappingVersion、projectionVersion 独立，禁止拿原生 Room/SQLite 版本、D2 的实验帧 `HDOD1-F0/1`、旧 R0=1 或 P1/P2 合成 DTO 表示生产版本。

- 来源证明先于事实：本机当前 authority id/lease/epoch、主体作用域和批准字段独立；原稳定 namespace+原 native store/issuer/instance/record/client 需真实证明，不能用渠道、receiver id、当下 owner、时区或 locale 猜测原厂商地域。手录保原作者 replica+稳定原记录；真实文件以原 bytes hash+稳定 locator/type，原媒体审批独立。绑定/代次/本机恢复 id 不是原事实 identity。未知同源关系只待审，不按同值/日期吞并。
- FactRevision 保原 revisionRef、父链、原源版本及比较能力，原 raw/单位/时间标签精度/原保存时间、质量和批准字段；源与目的 native CAS 各自不互换。OperationKey 是逻辑身份，允许原操作多个 fact/revision；完整组摘要独立，依赖拓扑稳定且保原样本/数组顺序，组结构后置实测。BatchIdentity 不含 digest；同 identity 异 digest 冲突。RawDigest、FactRevisionDigest、groupDigest、被冻结 wireBatchDigest、目标本机 receipt 分层且各版本明确，不能用无授权 raw 的 hash、source 版本/接收时间替代原内容。有限投影只在**另获准字段**的独立版本和摘要下表达，不能覆盖原完整 rev。这些为总纲原则，不在此发明二进制格式。
- 白名单源、当前读取授权 ≠ 发送授权 ≠ 接收及确认授权；授权先于探查历史。源 native cursor、出站 snapshot/delta 水位、staged、processed、committed 分开；有真实同库耐久事实+map+组/receipt+许可消费且合法当前回复，才可按适用语义称已应用/已确认。旧回执可按原 scope 精确核账，未知结果不得换 binding/代次重发、恢复活令牌或猜未入账。
- 共同时间为 DATE_ONLY、WALL_LOCAL、INSTANT_WITH_EVIDENCE，原面精度与真实时钟证据不同于接收/保存/处理时间。原值非空与明确 0、缺测/gap/unverified、无来源、未获准字段分别，不填空、不舍入/重建、不假时间。不统一厂商专有语义，不读未获准内容。100 事件/2MiB 是 OD1 初期评审预算，不是源模型容量；完整原组超限保持本机/待审，不切片、不裁剪。真实分片协议须另审。
- 当前无 OD1 transport/生产 wire/schema/IPC/DB/crypto 接线；不修改旧 R0/R3/R2/HDI 或既有业务数据。E/T08 旧版/非空原件的确证、当前合法源读取与目标接纳、实际一致性 proof 之后才允许受控 F1 native 候选；H9 真实合成端到端还需对应 F2 门。结果不会创造真实身份或授权。

## 三、建议首个 F1 只读切片：本机本人手录的单一 ADD 体重

**不同时开发六类采集、双向或七域。** 优先最小边界不是因为 HC 已具备完整来源，而是当前 M2 的原生手录仓已有明确原记录/修订/操作，且旧 R3 体重交付可作为权限与历史证据参考（不复用旧 transport 为新协议）。首切片只准备 native read-only 严格选区和字段证明：本人当前合法 self lease、非草稿、原头是唯一 ADD、无父、未作废、已在原权威仓；已有无法核实的旧 R0 发送/unknown/历史投影时不另建新发送身份。原记录 pending 标志不是交换事实或许可；是否已处于旧队列须从旧账证据确认，不能按该标志推断。首切片不批准发布，只是让未来有证原事实副本可评审。

| 原生字段/路径（别名见 source-lock） | 未来最小 typed 映射准备 | 不可跨过的证据 |
|---|---|---|
| M-WEIGHT-TABLE Record.recordId/currentRevision/spaceId，Revision.recordId/revisionId/parentRevision/operationId | 固定原记录/修订/操作及父链+原空间证据，另验源作者本机与跨恢复映射 | 单一合法本机短一致读取原 Record/Revision，operationId 原列不能从 head version 重建；不接收 wire 指定本地 row |
| Revision.schemaVersion=1/action/source/sourceInstance/savedAt/digest | 原生模型版本、ADD、SELF_MANUAL、原 sourceInstance=space 的实际原证、original savedAt epoch ms 和原 native digest（非 OD1 摘要） | WeightRepository 119–124 的 WeightVersion 读取 DTO 未返回 operationId/digest；现有 history() DTO **不足以重构完整事实**。digest() 147–161 是原命令+draft 字段，不是完整原修订（如 revisionId/savedAt 不覆盖），不可冒充 RawDigest/FactRevisionDigest 或重算遗失 draft |
| Revision.value/unit/scale | 保存原字面、kg/g、原 scale；精确比率仅作派生显示 | M-WEIGHT-READ 允许前导零和零值；P1 原正值≤1000kg/严格词法；首批须原生和约定域交集，不能通过修正词法、截断小数或伪造 raw 达成候选 |
| Revision.day/time/zone/offsetMinutes/instantMinute | 原本地日/墙钟分钟、真实 ZoneId/offset、原生 minute index；原保存时间另列 | 原 ZoneId 在本地证明实际 offset，DST gap/ambiguous 日时未证明拒；共同正年份、偏移整分钟±14h 和有效 UTC/local 范围。派生 UTC 分钟表示不冒充实际观测秒/毫秒精度 |
| Revision.reason及 native 整组 | 已批准字段的完整原 ADD 原因/原内容、版本及原组引用 | 首批只做显式全部批准的无自由文本/备注原 ADD（空字符串也是真实原字段）；任意未许可字段不得把 hash/存在性外发；将来独立投影审批不冒原 rev |
| M-GATE/M-STORE + 原 R3 Anchor | 当前本机授权与历史授予分别冻结；实际原 owner/replica 经另证 | sourceInstance(space) 是旧协议特定转换，非跨恢复稳定原始全局身份；代理/委托另明确审批，第一批不纳入 |
| DESK-DAILY/DESK-ENTRY 与 R0-PROJ | 将来目标只读有来源的原事实候选，目标本机自己的权限/原值与 ref | 旧 Entry 只有投影值/本地业务语义，初始操作/原单位、source revision/原证明不足；不能保存伪原样的普通手录 Entry、创建另一权威 ledger。桌面原生手录作为源也暂缓，等原作者、初始 op 和组/原字段证明齐全 |

M-WEIGHT-OUTBOX 92–133 旧 R0 revision 数值来自原历史长度，包含 VOID/RESTORE；不等于稳定 UUID。旧 one-shot binding、scope digest、老批/回执保持原样。新 schema 尚未冻结，新选择不得调用旧 freeze()、claim()、旧 API 或自动发送；首个 native read-only 输出只供合成核对。假如所需原 row、权限或可归档保全不能证明，停止首切片，可继续本机功能。

## 四、其他 typed 域与真实差异（现阶段全部禁止交换）

### P1 睡眠、闭日步数，及 HC 体重后续
- HC 当前 HcLocalFact.Weight/Sleep/Steps 是受限摘要，A 只读冻结没有完整 SDK raw/原 stage、metadata、真实当前许可、owner/region/instance 证明。HC-MAP 的原包保存 record metadata id、dataOrigin.packageName、clientId、Long? version、lastModifiedTime、recordingMethod、device tuple 及原 sidecar；重量原 g=BigDecimal.valueOf(grams).toPlainString()，原 double bits/offset 等精确原证。真实 HcLedger 是原 raw/head/segment/cursor/tombstone 单权威，A 摘要不得构造实际完整事实/删除/已授权源。unknown/无 client/超可比较版本（包括 2^31、2^53 边界）保留 Long?/原值，未经严格比较留审，不压成 Int、不补 0/1。客户端 anchor 与源 id/issuer/kind/原实例保持原证，不能从传输路线或地区猜。
- D3 仅完整合成 HC g，与 A 终审一致：synthetic FACT 不代表真实 BigDecimal 词法和 SourceMomentV1 时区转换前后年份都通过；61000.0 和 61000.00 原始词法不同，UTC 偏移导致 local 年 0/10000 的真实域限制不能放宽；真实 decoder 必须证明原 metadata、字段、时刻、一致的原保存时间及合法当前 scope。F0 到 D3 已停止，**不追加 D4**。
- Sleep：HC 有 UTC_ONLY/OFFSET_ONLY 等真实证据，原 source offset 与 IANA 未知不补；P1 local offset-only 可评估，f866 的 Point/Session 更严格要求时区，两者各保原边界，正式取真实域交集。手录 NIGHT/NAP 与真实分期 interval 的型别分别，原始 start/end/完整有序 stages（≤256）或明确无 stage，缺失不能变净睡；跨时区/跨午夜/原 local day 与精度，合法时段和原质量保持。
- Steps：原原生 HcSteps/HcCurrentFact NoRecord/GAP/SourcesIncomplete/NeedsReview 无完整可用闭日计数；不将未证明源 0/1234 变有效，不按运动会话重复加步数。P1 day 是真实同 IANA 的本地 00:00→下日 00:00，可 23/25 小时，一天明确 0 和没有数据不同。删除/失权/不在窗/NotCurrent 不是同义，只有源证明真实 tombstone 才能在后续明确支持对应动作。

### P2a / P2b 六类型（原 1015013 纯双语合同）
| typed 域 | 本机原值和完整组的最低规划 | 当前缺口 |
|---|---|---|
| BP | 收/舒原 mmHg/mm[Hg] 或 kPa，必需双值和单位；可选 MAP/aux pulse 同原测量、原部位/状态/method；不可拆出一个脉搏事实 | ManualStore 有双值/scene，旧 Entry 无完整 MAP/aux/来源方法，不填空；真实 BLE 未接通 |
| SpO2 | 点或完整有序样本原 id/原时刻/原单位 %/方法/部位，保持 missing/zero/quality | 无已验原生真实血氧路径；不能把缺测或派生值作原值 |
| Bodyfat | 原始 % 及实测方法 bia/dxa/caliper/other_measured、原 group proof | 不从体重/BMI/身材尺寸推导；原设备证据未取得 |
| Temperature | 原 °C/°F 原文与真实方法，HTS 原 site (1–9)、可选源设备本地时间及经验证 clock basis；手录的原 scene | P2b manual_temp 要求无 HTS site/deviceLocal；M6 scene 不能暗删，旧桌面 context 不完整 |
| Heart rate | 原 bpm/许可范围，HRS contact/energy/RR 原 ticks；连续/运动样本组及真实时间 basis | P2b bpm 整数 1..65535，而原手录可小数，不能舍入；receipt clock 不等于观察时刻；不推算 HRV/重复运动 series |
| Glucose | 原 mg/dL 或 mmol/L，指尖/手录 capillary/unknown 与 CGM interstitial，原 context/完整样本组 | M6 手录 scene/mmol/L 不可猜 specimen；不同体液测量不按同名合并 |

两 P2 系列上限 4096 点/512B 单样本/2MiB 字段，原样本 ID+严格时序+完整授权范围；不补值或抹去原单位。P2a 4–9 小数 UTC 在精确可证授权窗时只 REVIEW，P2b 此类 DENIED（不进入授权窗准入），正式严格三位毫秒，真实本地日期/offset/zone evidence 另核；不能为统一悄升 REVIEW 或截断精度。旧 R0 六类全部不接受，P2 构件两个资格输出永远 false。M7 SIG/NativeFixtureSession 合成成功不意味着真实 API36 attempt owner/连接已绑定；BLE、厂商云/API/未证明地区 SDK 与设备接入仍关闭。旧设备路径不放宽。

### 运动/身体尺寸
MotionStore 原 Activity/Workout 与 Height/Chest/Waist/Hips 有自身源、单位、原时刻、parent/op revision；按日归属分段与趋势是投影，不第二次写事实，body dimensions 不冒 bodyfat。f866 Exercise/SelectedFile 只独立候选：原 session、时间语义、stats、series、route、laps/timer、pause、原单位/ratio、null 等完整保真，文件原 hash+稳定 locator、真实选择授权和原身份绑定，不按 filename/日期/统计相似去重或假造 zone。原 Desktop Activity/TCX 单权威，目前 SD02 T01 仅 Linux 真 core 19/19、Windows 门未过，不可创建 marker/schema 或双写 FIT/旧 Activity；运动 route 和原版设备版权/许可另验。

### B 普通七域的具体 variant，不引入第二普通 codec
| 域 | typed 规划/源证据 | 强制保留/暂缓 |
|---|---|---|
| 06b1 care.medication | MedicationFact、REACTION、DosePlan 独立 typed variant，原记录、operation/parent、具体原版本/计划定义 | Desktop 每记录 expected 与手机 CareJournal 整体 seq/parent 不同；原 100/101 容量差与 28 日计划窗需实测，不截断、不因接收自动执行/提醒或改共享柜 |
| 06c1 cycle.period | 原 DATE_ONLY、起止含端点/空 end、确认/修订与 link/unlink 原版本 | overlap 待审，原日期不衍生 UTC 或预测；普通独立域 |
| 06c2 oral.care | 原 WALL_LOCAL、事件/FDI 唯一排序 ≤52、durationSeconds 0 vs null、原计时语义及 exact refs | 实际计时草稿、目标批次/计划/就诊关联并非已保存事实；非法年份或时钟/缺关系不修 |
| 06c3 nutrition.meal | 原 ownerDay + start/end（可跨午夜），6 类、最多40 food、原数量/单位/缺值、模板原 ID+version | 不是同名模板；饮料不能自动算喝水或写第二水量事实，水只归 C4 实际 authority |
| 06c4 lifestyle.record | Template / Reading / whole 1..500 import group 的独立原 type/操作索引 | LifeBook.seq vs source per-record expected，不互换；模板不可猜，全组超100/2MiB保留本机；真实 water template id + mL 与明确权限，不用名称抢占，缺行不删 |
| 06d report.document | 真实原 PDF/独立原图、附件 bytes 与类型/hash、原页/矩形定位/决定 revision/ref/原范围 flag 暂存 | 当前 digest/marker 不等于完整 PDF 完整性；初次 Decision op 的稳定映射及 audit、关系须证明。无真正受权原件仅本机许可元数据摘要，不冒正式报告，不诊断 |
| 06d1 care.episode/encounter/follow_plan | 原病程 parent、起止/事件原 wall-time/offset/evidence/级别、就诊/复查 exact 同成员 ref、随访目标 revision与真实完成证明 | parent void 隐藏子记录不是删除；原生日期精度、同 instant 的词法排序不一致须对齐，不能截断。缺关系绝不查其他主体、同名替换、自动完成或跳最新 revision |

B 专项独立合成报告（B-F0/B-B1/B-C1/B-C2/B-C3/B-D1A/B-D0 与 B-ALIGN）不等于这些新域 native store、设备 UI/跨端已完成。未知字段需原值与专门 typed domain/version 后续明示，保留本机，不能塞到 generic extras 从此绕过域权限。

## 五、旧 R0 拒新、唯一承接出口

旧通用测试 oracle/schema v1 仅三个 payload kind `weight/sleep_session/daily_steps` 与三个 fixture namespace；真实 Rust R0-RUST:27–70 的 device=true 支路另**精确**允许 `android.manual.weight` + device_bridge + 外部 ID + 数值合法 revision + weight/zone/offset 条件（仅既有 R3 device policy；R3 真实 grant/ledger/transaction 门继续独立）。通用 Python oracle 并不实现该特支，故不能据其拒绝宣称实际 R3 手录不可用。三个旧形状/历史投影功能原样，既有旧 scope 与 receipt 不重算；未知 OD1 域名作为 payload kind 或 source namespace 的替换由实际旧 oracle 负控，不能覆盖真实 native R3 运行测试。R0 只承既有 upsert / legacy narrow route，无 OD1 tombstone、修订组、typed schema 或统一跨端新方向。未来 OD1 不向 R0 转发未知域/版本/私密内容或删字段适配假成功；旧 reader拒新与旧源文件/hash必须保留。

## 六、阶段门与可执行验收流程

1. **F0 结束：** 本附件核对原始源、注册清单、旧 oracle 特定负控、D3 已冻结；无进一步玩具 validator。根线程裁决 20 个规划键唯一、首切片 scope；三端真实源/原生读证明与权限另立。对所有未来向量保持 NOT_RUN。
2. **F1 前置：** E/T08 当前冻结真实非空 Ordinary archive、old reader/legacy format 拒新、实际同签恢复身份映射/原 receipts、真实 SQLCipher native scope/撤销证据。E 可独立建设验证，不在门未完成时开生产数据。A/B 提交实际原生 source 和映射 proof，真实选择类型/字段/主体；单一宿主 owner 批准任何新 source read-only entry。第一批 Android 本人当前单 ADD 原读，确认原权威 DAO current+full row，包括原 DTO 缺列、原 op/digest/时间；桌面仅在后续真实 native read-only 表达保原身份和原字段、拒普通编辑，且真实 old reader/restore 证据齐才实现。无真实发送、收取、writer 或 ACK。
3. **后续受控 F1/H9-B/C** 必须单项审查实际 schema/marker、双语完整原样金标准、真实 native identity/proof、审阅/组事务、原权限 and nonce/receipt 持久方案，证明旧件不可损资料且默认关；涉及 schema/IPC/加密、全量与真实方向新授权由用户批准。没有 ready cue 不创建代码/API/门禁绕过。H9-D/F2 只在真正 M4/H8/07b 两端实测、完整实际权限/撤销/锁/故障/回执后，按精确两端工件冻结，先单向只读体重试点。不开放双向、真实设备、厂商、运动/附件或其他域。
4. **实际测试输入**：锁精准提交/树、原 source-lock 的 SHA、真实 JDK/Gradle/Rust/SQLCipher/旧二进制和 app/test 文件、签名、Android16 4/16KB 与 Windows 独立测试、批准合成 scope、源 native row 与目标实际事务日志；按 V01–V40（及 H8/H9 原 D/B、T08）逐项实测，断点前后分别记录提交、失权、未知，当前统一 UI 四轴只显示真实状态。不用 stdout+fixture 冒数据库持久提交或 ACK。
5. **失败/停止：** 无完整原值/身份、原版本或可比较语义、实际 owner/权限、原档案保全/新格式拒旧、完整组/容量、同库真实提交、可恢复历史、默认安全围栏任一不证即该域停，保持原本机可用/旧档不变，不启动任何新 route。其他域并行纯合同/独立原生门禁不受虚假通过影响。此附件不得用来单独发版或触发 CI。

本附件精确参照独立产品/合同/证据。实际脚本运行方法及分母看 evidence.txt；源证据别名可通过 commit:path 重新取回并 `git hash-object --no-filters` 验证。只在独立合成/文档分支；无主线、产品、Windows、Codex、真实数据/权限、网络业务、发布或远端 CI 改动。
