# P5 M6 普通成员剩余专题执行计划（2026-12-29）

> **v1.1 同步深化（2026-12-29）**：本实施计划的字段/源与目标命名空间/版本、逐方向授权、跨端增量/冲突、七域同步状态及验收门禁，见 [普通七域桌面/手机数据同步落地深化方案](P5-M6-ordinary-domain-sync-alignment-20261229.md)。此追加不改变本文本机开发优先级；真实双端仍待批准逐域开放。最新 Desktop main 3a02888、Android M567候选 b34ecaff 的44个源码锁已在深化文档复核。

> 执行前先按下文逐域冻结契约、RED→GREEN，再交原生适配和独立 UI 验收。各候选与其回退、默认功能围栏独立审查；不以文档通过替代产品通过。此为专项承接，不增加 M0–M8、T01–T11 原任务分母。**本次仅静态源码审查和计划，不开放真实业务、同步、通知、药柜或生产 schema。**

**目标**：补齐 Android 普通成员 06b1、06c1–06c4、06d、06d1，在本机独立完成与桌面相同事实语义的记录、版本、查询和页面，并为之后 M7/08 的授权同步与备份留出明确审查出口。
**架构**：两端是各自独立程序；共享事实字典、不可变原记录/版本、来源和合成测试向量，而不是共享数据库、成员认证、UI、密钥或进程。沿现有 Kotlin/Compose、API 36、Room/SQLCipher、MemberGate 及 Rust/Vault/Accounts/Vue 架构承接；优先复用实际代码，私密与家庭药柜另行授权。默认所有未验域不可见、不可发送。
**版本冻结**：桌面 main `f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88` 与 Android 候选 `73f7559f20fea5a2fbc9ec20189d11f1312f6fd0` 是不同树，分别作为源码依据。后者产品与 b860 构建冻结对应，M5 test-only 更新及后续本机证据不等于此处新增 06x 通过。实施前重新核对最新提交和每一条实际旧契约；不自行把某端代码 cherry-pick 到另一端。
**规范**：[P5 主规范](P5-Android客户端与桌面同步技术规范.md) §2.2/5.1/5.2/9/10；[架构边界](P5-Android架构边界与契约深化.md)；[API36 门禁](P5-Android16原生底座深化与验收.md)。同晚独立六类型合同 1015013、桌面只读候选 882d548、原子候选 ed4adf0 都是合成证据，不覆盖此次业务关系、真实本机写入或跨端入账。同晚 M6 仅 06a/06e 与有限 06b/复查前台合成版有实际冻结验收，不能推定 06b1–06d1 或 06f 已完成。

## 1. 现有源码与缺口定位

