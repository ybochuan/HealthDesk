# HealthDesk P5 · M6 普通七域桌面/手机数据同步落地深化方案 v1.1

2026-12-29｜承接 [M6 普通成员剩余专题执行计划](P5-M6-ordinary-domain-delivery-plan-20261229.md)

**用户目标：桌面端、手机端均为各自独立的完整程序，保持数据可对齐，而非复制数据库、把一端作为另一端 UI，也不是现在开放双向同步。** 本轮仅设计与实际源码复核，无产品修改、真实网络、真机/Windows、CI 或授权变更。

## 0. 事实基线及决策

- Desktop main **3a028883af3fdcb542fd90e47a155d7b21e8b132**（M1–M4 正式合并）；M567 PR20 **b34ecaff306678acbdfecf8f33edacfe5873b059**（与 b860/04839 产品证据一致，未合主线；正式CI不在本次取证）。桌面较旧 f0fdf66 到现main的core/web差异仅 device transport 两个测试文件；本轮重新逐文件锁实际源码。
- 手机 Kotlin/Compose API36、MemberGate、各成员独立加密 Room/SQLCipher v6。b34e 的实验 CareStore 可用 m6_care_event；06b1已有MedicationFact、DosePlan/有限复查，非完整专题；06c1–06c4、06d、06d1新业务存储/UI尚未开发。**七域真实跨端都关闭/未验**。
- 既有独立合同证据：06c1 23c81c8cc1f55dd4ac6e2cc6a07d7ff1465f35c6（真实TS14/14、纯Kotlin26/26、共享14输出相同）；06b1 e8da02175d68f60ad0bfb0d294e84a9565656230（真实冻结Kotlin17检查，其中1是容量差异诊断；旧JUnit20、真实TS9、共享投影相同；旧版本计数预期RED）；六类型1015013、桌面只读/原子候选882d548/ed4adf0属另一类合成证据，不表示这七域已原生接收。
- **旧入口不改**：R0 r0_shared.rs schema_version=1、op=upsert、最多100事件；非设备仅fixture.scale/sleep/pedometer，native R3另允许 android.manual.weight。手机 ManualBatch.kt 只创建该体重契约，R3Codec.kt 原5路配对/上传/回执，WeightOutbox.kt 冻结原活动体重head（作废/恢复计版本，但不发送旧作废）。accounts_device_ingest.rs 只对已打开native成员及当前grant授权范围，网络端不能选人/解锁/读业务。M4保持已验的一向手录体重实验范围；M7 07d逐域扩展，07b/F1/F2、实体LAN、真实授权与T08另验。旧R0/R3/HDI/发件箱/回执一律不改。
- 未来独立契约命名 **HD-Ordinary/1（OD1）**，只是设计名、不是已注册API或R0 schema_version=2。先纯合成、本机逐域验收，再手机→桌面独立授权审阅；桌面→手机及双向冲突另行开放审批。不用低安全模式、不丢失字段来宣称成功。

## 1. 两套数据库与身份、来源、版本契约

Android本机UI→本机业务仓储→每space的Room/SQLCipher；从只读事实读取到OD1适配/冻结批→未来批准短窗传输；Windows本机UI→本机Vault/SQLCipher，独立原生收件/审阅→业务交易。两端能断网各自保存、修订、查询、日历/摘要与恢复，事实经型别化源字典与受权同步，不共享DB/WAL/密钥/配置、凭据/私密空间或家庭柜。账户/操作者/主体/手机space/slot/设备/绑定各有意义；同名/关系/扫码/旧绑定不证明事实主体。

| 层级 | 未来候选规范 | 原生映射与边界 |
|---|---|---|
| 本地身份 | NativeRecordRef(replicaId,domain,nativeIdKind,nativeId)，安装或来源实例由本机登记，不临时猜 | 桌面lib.rs::is_id是32位ASCII hex，手机CareId是lowercase UUID；各端生成自己的id，显式映射。R0 sourceInstance(space)去连字符只适用旧体重，不泛化，不按昵称/日期同值认同一条。恢复新实例，不伪造历史来源 |
| 主体/授权 | SubjectLink(localSubject,peerScopeOpaque,bindingId,generation,direction,domainCaps,approvedWindow,grantEpoch)，双端各签发、审核 | Desktop Accounts/Vault/current member+access_epoch+DeviceGrant；手机MemberGate/当前slot和space/lease ticket。peerScope仅opaque定位，不能让wire选人或读取他人；恢复、换账号、撤权不复活旧权 |
| 事实身份 | FactKey(originReplica,originSubjectNamespace,domain,originRecordRef)，第一次源记录建立稳定key；目标 FactMap(key↔localRecordId,localType,acceptedHead,historyMap) | 来源外部ID不覆盖目标本地ID。sourceInstance/transport、批号、授权代次变化不造新事实；重新安装/无可信映射待核，不能按内容贴合。按账户/成员限定查询 |
| 操作/修订 | OperationKey(authorReplica,authorSubjectNamespace,domain,nativeOperationRef)；FactRevision(key,revisionRef,priorRef?,action,originOperation,originalNativeRevision,parentRef?,payloadDigest,authorEvidence,sourceSavedAt,schemaVersion) | 源操作/源原版本持久不变，目标另生成 native op/版本并登记映射。回传既有originEvent只核对，不重新创建。相同operation与全内容相同重放，异义冲突。未知序列不编造 |
| 本地CAS与授权 | LocalTxnProof(expectedLocalLedgerSeq,expectedLocalRecordRevision,expectedLocalParent,memberLeaseEpoch,grantGeneration)，仅当前原生签发不作为wire自报 | 各端基于自身真实head/seq/parent验交易；source版本/targetCAS、receipt generation、binding generation、native lease epoch不同维度。合法提交先于撤销保留事实/receipt并屏蔽旧响应；先撤销零写 |
| 回执 | BatchKey(protocol,direction,subjectLinkScope,bindingId,generation,sourceInstance,batchId,canonicalDigest)；最小batchId/digest/status/受控计数错误 | 原冻结字节、版本集合、receipt终态固定；同batch异digest拒，UNKNOWN核对原批，不换代重发。目标native id不外传到普通回执。旧代次定位历史不等于授权读/写 |