| 域 | 桌面真实入口/模型和投影（main） | Android 73f 实际情况与差距 |
|---|---|---|
| 通用身份、持久化 | `p1/core/src/accounts.rs` MemberAuthority/capture_member/revalidate_member，`lib.rs` Vault；`access_context.rs` barrier/guard；各域交易使用 guard.check 前后；`member_records.rs` 独立 typed 事件联合而非任意 JSON | `mobile/android/app/src/main/kotlin/org/healthdesk/preview/MemberGate.kt` experiment/scoped/authorizedWrite；`app/src/main/java/org/healthdesk/preview/MemberDatabase.java` v6 只有 member、weight/revision/draft、home、outbox 实体；已有候选域通过实验 sourceSets，自身受限额。不可把 v6 当已含普通专题 |
| 06b1 用药/反应 | `p1/core/src/medication.rs` Medication/MedicationChange/save_medication，`alerts.rs` DoseRule/occurrences，`p1/core/src/dose_sharing.rs`（accounts 模块显式 path）独立共享控制；`p1/web/src/medication.ts`、`calendar.ts` | 不从零重做：`mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareTasks.kt` DosePlan/MedicationFact/Adherence/CareBook，`CareJournal.kt` 受界 codec，`CareReminders.kt` 前台计划与回执；`app/src/m6Lab/kotlin/org/healthdesk/preview/CareStore.kt` m6_care_event 加密同空间，CareController 只在原生租约下访问；但外部 facts 只认现有 measurement 当前 operation 且同 space，REPORT/ENCOUNTER/EPISODE/SYMPTOM 等不能伪造补入。MedicationFact 本身只允许 EPISODE/SYMPTOM/ENCOUNTER/MEDICATION 类型，故现状用药外部关联不是 measurement 替代路径；仅自身用药→反应可解析。现有 UI `FollowPanel.kt` 为复查，不是完整用药/反应专题 |
| 06c1 经期 | `member_records.rs` Collection::Cycle，Period(start,end?,confirmed,gap,notes,summary)，create/edit/void/restore/link/unlink；`p1/web/src/cycle.ts` inclusive duration/covers/cycleStats | 无实际经期 store、UI 或共享 contract。普通成员域，不并入 06f 私密。全局 `calendar.ts` Category/CalendarData 目前不含经期；首批先专题月历，公共日历是否展示必须单独决定，不能暗加其内容 |
| 06c2 口腔 | `oral.rs` 类型、牙位、秒数、事件与日历；`accounts_cabinet_links.rs` oral_lots/oral_records 权威账户/成员边界，`oral.ts` | 无原生 store；首批不开放药箱批次。设备计时是本机动作，不代表护理已记录 |
| 06c3 饮食饮水 | `meals.rs` MealChange/MealBook/meal_calendar，`meals.ts` copyRow/useTemplate/statistics，`lifestyle.rs` 与 `lifestyle.ts` water:mL | 无原生餐次和水 store。HomeCards.kt 已声明 water/recentMedication 等 ID，仅 ID 不等于可用卡片。饮水专门事实始终是 life water；餐饮饮品数量是食物描述，除非显式建立并确认单一关联，否则不自动计入水，不制造第二事实 |
| 06c4 生活指标 | `lifestyle.rs` LifeChange/LifeBook/Reading，`lifestyle.ts` split/calendarRows/trend | 无对应 store/UI。桌面使用全局本域序号 expected（不是单记录版本），模板 kind/unit 锁定不准配置改变；停用仍保留历史，当前 calendarRows 隐藏停用项，此处按现状，不把停用变成删除或跨端失效 |
| 06d 拍照/报告核对 | `reports.rs` import_pdf/review/revise/pdf；`ocr.rs`、`p1/web/src/reports.ts` currentResults/series/extract，`main.rs` OCR 工作线程前后重新验证成员 | 主 manifest 和 v6 数据表不含此入口；不能把图片冒充 PDF 或把 OCR 草稿灌入指标。手机媒体原件必须有独立选取、原件 digest/页坐标/识别 revision、确认/忽略及恢复，桌面当前 reports 只接受真实 PDF |
| 06d1 病程、就诊、复查 | `episode.rs` Course/Symptom、save_episode；`encounter.rs` Encounter/save_encounter；`follow.rs` Follow、id@revision / id:index@revision 文法；`episode.ts`、`encounter.ts`、`calendar.ts` | CareStore.measurement 外部复查证据已有最小候选，病程、症状、就诊、报告均无原生权威。先本机事实，后关联/摘要/复查，不能从 UI 传 exists=true 即认可，也不得为假关联创建指标 |

补充：`member_records.rs` 共仓使用唯一 operation 索引、按域严格 decode/replay、拒绝旧个人药柜 payload 和 unexpected original BLOB；口腔事件本身含 account/member，而其他普通域依赖成员 Vault；手机可使用本机 typed 存储，不能把桌面 payload/内部 schema/账户 ID 原样挪作信任。桌面的操作重放契约/实际版本单独对齐原有 Rust，不因一套新规范统一抹平差异。

## 2. 共用规则与基础门禁（阶段 0，P0）

约束：SDK 36、JDK17；不引入新供应商 SDK/云、后台任务、生产通知、药柜写入、私密授权或真实健康数据。实验包默认禁用；新领域不能进旧 R0 体重批或 R3 现有业务发送。M4 真机前置尚未满足时只做合成与本机候选，不跨端开放。保持旧可用 4/16 KiB 路径，不用旧测试次数充新结果。

候选共享事实接口（设计名，**不是现有 API**）：

- `RecordEnvelopeV1`：scope（localSpace、domain）、稳定 recordId、operationId、expectedRevision/parentOperation，sourceKind=SELF_MANUAL|CAREGIVER_MANUAL|LOCAL_DOCUMENT，source evidence（仅必要的原始 identity、schemaVersion、精度及日期原文），action/create/correct/void/restore，reason，typed payload，native recordedAt。不要在业务 payload 加用户自报 account 或 authorized 布尔。源实例、原外部 ID/版本及采集授权另走来源登记，人工手录不冒充设备输出。
- `ScopedCommand` 与 `MemberRef`：原生 MemberGate 实例签发当前 slot/space/lease epoch，域+记录引用及固定 revision（或现有桌面明确允许不固定的引用 kind）；引用字段只表达身份，实际原生按当前空间/有效版本核验。没有解析器的 kind 默认拒绝。保留已有历史失效引用只作已失效标志，不授予读取或新关联。
- `read(domain, query, lease)` 与 `apply(command, lease)` 目标：只返回 immutable scoped projection 或 ErrorCatalog 现有错误；在真实事务中验证预期、追加事件、索引、一致性及操作收据。恢复/反转不可删前版。operation 回放只有同一 scope+完整内容一致才返回原回执；異义/旧 expected/跨成员拒绝。锁定先于提交则零写；合法提交先于撤销保留记录且屏蔽旧响应；同一操作后来不得自动重跑。
- Date-only/local minute/absolute instant 严格区分，source 原文本与 offset/zone/precision 原样保存；只按事实拥有日投影。遇桌面纯墙钟而无区/偏移，保留 wall-local 未确定时刻，不能根据当前区、当前手机时间或 UTC 零时补造。非缺测零、未知 null、空白不同，不使用浮点重排原小数或改单位。字段长度/数量沿桌面现有上限，解析前增加共同明确字节界及合法 ASCII 日期/十进制，两端严格拒重复键/未知版本和非法数字，不承诺现有本机旧字段原样传输可用。
- 关联图为同成员 stable id + 可选 pinned rev；丢失或作废显示失效/历史，不自动找到同名记录；编辑、复查、筛选、摘要、卡片均只读同一投影。计划、提醒队列/回执与实际事件分别存储；缺测、未完成、未确认和实际负值/零不混。
- 新业务 store 仅在独立候选 sourceSets（建议逐域 `m6OrdinaryLab` 或明确 m6Lab 子门控）测试。正式 Room 加表、迁移 marker、非空 HDMB 对象扩充、旧 EXE/旧 schema 拒写须单独评审；不得偷用旧 v6 Room schema 或在主程序启用 lazy DDL。既有 m6_care_event 不删/迁移/并表。若原生只读/合成验证能先进行，则不先改 DDL。
- 手机未取得 07d 域能力时显式“仅本机”，就算用户打开同步开关也不能生成新 R0、网络/receipt/ACK；同步未来以新版本域合同+两端原生事务+去重/冲突+授权明确批准，不能复用 R0 体重假造复查/药品数值，既有 1015013 也非普通域业务 schema。

### 阶段 0 文件与测试
- [ ] 在实验专属分支冻结共享 fixture `p0/fixtures/mobile-ordinary-m6-v1/`：manifest（每域字段、源时间语义、边界、action/error、正负/重放）、canonical input/output、schema-version；不修改旧 R0 golden。新增公共 scoped reducer tests 于 `mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/OrdinaryDomainContractTest.kt` 与 `p1/core/src/ordinary_m6_contract_tests.rs`（候选 test-only，模块声明也只在 candidate/test），独立两端验证。
- [ ] 首轮 RED：同名 A/B、A/B/A 新 lease 相同 ID、同 account 错成员、错 actor/source、撤权/锁后回读、编辑旧期、同 op 改 payload、同请求二次成功、未知 schema、缺测与零、日期无 UTC 仍保留。每个失败必须有预期错误和 0 新事件/0 不当投影；先实证 RED，再最小实现；两端数量/投影/错误一致。
- [ ] 下一门禁依赖：冻结源码、默认构建不暴露域、实际 MemberGate 与 native SQLCipher 单事务并发/中断回滚（API36 4K/16K）；提交前后 revalidate、重开投影、旧回调不发。必要时新增真实 fixture tests 在 `app/src/m6Test/kotlin/org/healthdesk/preview/M6OrdinaryNativeTest.kt`，独立 candidate only。未通过只留纯合成，不开启域 UI。
- [ ] 行为测试均以最小 synthetic event/operation/date/amount，不含真实账户、医疗值/照片/药名；输出 evidence 只记 count/SHA/错误码。

## 3. 按域推进（阶段 1–5，按实际依赖分流）

以下测试类及方法为**拟新增**，不声称现有测试；桌面已存在测试另见 §5。所有领域均先实际桌面源码行为 fixture → Kotlin 纯模型 reducer → 本机原生隔离候选 → UI → 联合回归；事后提交最小独立工作包。禁止使用 UI 取数绕过 MemberGate；共享契约不需要网络。