**来源权威**：操作人、事实主体、文档/仪器来源、采集渠道和传输分开。CareStore目前Slot.A→SELF_MANUAL、Slot.B→CAREGIVER_MANUAL，由native slot派生，非真实生理身份证明。桌面旧medication/episode/encounter多数只存edit+at，OralEvent有account/member而非独立操作来源，历史欠可靠证明应标 LOCAL_MANUAL_UNSPECIFIED，不能猜SELF/设备/临床诊断。已导入事实后续持有原FactKey和原来源，不能把导入当另一条手机手录或桌面采集。新元数据仅在明确映射后伴随原记录，不替换历史事实。

### 1.4 候选持久化最小职责与索引（仅设计，待原生迁移批准）

| 候选逻辑表/仓储 | 数据与唯一性 | 属于哪一端/那一事务 |
|---|---|---|
| subject_link | 已明确本机主体与opaque peer scope、作用域/能力、批准方向及当前代次；active授权独立于历史记录 | 两端各自权威控制域；敏感授权票据不进成员事实备份，不以历史覆盖当前grant；桌面仍使用原生账户授权策略 |
| fact_map | (本机成员作用域,domain,FactKey)唯一；localRecordId/nativeType与local accepted head、originHead、映射状态；同一域反向localRecordRef唯一，冲突待核 | 每端自己的成员库；目标事实交易一起写。新恢复实例可留origin历史并建立受控新映射，不重建授权 |
| operation_ledger | (本机成员作用域,domain,OperationKey)唯一；源版本、parentRef/raw摘要/最小来源证据、映射后的本机op/revision、resolutionFork/status | append-only或原子终态CAS，和本机域事实同事务；重复op查原digest，不能把相同op新写另一记录 |
| export_sequence | (本机来源成员,replica,domain,exportSeq)唯一；原事实/修订引用及不可变出站snapshot watermark；过滤/范围/方向检查点独立 | 源成员库，产生/登记源op的合规事务与导出索引有一致性；若已有域无法安全回填，保留受控只读候选而非宣称历史完整 |
| inbox_pending / receipt | scoped BatchKey + canonicalDigest唯一；组边界，批准的密文候选/票据TTL与源版本组、目标审阅状态；最小回执 | 目标成员库。pending有范围/限额、撤权遮罩与清理；terminal receipt和业务映射在相同真实成员事务。未授权正文不持久化，回执只记最小受控证据 |
| outbox_frozen / checkpoint | 原batchId+binding/gen+direction+digest唯一；冻结bytes/版本集合、认领task、pending/unknown/terminal、连续接收/应用水位 | 源成员库；冻结、认领、结果入账分别短交易。不可变正文未决时保持加密，不自动更新target或删历史。旧权失效只可原批历史核对 |

这些名称是职责划分，不直接创建表；必须按实际native schema审明数据类型、迁移marker、新旧拒写、外键与唯一索引、上限、已登记对象的HDMB备份范围和恢复隔离，确认真实非空保全后再开放生产。不得用万能JSON表绕过现有域validator或跨 account/member 库承诺一个全局事务。

### P0 时间/单位/原文门禁

- Date-only（经期、病程区间、就诊、复查、计划）保存Gregorian ASCII YYYY-MM-DD，不造UTC。Wall-local minute（口腔、餐次、生活）保存原day/time/start/end；桌面无offset/zone不得以当前区补造绝对时刻。餐次显式ownerDay，生活duration跨午夜分片而原事实不拆，经期/病程inclusive，报告采样日期原样。
- 瞬时事实（实际用药/反应、症状）保存真实day,time,zone?,offsetMin,utc,precision=minute。分钟起点不是秒级实测；确定原UTC时规范化传输表示与原字符串分开留档。**真实差异：桌面 sleep.rs::Moment.minute（blob a8c74313…）要求zone非空≤96、无控制字符、offset±840，按local minute与offset算时刻；medication.rs/episode.rs再核UTC Z、无小数秒及与minute一致，不校验IANA。Android CareMoment.checked允许zone=null，但非空时校验真实IANA、DST fold/gap及实际offset。** 手机未知zone的合法源事实不能直接转桌面有效记录；桌面历史非IANA或实际规则不匹配也不能直接生成手机有效事实。保留原文/来源→待核/不适配，不填假zone、当前区或猜offset；更正只能凭真实证据且显式新修订；TS投影绿不证明Rust写入绿。
- dose/frequency是原始文本，不医学换算；quantity/amount原decimal字符串（桌面12整数+6小数），duration分钟整数0..1440，口腔秒数可空0..86400；报告原value文本（桌面正式decimal 1–6整数位、可选1–4小数）、unit/context/range/flag。未知null与已知0、空白/原报告未提供不同。单位或metric不同不硬加，不用Float/Double改尾零或精度，不从参考区间推断。映射提示只额外保存，不覆盖事实。
- 新输入严格UTF8、ASCII日期/合法精确整数、已定义kind/shape；非法词法、重复键、超限先拒；源已有效但不符合目标规范保留源历史并明确待核，不裁剪或修改原文。

## 2. OD1逻辑契约与版本协商（设计，不部署）