### B1（P0）06b1 用药与反应：沿 06b 复用，不新建第二份药物账本
- 文件：复用 `CareTasks.kt` MedicationFact/DosePlan/CareBook、`CareJournal.kt` codec、`CareStore.kt`/CareController、`CareReminders.kt`；拟增 `MedicationPanel.kt`/State 与双语资源在 m6Lab；候选 `M6MedicationContractTest.kt` / `M6MedicationNativeTest.kt` / `M6MedicationForegroundTest.kt`（只在 m6CareLab/m6Test）。
- 接口：已有 MedicationFact.kind=MEDICATION|REACTION, name/moment/dose/frequency/start/end/adherence/stop/note/links；沿 CareBook.apply 及 CareStore.change，不同 kind 不得互改。DosePlan 为时间计划，ReminderReceipt 为显示/确认事实，不合并成已服。既有 CareStore.facts() 对外部仅当前 measurement；不为增加 UI 放开不存在的 report/episode/encounter 信任。反应可指向自身同空间当前有效 medicine head，保留历史失效引用，不将反应自动判成药因。
- [ ] RED→GREEN `planAckIsNotDose`：计划一条+前台已确认一条，实际药物数仍 0；手工保存后药物1，反应独立1；锁重开仍相同。 `reactionHasOwnKind`：反应带 dose/adherence/frequency/source fabricated 拒；改换 kind 拒。`recordedTimeNotReminderTime`：重复分钟/不同时区保持实际日，unknown/no 与 yes 不互换。`sameMemberLinks`：错空间、无现有证据、过期或作废对象不得建链（历史链接明确失效）。`noCabinetMutation`：用药/确认/作废/恢复全过程家庭库存、批次、共享开关/outbox 不变。
- [ ] UI：记录→用药与反应；计划/实际/不适分段，手工确认保存、独立修订理由、原记录跳转；默认没有 “已吃药” 推导，未实现外部关联置不可用、锁页不显药名。另 06d1 完成后做原生验证的关联桥，不把临时 UI 字符串当原生证据。
- [ ] Gate：B1 先离线，系统通知/自动提示未批准；06b 原已验复查、睡眠、运动回归；家庭药箱管理保持桌面账户独立。

### C1（P0）06c1 经期：最小独立数据专题优先
- 文件：桌面 `member_records.rs`/RecordBook+ `cycle.ts` 真正 oracle；新增候选 `CycleRules.kt`、`CycleRepository.kt`、`CycleState.kt`/ `CyclePanel.kt`（隔离 sourceSets），纯 `CycleContractTest.kt`、`M6CycleNativeTest.kt`、`M6CycleForegroundTest.kt`。
- 接口：`PeriodV1(start:LocalDate,end:LocalDate?,confirmed:Boolean,gap:Complete|Missing|Uncertain,notes,summary)`；`change(scope,operation,record,expected,action,period?,target?,reason)`；`project(history,today)`、`stats(active)` 对应源码。date-only 不生成 UTC；active+inclusive 日段不可重叠；open end 与之后相交也拒；create/edit 需真实所选当前日期不得在未来；void/restore 保留前版并重新检查冲突；新增链接在 D1/B1 支持域再开放，未授权/无 target 拒。
- [ ] Tests `inclusiveLeapAndYear` 2024-02-28…03-01=3日、12-31…01-02=3日、同日1；`openPeriodAndOverlap` 持续中到 today inclusive，重叠 create/restore 拒，结束下一日不重叠；`adjacentIntervals` 只相邻有效开始日，未确认、missing/uncertain 分别列原因与 null，不“跳过不确认中间项”伪造长周期；全无有效样本 average=null；按已知真实算法平均 1 位（无预测）。`voidAndRevision` 旧 expected 失败，作废不计，恢复重做验证；备注/摘要≤1000字且无 NUL，非法日期/重复键拒；成员隔离和撤权不泄漏。
- [ ] UI：月历与当日详情/记录按钮，折叠宽屏左月历右详情，持续中/未确认/缺记显式展示；可修订和恢复，区间样本数、排除原因、平均和无数据；无预测、避孕/生育建议，不默认进锁屏通知/首页/全局日历/私密域。建议独立专题完整合成验收后再决定公开 projection 范围，不提前批准。
- [ ] Gate：共享纯向量直接比较 cycle.ts 的 actual projection 与 Kotlin/Rust 新合同；真实 native member A/B/A、普通区与 06f 隔离，未获 backup 新对象能力前只测试合成。

### C2（P1）06c2 口腔：轻量护理先于完整牙科/跨域链接
- 文件：`oral.rs` OralEvent/Row/Ledger + `accounts_cabinet_links.rs`；`oral.ts`；候选 `OralRules.kt`、`OralRepository.kt`、`OralPanel.kt` 与相应 `OralContractTest/M6OralNativeTest/M6OralForegroundTest`。
- 接口：口腔 Care(brush/floss/rinse/otherCare), Supply(open/replace), Clinical(profile/symptom/cleaning/checkup/treatment/review)；原字段 date/time, sorted unique FDI 牙位、optional seconds、product/detail/note、optional visit/plan；未知时长 null，不补0；已知秒数仅护理 0..86400，牙位成人四象限1..8、乳牙5..8象限1..5；有效多选最大52，由原生校验严格递增。无账户药柜权限时 lot=null、不显示外部 ID。
- [ ] Tests `timerStopNeedsSave` 停计时/锁后重开只是草稿、0 新记录，确认才1；`teethAndOptionalSeconds` 11/48/85 合法，重复/无效牙位、临床带 seconds 拒；未知与已知 0 独立；`supplyVsClinical` 无产品启用拒、临床无 detail 或 profile 无牙位拒；`linkedScope` 假 lot/visit/plan 拒，历史失效链不读取别成员；`calendarEvents` 新增/作废/恢复只影响当前有效投影，原历史不删。
- [ ] UI：计时/护理快捷输入、用品启用/更换记录、牙位图支持可访问多选替代列表。牙位/复查标真实录入，不把实际刷牙计为自动检测。完成 C2a 护理/用品仅本机后，再 C2b 临床/复查（依赖 D1）。冻结词汇映射和日期后验收。
- [ ] Gate：真实口腔候选不读取/修改共享药柜；void/reopen/两槽各自结果、计划真正关联后再验。

### C4→C3（P1）06c4 生活指标基础，06c3 饮食+饮水
- 拆分理由：水本来就是 lifecycle quantity mL，必须先建立生活指标事实和未知值投影，再做饮水快捷＋餐次；餐次纯模型可与 C4 并行，水 UI 接入不得先独立起第二 store。
- C4 文件：`lifestyle.rs`、`lifestyle.ts`；候选 `LifeRules.kt`、`LifeRepository.kt`、`LifePanel.kt`，测试 `LifeContractTest/M6LifeNativeTest/M6LifeForegroundTest`。
- C4 接口：四 kind quantity/duration/state/event；define/configure, add/edit/void/restore, import/undo 以原领域 expected = event index，批量 1–500、生成 operation-index 稳定 entryId；不把 per-record expected 直接替换为域全局预期。现有模板 kind/unit 不能改，启用/停用/名称可变；单位改变须新建 metric 并保留旧史；禁更正停用模板 entry（可按原规则 restore/void）；状态/事件没有计量单位，数量精确 12整数+6小数位，duration 分钟整数 max1440。保留原 day/time，跨午夜 duration 按两日 wall minutes 拆投影、不拆原事实。
- [ ] C4 RED→GREEN：`zeroUnknownAndExactSum` 原 '0.00' 可知，null 不记0，0.100000+0.200000=0.3；`durationCrossMidnight` 23:30+90=30/60；`disableKeepsHistory` 停用不在默认 calendarRows、仍可历史读取、重启一致；`kindUnitImmutable` 旧 mL→L/quantity→duration 拒（新 metric 可）；`atomicImportUndo` 500 合法，501/第 n 项坏则 0 新，任一已有修订整个 undo 拒；同一天多条稳定独立，历史只由原条目修订。
- C3 文件：`meals.rs`、`meals.ts`；拟 `MealRules.kt`、`MealRepository.kt`、`MealPanel.kt`、 `WaterQuickEntry.kt`（调用已验 LifeRepository，不自持表），测试 `MealContractTest/M6MealNativeTest/M6MealForegroundTest`。
- C3 接口：六餐次；Food(name,drink,amount:String?,unit)，可选份量必须成对（null→unit=''），1–40 foods，≤20 唯一 tags，来源/备注/起止/ownerDay；saved template=name，actual meal=Timing(start,end?,day,origin{id,revision}?,links) 二选一，复制模板历史内容+确切 revision，不是响应式指针。同一天多餐允许；跨午夜餐次归用户保存 day 一次，不按 end 分拆、绝不缺测补零/不合单位。
- [ ] C3 RED→GREEN：`templateSnapshot` 模板 v1 复制到餐A，改模板 v2 不改 A；新餐引用过期 v1 或作废模板拒，修改餐A不能换 origin；`dayOwnerAcrossMidnight` 跨日只一个 owner day；`portionUnitAndMissing` null+empty 与 0+ml 有别，不把杯/克/mL硬加，空单位金额拒；`waterNoDoubleFacts` 餐的 drink 项不作为生活饮水事实，用户单一确认调用 water:mL 一条，重复 op 不增、取消无写；`contextNotCause` 同人有效用药/症状/口腔上下文只链接、不判因、不生成其它事实。
- [ ] UI：常用餐快记、模板源版本提示、生活量/时/状态/事件四类页面；独立饮水入口计量与确认，首页现有 water card 仅从已验有效投影启用，停用/全隐藏不删记录。C3a 本机餐次与模板可先独立；C3b 水依赖 C4 稳定原生；C3c 上下文关联依 B1/C2/D1 原生权威。全部保持“仅本机”。