端到端仅在已授权会话内交换最小能力声明：protocol=hd-ordinary / protocolVersion / domain / domainSchemaVersion / canonicalVersion / mappingVersion / direction / supportedActions / fields / limits / attachment & history caps，取明确共同支持交集；未注册类型、未知版本/动作、方向未授权、无法表达原字段或超限 fail-closed，禁止降级到R0/猜格式/静默剥字段。能力声明不能枚举未授权成员或健康事实。

Envelope = {protocol,protocolVersion,domain,domainSchemaVersion,canonicalVersion,mappingVersion,batchId,sourceInstance,peerScopeOpaque,bindingId,generation,direction, kind SNAPSHOT|DELTA,checkpointStart?,checkpointEnd,groups:[groupId,factRevisions[],optionalAttachmentManifestRefs]}。
TypedFactRevision = {FactKey,revisionRef,parentRef?,originOperation,sourceNativeVersion,sourceSavedAt,authorEvidence,action,rawSourceTime,rawPayload,provenance,payloadDigest,relationRefs}。

- 严格对象形状、类型、域、配对范围、来源时间与权限；canonical UTF8 object keys排序、数组顺序与raw字符串保持；业务版本摘要与grant/batch/direction分离。源revision和op命名空间不变，拒由wire指定native路径/凭据/目标成员或当前CAS。
- 初始OD1评审预算：每批≤100 events、≤2 MiB wire（借鉴R0初始限额，并非已有线路），先限字节/深度/数量再解析；域内各字段、关系数、完整分组、附件另限。超预算不能拆原子事实组伪成功；附件需独立授权、manifest与逐对象digest、总量约束，不塞普通批或借旧通道绕过。
- revision序号候选精确整数1..9007199254740991、generation u32=1..4294967295，opaque revisionRef另保留；拒零/负/浮点/溢出。create 的本地expected=0不代表线上已有revision0。旧R0不变。默认OD1所有生产发送false。

## 3. 七域实际字段、版本映射与同步能力

图例：**现在L=未开放跨端（仅本机候选/合成或尚未实现）**；A=完成本机native后可最先进入OD1单向合成接收审查；B=依赖权限/角色/源/附件后才审；X=普通域不传。所有A/B都是后续目标，不是已注册能力。