### D（P1/P2）06d 拍照报告与 06d1 病程、就诊、复查：并行纯契约，依次开放链接
- D1a 病程/症状（P1）文件：`episode.rs`、`episode.ts`；候选 `EpisodeRules.kt`/Repository/Panel 与 tests `EpisodeContractTest/M6EpisodeNativeTest/M6EpisodeForegroundTest`。Course(name,source self|visit,start,end?,note) date-only；Symptom(parent,name,day,time,zone?,offset,utc,level unknown/mild/moderate/severe/gone,note) 保留正确 minute 映射，父病程当前有效且日期在范围；新增/更正/作废/恢复不换类型/父关系，不生成诊断。 `scopeAndTime` 错成员、失效父、子点超期、DST折回两个明确时点有别；`noCascadeLoss` 有活跃症状超出新病程范围则缩短拒绝；桌面允许父病程作废而保留子历史，普通有效投影隐藏子，恢复重新核范围；父无效时拒子新建/更改，不 cascade 删除；`calendarCourse` 有效日段、持续中，不从 symptom 数量推疾病结论。
- D0/D2 原件（06d，P1 只做媒体选择/合同，P2 识别适配）：桌面 `reports.rs` (真实 PDF 魔数/EOF、digest、原件 BLOB、页坐标/候选/决策/审计)、`reports.ts` 当前结果、source 字段三态、`ocr.rs`/main.rs。拟新 `ReportRules.kt`、`ReportMediaRepository.kt`、`ReportReviewPanel.kt` 和 `ReportContractTest/M6ReportNativeTest/M6ReportForegroundTest`。本机媒体源只通过明确系统选取，默认不请求全相册权限/云 provider/未知路径/后台；权限边界不能就 MIME/显示名认定真实本地安全。文件/照片二进制与 OCR 结果分别保存，选取/读取有限界并持原始摘要，UI 不传任意文件路径、外带原图；候选照片以独立文档 kind 存储；是否转成 PDF、EXIF最小化、原件多页坐标和可逆派生、相机权限需要正式媒体候选方案确认（不在本次启用）。先按桌面报告已确认事实结构保留 page+rect/metric/date/value/unit/context/range/flag/confidence，识别缺日期/未知字段只待核，最多500候选；原件图片可以存在但无确认指标，导入时绝不自动生成 daily Entry或预填参考值。修订只能同 page/rect，错位重新建明确候选/review，原件不覆盖。range/flag 原报告文字、missing/notProvided 和已记录分开，趋势按 metric+unit+context；无需医学推断。
- [ ] D0 tests `originalNotFact` 原件/草稿/识别失败/缺日期四类→趋势日历0，用户确认合法日期且正式选择一条→当前结果1；skip/void后0，恢复1；二次确认/过期 revision/越界 rect/修改源 page 拒。`blobAndSourceIdentity` 同原件digest重入不生成第二原件，改 bytes/坐标不替换历史、断电/中断不出半条；`rangeFlagVerbatim` 原范围区间差异、未记录/原报告未提供都不推断。`selectionScope` 换人后后台旧结果不回放，无选取/失去范围拒；这些是合成测试设计，实际 OS 图片选择、私有存储、资源限额、EXIF 和 OCR 真实验收另列。
- D1b（P2）就诊与复查汇合：`encounter.rs`、`follow.rs`、`medication.rs`、`calendar.ts`，候选 `EncounterRules.kt`、`EncounterRepository.kt`、`EncounterPanel.kt`；已有 CareStore.facts() 扩充须在真正已验同空间 domain port 后另作改造，不在其未验类型口子注入假证据。Encounter(date,hospital,department,doctor,reason,diagnosis,advice,revisit,note,links) 记录的文字，不自动填诊断或用药；关联 episode/symptom/report/plan 仅同域存在，药品关联在 medication 中 encounter:id@version。报告行 follow link 按现有 id:index@version，手录测量 id@version；有过期或作废引用须提示受控错误，完成复查不早于来源日，计划确认不等于检验已完成。
- [ ] D1b tests `activePinnedLinks` 旧版/跨成员/作废/候选未确认/丢失 ref 拒新 link；原历史仍保留且无泄漏。 `followCompletionVersion` 复查结果需现有有效且确切 revision，旧授权/日期错序失败；通知 ack 不改变完成状态；`unlinkKeepsOriginal` 移除就诊关系仍保留报告、症状、药物、源 bytes；`summaryFromRevision` 摘要与日历引用同一当前事实版本，锁定/切人清空，草稿不进摘要。真实原件导入与实际复查证据分开收口；原 06d1 批次不等于 06f/家庭药箱完成。
- [ ] D UI 顺序：病程→症状记录/就诊草稿→选择本地资料、待核对→确认报告项→有实际证据的复查→就医摘要只在已解锁普通成员专题预览；跨端打印留桌面。折叠双栏、IME、无障碍、Back取消不重复保存，不默认为公开日历/通知。

## 4. 依赖图、并行排程与边界

阶段 0 统一合同、共享异常与原生 T-local 准备后，可并行 B1、C1、C2a、C4、C3a、D1a、D0 纯合同；原生同一 DB migration/fixture 构建必须串行合成（按批准 schema 走，不加生产写），真实 AVD 4/16K 逐构件串行避免互相清数据。C4→C3b；D1a+D0(确认报告)+B1→D1b；D1b→C2b和B1外部关联；C2/B1/D1→C3c；所有通过本机门禁后才加入普通 Project 合成集。06f1–4 仍另独立权限专项，不因经期或症状入口共享数据。桌面运动 SD02/SD03 与手机各自候选独立，只有共享 source/schema 审查时协调，不同端 DB 不耦合。

| 批次 | 首要产出 | 阻断条件 |
|---|---|---|
| M6-A P0 | 统一 contract、B1 四项逻辑、本机经期 C1；已有 M6 CareStore 最小复用 | 未过 shared/权限/回放 → 不编原生 DDL |
| M6-B P1 | C2a + C4 + C3a/b 离线专题、同步投影 | 生活水权威未立 → 只保留餐次，不启水卡 |
| M6-C P1/P2 | D1a + D0 合成原件与人工确认流程 | 媒体范围、原件/指标隔离或保全不通过 → 只保留草稿合成 |
| M6-D P2 | D1b、C2b/C3c/B1 外部原生关联和复查/日历/摘要、联合验收 | 缺真实同成员证据、原子性失败 → 禁链接；不伪造整个 M6 完成 |
| M7/M8 后置 | 新域单独 schema/授权兼容、真实 M4 传输、07d/P5业务、T08 非空保全、正式升级 | M8 非空对象/迁移由独立 agent，当前不替其验；R0/旧协议拒绝、production send 恒 false |

## 5. 可执行验收与记录

先冻结代码与编译产物，记录不同源码树、包/签名/APK/test APK SHA、ABI、API36、实际 page size、兼容关闭、测试命令/结果和未覆盖项；所有数据仅自己手工制造的合成样本。以下为**未来执行命令**，本次未运行（未占 Windows/AVD/真机）。按实际工作树先列测试，过滤零个即不算通过；Android wrapper/Gradle 路径以实际 checkout 为准：

```sh
# Desktop existing behavior at exact main, before new fixtures
cargo test --manifest-path p1/core/Cargo.toml --locked --lib -- --list
cargo test --manifest-path p1/core/Cargo.toml --locked --lib medication::tests::medication_reaction_isolation_restore -- --exact
cargo test --manifest-path p1/core/Cargo.toml --locked --lib member_records::domain_boundary_tests::cycle_crud_replay_and_member_backup_stay_separate -- --exact
cargo test --manifest-path p1/core/Cargo.toml --locked --lib lifestyle::tests::life_import_atomic_revision_undo_and_restore -- --exact
cargo test --manifest-path p1/core/Cargo.toml --locked --lib episode::tests::episode_recurrence_dates_revisions_backup -- --exact
cargo test --manifest-path p1/core/Cargo.toml --locked --lib encounter::tests::encounter_member_links_backup -- --exact
cargo test --manifest-path p1/core/Cargo.toml --locked --lib reports::lifecycle_tests::lifecycle_invalidation_before_report_commit_rolls_back -- --exact
# C2/C3 existing tests locate by --list (Rust oral/meal implementation exists; do not guess counts)
# npm locked deps installed in dedicated isolated checkout
(cd p1/web && npm test)
python p0/verify_p5_plan.py
python p0/verify_mobile_contract.py

# Android existing M6 JVM baseline then added candidate classes only after actual implementation
cd mobile/android
./gradlew --offline --dependency-verification=strict -Pm6CareLab=true :m6CareLab:test :contract:test
# later: targeted JVM per class; all new names above are planned:
./gradlew --offline --dependency-verification=strict -Pm6CareLab=true :m6CareLab:test --tests '*CycleContractTest'
# later real dedicated synthetic M6 lane, freeze exact hashes first
./gradlew --offline --dependency-verification=strict -Pm6Lab=true :app:assembleDebug :app:assembleDebugAndroidTest
# Dedicated API36 4K / 16K AVDs, one lane at a time, actual native tests with current signed app/androidTest; do not run on owner's real phone.
# Native/foreground class names will be filtered explicitly, use verified same-package/signer, exact runner, actual OS member authorization.
```

每域选定批的审查表：T01 正反例与双端投影；T02 本机读写/实际源字段与版本；T03 错成员/代录/归档与撤销；T06 OS 锁/切人/A-B-A/迟到消息/重启；T07 单屏折叠、读屏、200%字体、键盘/焦点、后台与进程；T08 非空恢复、旧版拒写及数据闭包（由独立 M8 队负责真实执行，领域提供对象映射和合成种子）；T11 仅确证水/用药可用卡片、全隐藏仍有固定入口、默认安全。T04/T05/T09/T10 真实传输与发布门禁按后续已授权范围评审，当前无需也不得把这份计划当结果。业务域未验就明示待验，不算整项通过，不增分母。