| 任务／真源码／实际手机 | 桌面原字段 ↔ 共同事实 ↔ Android目标 | ID/版本、关联和对齐判据 | 计划边界 |
|---|---|---|---|
| **06b1 用药/反应**：medication.rs::Medication/Change、alerts.rs::DoseRule、medication.ts；CareTasks.kt MedicationFact/DosePlan/CareMoment/CareEdit、CareJournal/Store 已有候选 | kind medication/reaction↔MEDICATION/REACTION；name，date/time/zone/offset/utc↔CareMoment；dose/frequency原文；start/end空串↔nullable日期；adherence unknown/yes/no↔enum，反应空↔null；stop/note/typed links。DosePlan仅name,time,start,end,enabled，独立于实际用药 | 桌面id+operation+expected PER RECORD、create/correct/voidResult/reinstate ↔ 手机record UUID+operation+WHOLE CareBook expected+parent；保留源version/op与单记录版本关系、目标另算本地CAS；药→反应同成员有效 medication head、encounter:id@operation pinned、episode/symptom id映射。DoseRule为整个Alerts.version+rule.id配置，旧桌面仅当前快照，不虚构每规则历史；手机DosePlan有本地记录修订。容量和时间见§3.1 | A基础事实/内部药物关系闭包；B计划定义、外部病程/症状/就诊关联、时间不兼容待核。X通知、ack/snooze、后台调度、药柜库存/批次、共享开关/授权；现在L |
| **06c1 经期**：member_records.rs Period/RecordChange/RecordBook、cycle.ts；仅独立合成CycleCandidate、无手机产品库 | start,end?（含结束日，持续中null）、confirmed,gap complete/missing/uncertain、notes,summary；date-only；统计相邻有效开始日差、排除原因、样本数 | collection Cycle/id/operation/expected=item.history.len（含link/unlink）↔拟typed per-record ID/op/parent；映射create/edit/void/restore/link/unlink，链接也独立修订；区间重叠拒/审，不自动合并。targets=dose/symptom/encounter实际映射 | A基本周期四动作，B跨域引用；X预测/避孕结论、私密域、默认公开经期日历。实际calendar.ts无经期总入口，专题优先；现在L |
| **06c2 口腔**：oral.rs Row/Change/Event、accounts_cabinet_links.rs、oral.ts；手机尚无 | kind护理、用品、临床（brush/floss/rinse/otherCare/open/replace/profile/symptom/cleaning/checkup/treatment/review）；date/time墙钟；teeth合法FDI升序唯一≤52；seconds?仅护理0..86400、未知≠0；product/detail/note；lot/visit/plan? | id/operation/expected per-record，create/edit/void/restore；OralEvent有account/member在目标native派生，不照抄源本地ID；lot归账户柜权威；visit/plan同人有效映射且获批。计时结束未保存仍草稿，不能作护理事实 | A无柜/外链的护理用品事实；B临床、就诊/复查闭包。X计时草稿、柜lot/库存/标签、跨成员身份。源含lot不默删字段后称全量同步；先受限待核，仅用户确认授权子投影才同步；现在L |
| **06c3 饮食饮水**：meals.rs Food/Origin/Timing/Row/Change、meals.ts；水归lifestyle.rs；手机尚无 | 六类餐次；foods{name,drink,amount?,unit}、tags、source、note；template name或actual meal{start,end?,day,origin{id,revision}?,links}二选一。amount=null→unit空、未知≠0；杯/克/mL不硬加；ownerDay由显式记录，跨午夜不拆餐。饮品描述不自动等于饮水事实 | template/meal id、operation、per-record expected；origin是模板快照及确切源revision，旧模板修订不可改写历史餐。传已获准模板闭包或标来源待核，不拿同名/最新替原版本；links symptom/dose/oral同成员有效；水唯一权威06c4 water:mL stable template ID，对端显式映射到同一逻辑事实 | A餐次/已存在模板闭包；B历史模板/上下文/饮水须C4权威；X草稿、推测份量、从餐饮再造一份水记录。明确两类投影，不重复计；现在L |
| **06c4 生活**：lifestyle.rs Template/Reading/LifeChange/LifeBook、lifestyle.ts；手机尚无 | template{name,kind quantity/duration/state/event,unit,enabled}；reading{date,time,value?,note}；metric/batch/原修订；duration分钟整数≤1440、跨日分片是展示而非拆事实；quantity decimal原文；state/event text；停用隐藏默认日历不删历史，kind/unit不改（改单位建新metric） | LifeChange expected=整个LifeBook event index（非单记录expected）；Define id=operation；Add/Import entryId=operation-index；batch=import operation、revision为life event index。目标本地op/索引独立生成，必须保留源batch,index,templateId,revision映射；原组1–500全有全无，undo遇任一行修订则整组拒，不拆成多笔成功 | A一致模板+单读数（先唯一水mL）；B配置/停用/恢复与import/undo组闭包；X首页配置/展示顺序、未知来源自动日值。不能原子同步的组仅本机/待审；现在L |
| **06d 拍照报告**：reports.rs Report/LabRow/Decision/Revision/import_pdf、reports.ts、ocr.rs；手机无报告库/媒体权威 | 真实原件类型 PDF/照片文档（不同类型）、sha256、原名、pages（桌面1..40）；candidate page/rect/metric/date/value/unit/context/range/flag/confidence?，ocr issues failed/noCandidates；Decision(index,row,skip)，后续修订。原件、候选、确认事实分层，缺日期待核，原参考区间/标记原文 | 桌面 reports.id＋digest UNIQUE，必须真PDF BLOB；源 DocumentId+digest+page/rect+source index。OCR排序/版本不同不得按index/metric合并。初始import/Decision没有op ID，未来export ledger须持久登记唯一源映射（报告ID,digest,index,decision版本的不可变证据）而非事后猜历史；后续修订operation/expected per row。修订保留page/rect，skip无有效版本；只确认且未作废才入趋势/日历 | B授权的原件manifest/确认事实/历史闭包；优先PDF真实相容。metadata-only仅候选/只读摘要，不造native PDF report。照片不是PDF，媒体授权、EXIF和转换派生另专项。X未批准原件/OCR草稿/缓存/日志/自动入指标；现在L |
| **06d1 病程/就诊/复查**：episode.rs、encounter.rs、follow.rs、episode.ts/encounter.ts/calendar.ts；手机有限CareTasks FollowPlan，病程症状就诊尚无 | Course{name,source self/visit,start,end?,note}；Symptom{parent,name,day,time,zone,offset,utc,level unknown/mild/moderate/severe/gone,note}；Encounter{date,hospital,department,doctor,reason,diagnosis,advice,revisit,note,links}原文；Follow(plan,operation,expected,action,due,reason,link)↔FollowPlan{due,reason,status,link?,completion?}。计划、提醒、实际证据独立 | 病程/症状/就诊id/op/per-record expected；症状parent不可换+日期在范围，父作废可隐藏子历史而不删。Encounter.links episode/symptom/report/plan:id；Follow expected per plan、create/postpone/dismiss/finish/restore，measurement id@revision或report id:index@revision，完成必须不同有效事实并验证日期序。Kotlin CareLink pinned是operation UUID，映射到目标本地确切revision，不能塞为桌面数字；CareStore当前只可验证ManualStore当前measurement | A新域完成后基础病程症状就诊无外链；B同成员关系、报告证据、计划/完成闭包，D1关联需D0实际报告和B1/C2/C3实际target。X通知ack/医学推断/私密/未批准附件/自动完成；现在L |

### 3.1 P0 已发现差异及不准直接上线的门禁

1. **06b1版本**：实际负控e8da在 Android CareBook 含一个用药后又有一个DosePlan，再传桌面该用药expected=1，真实 record.revisionConflict/exit1（正确拒绝）。手机全journal expected+record parent、桌面per-record revision、CareJournal reminder generation/receipt expected和原生auth lease/generation都是独立维度。传源版本及parent/op，仅接收端用自己的真实当前版本生成本地command；不可直接使用源expected、覆盖版本或按时间排序强制“最新版”。旧桌面DoseRule仅当前配置快照，不构造未存在历史；未来用持久导出mapping记录已知变更。
2. **06b1计划容量**：冻结Android纯模型真的101 active DosePlan→同一日101投影，桌面 Alerts.validate rules.len()≤100 是总定义（含停用定义）限制。先明确共同100已登记定义的计数与历史保留，100正、101明确拒/待审、既有超限和回执历史全保留，不截断/逐出/无声禁用/推断已服。CareJournal.MAX_EVENTS=1024、CareStore16MiB是本机容量，不能替代计划上限。真实桌面DST gap调度无occurrence，手机保留null deadline前台解释但不能ATTEMPT；不造时间或通知。
3. **06b1外部关系**：CareStore.facts()只认实际当前ManualStore MEASUREMENT；MedicationFact的允许外链是EPISODE/SYMPTOM/ENCOUNTER/MEDICATION（不含measurement）。故当前外部用药关系仍关闭，不能把 measurement 或renderer自报 proof冒充病程/症状；同人 MEDICATION 内部头核验继续复用。CareStore不应新建第二账本。
4. **06c4全域CAS与报告初始Decision**：源LifeBook.seq只属于来源账本；目标member_records有全局operation唯一，life seq另计算。批operation-index逐项映射、整组/undo原子。报告初始入件/Decision缺稳定op须显式登记，与实际 row revision分开；原始OCR/照片不是确认指标。上述均为未解决同步门禁，不能通过静态字段映射标“完成”。