## 6. 备份与统一数据管理的明确出口

- 原 `app/src/debug/kotlin/org/healthdesk/preview/Hdmb.kt` 仅登记空 M0 对象；`app/src/main/res/xml/backup.xml` 排除所有普通与设备存储域。不能说 v6 新业务已被完整备份。新增域必须交 domainVersion、record/revision、引用闭包、必要原件摘要/附件清单、原生操作历史/版本、typed error；未注册域的备份/恢复明确拒绝，不静默掉对象。独立 HDMB agent 负责真正非空对象/密文介质/新身份/旧版拒写，不在本分支改任何持久化格式。
- 历史事实可以在所选成员授权下备份（附件需明确选择），但旧权限、外部 provider 凭据、系统提醒回执/任务、旧 token/lease、活跃绑定、HC cursor、可执行队列均不恢复为活跃任务。私密内容和药柜另域；单一成员恢复不影响家庭柜，源身份和历史操作保留但不成为当前授权。
- 统一两端：用字段字典和稳定版本指向可核对的原事实、独立声明仅本机/待审/已确认/作废；不改桌面日历已有语义或 UI，以新专题 native stable id 映射实现；同步后仍不共享 DB 文件。07d 原始批/来源/代次、授权、原子回执、未知已送达、冲突不覆盖旧史的评审单独开启。旧 R0 fixture、六类型合约与同晚M5/M6/M7证据均保留不动。
- 本文未提供分数、未标课题已实现；每一阶段必须通过原生与实测门禁才可登记证据。真实数据内测须 M4 真机与 T08 及用户独立批准，未达则继续合成开发。默认包不添加权限、生产媒体、自动通知、业务发送或库存写入。

## 7. 源码审查锁（供次日复查）

| 源文件 | blob SHA（精确基线） |
|---|---|
| p1/core/src/member_records.rs | 21ee0873e9435cf0df3ceab4ba257accfe207594 |
| p1/core/src/medication.rs | 0d4dcb4437114ec61774f7b413cd268922d42522 |
| p1/core/src/oral.rs | 7a30f97144db4677fb5f4b2751e560499fa3e707 |
| p1/core/src/accounts_cabinet_links.rs | c2a16c7bb18e7db50cd9c77f0ccaf6edcb8eaac3 |
| p1/core/src/lifestyle.rs | b67b4699cd46fd9ffd39e15d83309cc874709aeb |
| p1/core/src/meals.rs | 0506b70f4bc4fa459e1ec1dec121e4e3bc4f2c58 |
| p1/core/src/reports.rs | 54664a30a950fea68c48ca49d57b60936f403abd |
| p1/core/src/episode.rs | 2eabae5a3bff9fac5f0bbd6a53642a207678aee5 |
| p1/core/src/encounter.rs | 4d2d5973bfe7d62ff79b4931bd743f7022347103 |
| p1/core/src/follow.rs | f88443bb47a4454c671cc9d0b0cfa59d62782c0f |
| p1/web/src/cycle.ts | b5fe3b7279f734ac5f7b8e2ff97357c27411b279 |
| p1/web/src/calendar.ts | 20a46f64da5d18ef9d01967a55afd9f0145b7f9a |
| mobile/android/app/src/main/java/org/healthdesk/preview/MemberDatabase.java | b1a47cc490323cf831f3d0a0392a7e277c5a5aee |
| mobile/android/app/src/main/kotlin/org/healthdesk/preview/MemberGate.kt | 9d0b71bd8bbb5b74486df4b4368c09cd5464a96f |
| mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/CareStore.kt | e5eb42ff2c605c8327604682d5cb6c7b0e9d66c2 |
| mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareTasks.kt | d9ac92ac76bf259c126256a3a6234dd0645b25ba |
| mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareJournal.kt | 92a3784ef127187ff258df84c80d45948b0a7597 |
| mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/FollowPanel.kt | 8b93be39e3b29b333eaa787ace6bf28fd945f483 |
| mobile/android/app/src/debug/kotlin/org/healthdesk/preview/Hdmb.kt | 3ca6556b0a0c2aabcc4feafaff6d8fee2dac1090 |

下一次评审：利用上述锁打开对应确切源码，并核对当前最新 main/Android candidate 的差异。先审阶段 0 共享语义和 C1/B1 RED，任何 mismatch 作为缺口自测，不先扩大权限；保持其他代理测试工具/分支独立。