## 4. 双端同步流程、回填/增量、审阅、幂等与并发（将来逐方向批准）

### 4.1 登记、回填和增量

1. 两端各自正常登录并打开本机成员，用户明确选择对端主体映射，独立审批发送/接收域、方向、source种类、允许动作、日期范围与附件范围、期限和能力元组；只读真实本机来源，wire alias仅提示。对端当前会话与grant不能被源自报替代。恢复新机/换账号/旧绑定均重新明确授权，不按姓名或快照自动映射主体。
2. 历史回填先选择明确范围，并确认条数、源/原件、关系闭包、未支持项。跨日/区间源要验证完整事件在授权范围（含每点/子对象）；date-only/墙钟作用域按明确日历日期，瞬时按原绝对时刻，计划定义（含开放结束日）需独立批准定义范围，不能把无限期计划裁成短窗假事实，日期未知或边缘不可证、跨范围引用、未批准附件不传或保留明确待核，不截断事实伪造新局部记录。原始事件历史可完整读取则逐源稳定seq导出；如旧桌面DoseRule仅当前快照，明确 SNAPSHOT 和 baseline/缺失历史，无从当前值逆推缺失修订。OCR草稿未确认默认排除。
3. 固定 snapshot watermark（本机持久 export sequence，绑定 domain、sourceInstance、filter/version、方向和批准范围），分页只读该水位，期间新增/修改进入下一DELTA。export ledger记录源 fact/native op/版本与 export seq 一一对应，不按可回拨时钟排序；报告初始Decision先明确原始身份登记。冻结原版本集合、canonical字节/hash、batchId及组范围；同一版本同目标最多一在途。预算候选100未决批/32MiB供审批（旧WeightOutbox口径不直接修改），容量满停止新冻结、不逐出UNKNOWN或旧史。
4. **两水位**：transport staged（已验原封密文及可恢复审阅候选）与 applied（真正原生提交或明确最终拒绝的连续处理结果）独立。只有持久可恢复且授权成立才可返回 RECEIVED_PENDING_REVIEW；内存待审/网络200不等于receipt成功。发送端保留未决原批，未知只核对原scope/batch/digest/generation；源cursor不因读取或部分成功跳过冲突/失败/撤权。下一页若可进入独立限额审阅，仍记录未决清单与连续终态水位；不能把staged当已入成员账。范围、查询过滤、schema、来源实例变化必须新受控扫描/明确授权，旧水位仅历史定位，不授予数据访问。
5. DELTA按具体 FactKey /原始operation /source版及parent检查。目标存在同源同版同digest→幂等核对；收到自己的已发送originEvent回流，只核最初origin和receipt，不能重建一条新手录。不同来源同日期/值不自动去重、也不选“更新的数据”覆盖源头；缺父/跳号/旧版保留待核或按明确重放规则拒。
6. 冻结、认领、待审、事务前后kill、断网、回执中断、TTL/锁/撤权均保持原本事实。唯一任务、确切原始bytes/hash，UNKNOWN按原批历史查询（仍需本机当前授权），不能使用新grant/新batch盲目重试。旧历史保留，不恢复可执行授权/队列、旧源cursor空白不当作删全量。

### 4.2 目标原生验证、组原子交易、回执

- **解码→验证**：native授权前不得取成员内容；接收严格校验schema/version/capability/方向/当前主体/绑定代次/日期范围/来源证据/完整组与digest。无法查清许可范围（未知时间无法确定、超限/不可逐点审）必须拒绝且不保留未授权正文。仅当前范围可持久化有界加密候选；未知版本/非法类型/错对象/密钥均受控错误不披露成员或健康内容。
- **preview→review**：捕获原目标 MemberAuthority/MemberGate scope、epoch、grant及期限，预览票据绑定原字节digest/源version集合/目标预期head、关系成果与limit。只在当前native身份显示明确可审核范围；审批后重验同张票及当前版本，不把迟到旧票绑新成员/新授权。当前目标已改→票据作废重审，未知关系/外部proof不能被UI输入替代。待审/错误不进当前趋势/日历/有效事实。
- **确认→事务**：原生目标一组 native append/revise/void/restore、source mapping/history与事实head、去重标记和最小receipt在同一成员库短事务。不可循环调用各域自持commit接口假装组原子，需要审查并复用现有domain helper/交易边界；桌面 Accounts mutex→account IMMEDIATE→当前member IMMEDIATE 持授权锁是现有先例，但account.sqlite和member.sqlite不是一个跨库事务，业务归属仍保持本机原生权限，事实+receipt同成员库，不自动改账户grant；手机MemberGate lease.commit→Room/SQLCipher transaction内再验，commit后delivery再次检查。网络不持交易锁。首轮限制同一成员同一可原子的域/组，不能保证则整组留候选，不部分入账。
- **重放和错误**：source operation/源revision/digest/FactKey全部相符且scope批准，已存在同一终态→原receipt幂等；同op或同batch异digest→冲突；同版本不同事实、缺父、迟到delete/tombstone不盖目标当前head。第n项失败、磁盘满、权限先撤→本组事实/映射/成功receipt全无；合法提交先于撤销则历史和最小原receipt保留、屏蔽旧UI/交付，查询不到不等于未提交。
- receipt分别 FROZEN_NOT_SENT、CLAIMED_IN_FLIGHT、RECEIVED_PENDING_REVIEW、COMMITTED、REJECTED、UNKNOWN、CANCELLED_UNSENT；paused/revoked是能力轴，不抹终态。**COMMITTED只在同库实际事实与receipt均提交**；pending仅证明合法待核内容、不是已入业务。失权后历史定位按独立本机许可查原batch不自动续权或重发，未授权时不披露健康数据。UI显示“仅本机/待核/已确认/冲突/未知/受限”并有原始来源与当前版本，不能用一粒绿色状态掩盖。

### 4.3 未来双向并发：禁止最后写入者覆盖、禁止自动删除

| 状态/动作 | 唯一安全处理 |
|---|---|
| 两端离线新增不同FactKey、同日同值、同药名 | 两条不同源事实保留。确切同源同版才重放；疑似重复以审阅与可撤销逻辑关联表示，不凭数值或名称物理删除。同周期重叠仍触发现有业务约束 |
| 同FactKey同base，双方新修订；或edit↔void/restore并发 | 保留两条原始分支、源op、raw内容/摘要、目标当前head，待有权成员审阅；禁止最后写入者胜出、改墙钟、自动混字段。用户选择某版或显式更正，目标按自身合法单parent/CAS新操作写原生revision，sync ledger记录两个历史parent证据/已审resolutionId；继续传播同一resolution而不循环 |
| 同身份相继修订、缺父、跳号、旧版迟到 | 先核对版本链及receipt；旧已见同内容重复核对，异义冲突；未知父只保留有权候选不造版本；不依据modifiedAt“替换最新”或把源revision当目标预计 |
| 人工作废/恢复 | OD1 VOID/RESTORE仅在目标支持该动作、确切最新源版本且目标授权、业务校验成立时追加本地历史；经期重叠、生活批undo、报告确认行/关系均重验。不物理删除原记录、其他域或原件，不复活旧授权 |
| 外部来源删除/tombstone、缺失/撤权、彻底清除 | 普通七域没有硬delete语义，不把名单缺失/撤权当删除/无效成绩。真实厂商delete属另typed-source政策，仅确切授权origin+version可提出tombstone审阅，不自动删人工记录、原件或历史；彻底清除需独立授权和保留策略；撤权停止新读写传送并封闭待审，不销毁已合法历史。未知源范围不存健康正文 |
| 关联缺实体/受限/已作废/旧版 | 源证据保留，待核或由用户明确确认授权子投影（标缺失原因和范围，不能声称完整），禁止伪造目标/用同名或最新版本代替。只能用真实同成员native存在的确切版本。经期、症状/就诊/报告/药品关系、模板快照、口腔plan均分别核验 |

## 5. 分批实施及真正跨端验收的先决条件

当前只是同步落地计划，不增加原P5 M/T分母，X/S仅子工作包。**先PR20正式合主线**再核源，先各端每域真实本机 T02/T03/T06/T07，M8非空T08和已批准真实M4传输、M7 07b/07c（F1/F2）范围通过后，才可逐域接入07d。纯合同可并行，生产schema/真实验机串行协调。

| 批次 | 具体任务、拟文件（新接口均未存在） | 必达证据 |
|---|---|---|
| S0 P0 字段/来源/版本契约 | p0/fixtures/ordinary-sync-od1 新共享golden与negative；独立 mobile/android/contract OrdinarySyncContract.kt / tests、p1/core/src/ordinary_sync_contract/ test候选，实际旧R0不改。先P0时间unknown zone、三套CAS、ID、容量和关系映射 | 实际Rust validator/Kotlin规则、规范摘要及原字段比较；先RED后GREEN。当前B1/C1仅部分合成，另五域未验 |
| S1 P0 本机业务 | 沿现有 Desk各域Vault/Accounts、目标caller txn helper与MemberGate/CareStore（不新立用药账本）；按前专项建设C1/C2/C4/C3/D1a/D0 typed candidate，正式 schema/非空保全审批前不进宿主 | 每域native SQLCipher/Room合成、A/B/A、撤权、rollback、重启、UI/折叠、原字段和日历一致；默认关闭、已实现域不等于可跨端 |
| S2 P0 无网适配/事实映射/候选审阅 | 拟Android OrdinaryExportLedger/OrdinaryFrozenBatchStore，Desktop ordinary_sync/source_map/receipt/review 严格候选，native mapping+revision+receipt同库测试；先实现独立纯/本机合成字节，不启网络，不改WeightOutbox/ingest/旧IPC | 同ID/op/异义、单群组原子、多来源、谱系版本、历史回填+增量、循环去重+receipt未知和撤权；每一域真实同成员模型，不能靠通用表或fixture源自报授权 |
| S3 P1 手机→桌面单向受控 | M7 07d新域协议/能力另批安全评审，M4真实链路/F1/F2等先验；现有R3五路不直接借作新域。先B1无外链与C1，再C4水/简单生活、C3,C2及D1基础，D0和跨域闭包最后；正式源已存在的事实才输出 | 每域实际两端合成授权/申请/会话、单向提交和确认对账、wrong scope/cert/generation/版本、断网中断原批回执核对；实际个人数据另授权。未知字段、时间、附柜/原件受限明确待核 |
| S4 P2 反向及双向 | Desktop→Android另批准direction/发件/收件、native审阅；双向冲突规则/回声操作映射与事件谱系实测，不因S3单向授权自动开 | 两端离线并发编辑、增量/回填、void/restore/旧tombstone、关系约束、同base resolution、旧授权/换新实例、未知回执；两端分别数据可用独立、不共享库，实际对照源事实、不重写原值 |
| S5 P2 M8支持范围发布 | 分批列“本机/可同步/受限/未支持”，实际M8保全、新旧拒写、签名、升级、物理机/真实私网、授权和隐私体验，未过不启相应功能；隔离候选后续审 | 每域T01–T11相应实证、新构件SHA/签名、真实恢复与回退；真实用户确认，未验不计分，不把其它域/方向证据套用 |

### 真实验收矩阵（待运行，不是实测成绩）

| 强阻门禁→原任务 | 必须覆盖的实际正反例及最小通过标准 |
|---|---|
| P0-X01 时间/原结构（T01/T02） | 用药症状DST同分钟两个offset仍不同UTC，phone null zone 的合法源事实在实际Rust当前validator拒或明确待核，desktop非IANA/offset-rule原文Kotlin目标不当作合格事实；date-only/墙钟无绝对时间，非法Unicode/日期/未知schema/重复键/未知字段、单位/decimal尾零、100/101与2MiB边界。真实Rust与真正Kotlin都需运行，TS仅UI投影；不造zone/offset/source |
| P0-X02 ID/三套CAS/容量（T01/T03/T05） | Desktop期望1≠Android全journal seq2；正确本地CAS+parent成功；同源op异义、同源版异digest、不同主体同nativeID均拒。100计划合法、101受控待审及停用/历史不删；Life导入500/501、operation-index与带修订组undo整组拒；报告初始Decision与源正确映射不靠猜。无错成员写入、无虚构历史/静默容量截断 |
| P0-X03 权威/事务回执（T03/T05/T06） | 同名不同主体、同账号另成员、A/B/A旧lease、错cert/grant/gen/scope/方向；确认前撤权→零新事实/成功receipt且未授权正文不保，合法commit后屏蔽旧投递、事实/原receipt原子保留；第n项失败/磁盘异常整组零；同批百次重放不重复。实际native不是纯内存scope |
| P0-X04 原件/关联/投影（T02/T03/T08） | report未确认/skip/void趋势0、合法确认1与restore实际版本；digest/page/rect固定；非PDF照片不能冒充；错关系/旧版本/缺原件待审，病程父作废保留隐藏子，复查完成不同有效确切版本；经期重叠冲突，餐+水不双计；任何未支持字段/关联不得装成全部同步 |
| X05 回填与增量（T01/T02/T05） | 固定水位读历史+并发新增，实际源/目标事件序列和版本/digest对齐；分页中间失败、未知、撤权审阅、过滤/schema/范围改变均受控，不跳未终态、不把staged当applied；当前snapshot声明与真实完整事件链区分 |
| X06 双向冲突（T03/T05/T06） | 两端断网同base编辑、独立同值记录、void↔edit/restore后旧删除，保留双方源分支及原值，审阅新resolution/op映射无循环；旧源回传原操作不增事实，不Last-write-wins或假定删除 |
| X07 本机UI（T02/T06/T07/T11） | 两端各自同一事实有效版本、日期/日历/摘要可回原记录；pending/unknown/仅本机明示；真实锁屏/折叠/200%字体/Back取消/代录，旧结果不显示，药名/经期私密/柜信息默认不泄漏 |
| X08 保全/发布（T08/T09/T10） | 非空对象、原件、关系、事实/source版本、历史映射、对账资料备份，缺对象/未知schema拒且旧库不破坏；恢复新空间无活跃Grant/cursor/旧可执行队列；真实签名/升级/物理机/私网实证与独立许可。现有M8独立负责真实非空验收，不由此静态设计外推 |
| X09 默认围栏（T01/T03/T04） | 当前零新IPC/生产路由/权限/系统通知/药柜写；R0旧golden、WeightOutbox/M4原5路/原receipt完整，旧端明确拒未知OD1不降级；新功能只有按域与方向获批准后才开放 |

执行顺序：精确checkout先跑原 python p0/verify_mobile_contract.py、python p0/verify_p5_plan.py、原Rust领域/前端测试、Android旧CareJUnit与独立B1/C1（见旧专项实际命令）。新增OD1共享fixtures和真实native helper/SQLCipher收据测试必须实际写入且过滤测试确切存在才运行，过滤零个不算通过。每项分别保留源码/构件SHA、测试命令/断言数/原始RED/退出码/失败原因，未验不标分。Android真实API36 4K/16K专用签名包分别验证、Desktop实际最新主线与候选。**本次无新原生/设备测试或同步产品实跑。**

## 6. 推荐下一步

先等PR20正式合并，重新冻结实际代码；P0时间兼容、FactKey/nativeID映射、CareBook与LifeBook全journal CAS和per-record revision、100/101容量、原件初始Decision定位，全部补真假源/实际Rust与Kotlin共同负控。先完成B1无外链本机和C1独立专题，C2a/C4/C3a、D1a/D0并行做好本机能力，后续以真实source为基础接入，而不是为同步先伪造事实。

等本机真实验收、M4私网授权、非空保全、07d新协议门禁后才分域单向实验，另批反向与双写冲突。最后两端各自独立、有权限才对齐；真实未覆盖字段、附件、来源、私密与计划明确限界。


## 7. 精确源锁（本轮实际读取）

桌面 refs=3a028883、Android refs=b34ecaff。若实施时对应blob已改变，先重审受影响映射、contract和验收，不替换旧锁以假称同源。

| 本端 | 文件 | Git blob SHA |
|---|---|---|
| Desktop main | p1/core/src/medication.rs | 0d4dcb4437114ec61774f7b413cd268922d42522 |
| Desktop main | p1/core/src/alerts.rs | 87c5cecf9a32152f07ab4cbb85a3946373e2f408 |
| Desktop main | p1/core/src/member_records.rs | 21ee0873e9435cf0df3ceab4ba257accfe207594 |
| Desktop main | p1/core/src/oral.rs | 7a30f97144db4677fb5f4b2751e560499fa3e707 |
| Desktop main | p1/core/src/meals.rs | 0506b70f4bc4fa459e1ec1dec121e4e3bc4f2c58 |
| Desktop main | p1/core/src/lifestyle.rs | b67b4699cd46fd9ffd39e15d83309cc874709aeb |
| Desktop main | p1/core/src/reports.rs | 54664a30a950fea68c48ca49d57b60936f403abd |
| Desktop main | p1/core/src/follow.rs | f88443bb47a4454c671cc9d0b0cfa59d62782c0f |
| Desktop main | p1/core/src/episode.rs | 2eabae5a3bff9fac5f0bbd6a53642a207678aee5 |
| Desktop main | p1/core/src/encounter.rs | 4d2d5973bfe7d62ff79b4931bd743f7022347103 |
| Desktop main | p1/core/src/ingest_contract.rs | b638754cbbd6be4cf05907e08e4c9b1702d8e9ee |
| Desktop main | p1/core/src/ingest_ledger.rs | 7337fae992124bb523986a62471812381335027a |
| Desktop main | p1/core/src/accounts_device_ingest.rs | 99f654d98872ef1b3c80f6e2183fc8702c97377b |
| Desktop main | p1/core/src/accounts_device.rs | d7cfa3d57d2660e8e08ad4aa76b8f2db65d97be9 |
| Desktop main | p1/core/src/r3_delivery.rs | 03d600e730a2180958ea2794adf79793c65f5ccb |
| Desktop main | p1/core/src/accounts.rs | f564b8712e17ea47dfe2485225534c83df883ac8 |
| Desktop main | p1/core/src/lib.rs | d8ac3b8dd06542d61a5595350cf2402e427cb7d6 |
| Desktop main | p1/core/src/accounts_cabinet_links.rs | c2a16c7bb18e7db50cd9c77f0ccaf6edcb8eaac3 |
| Desktop main | p1/web/src/cycle.ts | b5fe3b7279f734ac5f7b8e2ff97357c27411b279 |
| Desktop main | p1/web/src/calendar.ts | 20a46f64da5d18ef9d01967a55afd9f0145b7f9a |
| Desktop main | p1/web/src/medication.ts | 61973ba9ad930332fc8557d0d8db56ba19eac37d |
| Desktop main | p1/web/src/oral.ts | fb25475c66db1249785a619eb419ca65e0cb9379 |
| Desktop main | p1/web/src/meals.ts | 686b47bdf9d533881868756a650bf8d823ee1e4c |
| Desktop main | p1/web/src/lifestyle.ts | a96341a197f40c828536a0ff9efffc26213edf7f |
| Desktop main | p1/web/src/episode.ts | 9cdba067cefb72d095566a32f79c4a9f2daa9ce4 |
| Desktop main | p1/web/src/encounter.ts | ec49b7985dd22b946b8bf588b2a18d91cba4cd52 |
| Desktop main | p1/web/src/reports.ts | 976c1ea8f91b733b4f4fe66ef3b39a528296c797 |
| Android PR20 | mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareTasks.kt | d9ac92ac76bf259c126256a3a6234dd0645b25ba |
| Android PR20 | mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareJournal.kt | 92a3784ef127187ff258df84c80d45948b0a7597 |
| Android PR20 | mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareReminders.kt | 714bdd360e248ab7070f503db14310d7ca0d4cfb |
| Android PR20 | mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/CareStore.kt | e5eb42ff2c605c8327604682d5cb6c7b0e9d66c2 |
| Android PR20 | mobile/android/app/src/main/kotlin/org/healthdesk/preview/MemberGate.kt | 9d0b71bd8bbb5b74486df4b4368c09cd5464a96f |
| Android PR20 | mobile/android/app/src/main/java/org/healthdesk/preview/MemberDatabase.java | b1a47cc490323cf831f3d0a0392a7e277c5a5aee |
| Android PR20 | mobile/android/contract/src/main/kotlin/org/healthdesk/contract/ManualBatch.kt | 8ff1069e282ae962c65a5587d4691d0ed1b486eb |
| Android PR20 | mobile/android/contract/src/main/kotlin/org/healthdesk/contract/R3Json.kt | 17f4412c1958c4f8bd15dff665bc4b7697bee1e6 |
| Android PR20 | mobile/android/contract/src/main/kotlin/org/healthdesk/contract/R3Codec.kt | 7e3ab5474ce2d7214288adf313d4650acfc018d3 |
| Android PR20 | mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Weight.kt | 3f971719746dde1ac565666ffec98e896cea3e65 |
| Android PR20 | mobile/android/app/src/main/kotlin/org/healthdesk/preview/WeightOutbox.kt | 7c69d0f0ca2a90e8c1d1f7f1ee6416d62bdfc152 |
| Android PR20 | mobile/android/app/src/main/kotlin/org/healthdesk/preview/WeightAnchor.kt | a8c85da8e27e3dfd850a2ef862ac49ea549fc720 |
| Android PR20 | mobile/android/app/src/main/kotlin/org/healthdesk/preview/MemberStore.kt | 1c0ea3c39afc4936c39d74df6c9d27e81664540c |
| Android PR20 | mobile/android/app/src/debug/kotlin/org/healthdesk/preview/Hdmb.kt | 3ca6556b0a0c2aabcc4feafaff6d8fee2dac1090 |
| Android PR20 | mobile/android/app/build.gradle | 6672f8224cf8a4e9f0b04e46099b92a039fde6ee |
| Desktop main | p1/core/src/ingest_contract/r0_shared.rs | d4c8ac933662809137fba9eaadb25e8ac72e879c |
| Desktop main | p1/core/src/sleep.rs | a8c74313a18da79295b99c644f31aa005da5ede9 |
