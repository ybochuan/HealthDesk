# HealthDesk P5/M6–M8 桌面、手机、采集端独立程序与统一事实/同步实施总纲 V2（2026-12-29）

> **唯一本轮实施规范入口；待用户审阅，不是生产实现、验收通过或发布授权。** 本文件以实际冻结源与五份专项原件为依据。上位仲裁覆盖各附件措辞有歧义的地方；其余附件的原字段、版本、用例与证据继续有效，不改写旧文件或既有成果。现有H0–H10/M0–M8/07a–d/SD/T01–T11任务编号和验收分母保留，以下六路工作包是实施拆分而非新增里程碑。

## 1. 目标和当前裁决

桌面、手机与采集端分别是有自己身份、权限、加密数据库及本机业务流程的程序；独立离线使用，不依赖中央手机/桌面数据库，也不复制数据库/WAL/KeyStore/配置/用户密码。统一的是原事实、来源与业务语义、版本、可审阅的交换和端到端证据。普通用户可按需批准同一主体的事实副本或后续编辑，不能因连接、发现设备、同名、同账户、关系、厂商SDK授权、路径相同就自动同步或读取另一程序。各端只有一个域内原生权威写入口，采集端是有真实主体授权的独立程序而非后台隐藏的手机代理。

**本轮只允许设计、静态代码审和独立纯合成候选准备。** 用户增量目标不批准真实健康数据、私密交换、厂商账户、网络、真实BLE或设备读取、覆盖日用、数据库迁移/删除、启用默认功能、生产IPC/schema等；各正式门禁必须明确通过并由用户单独批准适当真实范围。Codex保持禁止自动调用；用户设备已关闭不启动，本总纲或小批准备不触发远端CI；用户另已批准的CI专项仍由专线独立推进，不能挪作功能验收或增加本任务执行权限。保留用户本机已有可用功能及全部原始资料。

## 2. 精确附件及证据索引（固定 SHA，不取浮动分支）

| 专项 | 审查对象与内容 | 结果边界 |
|---|---|---|
| [普通七域](https://github.com/ybochuan/HealthDesk/blob/234b591b08c1f432fedb05e515007f8604f6b848/docs/P5-M6-ordinary-domain-sync-alignment-20261229.md) | 234b591，44个源文件，06b1/06c1–4/06d/06d1字段、源版本、CAS、增量/审阅与验收 | 既有06c1与06b1独立合成合同证据，不代表七域手机/跨端已完成；native均依实际已交付范围 |
| [06f私密](https://github.com/ybochuan/HealthDesk/blob/7456061ab2e31614e299505aa6e5d7d45688c9d0/docs/P5-M6-06f-private-health-alignment-v2-20261229.md) | 7456061，对齐实际B2 29details/29指标/9项，参照[安全底座前卷5410c8c](https://github.com/ybochuan/HealthDesk/blob/5410c8c9471fd6b9c6fbbd60c8869ca2c0fc149e/docs/P5-M6-06f-private-health-plan-20261229.md) | 24组本机+18组未来私密互通待验，不是通过；原生独立安全未实现，私密仍完全关闭 |
| [H8/H9三端](https://github.com/ybochuan/HealthDesk/blob/2975410a567a1bddf72da8b1d9c6fe88f2a7ddcf/docs/quality/p5-h8-h9-three-end/README.md) | 2975410，46源文件及source-map、44待验项，H8原生来源权威+H9确认合同 | f866117、1015013、882d548、ed4adf0为standalone合成/只读/原子候选，不是生产接口 |
| [T08双端非空档案与恢复](https://github.com/ybochuan/HealthDesk/blob/d94706f9d4ceee6ed2e47294d1fbcb4d671d14dc/docs/P5-dual-ordinary-archive-sync-recovery-20261229.md) | d94706，实际Full/HealthOnly、普通归档缺口、恢复身份桥、旧receipt定位和原子发布，14组真实待验 | 仅20/20纯合成逻辑模型；真实非空SQLCipher/同签升级/换机/恢复/端间均硬门未过 |
| [UI交付与验收](https://github.com/ybochuan/HealthDesk/blob/c1b04f415fe50bd01dfe939a05426b82803af951/docs/quality/p5-m6-ui-sync-delivery-acceptance-v2-20261229.md) | c1b04f4，真实MainActivity/HdTheme/现有桌面页面，四入口/原18导航、业务/来源/权限/传输四轴、实际任务与视觉/恢复/隐私断言 | 静态源码锁、文字线框、实际命令入口，全部新增UI/真实可访问性/端间状态与产品性能待验，不是原型实装 |

**基线口径**：桌面 main `3a028883af3fdcb542fd90e47a155d7b21e8b132`，D6/M1–M4源码已合，不推出真实网络与设备都验；M567 PR20 `b34ecaff306678acbdfecf8f33edacfe5873b059` 尚待正式合并/同源产物确认（计划冻结时事实），与80098/b860产品及04839 test-only有关；历史M5、M6、M7合成4KB/16KB证据按精确构件保留，不能外推最新PR。f866117来源组合，1015013六类型P1/P2，882d548、ed4adf0原生前的独立候选，SD01/SD02 T01 Linux及原M6独立合同只按原实测范围计，不得将候选与main混读；执行时锁真实PR head/main merge/tree及具体构件。今后所有“当前”由实时提交、任务结果及实测哈希更新，不以任何静态计划代替。

**仍存在的真实缺口**：主线旧R0 v1只有既有手录体重路径及规定fixture子集，上行5接口不支持新typed、tombstone、新方向；手机普通Room v6同号不能证明实际动态表一致。HC ledger已有真实原始identity/segment/cursor/head/tombstone，当前已确认摘要不是可发送完整body；源不完整步数保持review；M7 API36实际连接attempt绑定安全证据不足，BLE仍关闭。运动SD02 T01尚需Windows真门后才能新schema/marker，旧Activity/TCX和FIT来源不能双权威。普通七域业务未全部实现，06f手机无独立产品；桌面已有B2独立候选与锁定恢复，不是手机私密功能。T08 Android HDMB/1 Debug空fixture并非可恢复非空产品档；桌面Full/HealthOnly旧归档会复制密文私密域。

## 3. 总纲P0仲裁：只有一套普通交换合同，一套真实事实身份

### 3.1 统一协议边界

- **HD-Ordinary/1（OD1，仅设计名称）就是H9的统一普通交换 envelope/version/身份及确认合同。** H8负责真实来源及按域的typed payload/质量/时间证据注册；普通六类型、普通七域、运动会话等是同一 envelope 下明确不同的业务schema、修订、字段、动作、容量和授权类型。不为“运动”“七域”“厂商”创建第二种通用确认协议、第二套普通outbox、另一套receipt ID，不复制已存在原生域账本。共享纯合同和选择/核对原则，实际仓储、validator/事务依各端本机域。H9-A先统一，不得先分别写两个codec再拼。现P1/P2合成 DTO/Reader并非可用wire；旧R0/R3/R2/HDI独立冻结，既有一向体重仍按原协议、权限和完整验收，未知域/新结构绝不伪装成旧type。
- **06f独立域绝不加入OD1 registry、H8源、普通经期、普通档案或普通任何UI存在性。** 若未来用户单独授权私密交换，另用原06f V2计划中的独立格式、同意、私密根身份、短活凭据和独立回执；只能借鉴稳定版本、不可变记录和短事务思路，不能共享普通协议、信任、队列、表或特殊隐藏字段。无此次真实交换。
- 逻辑 envelope含protocol/version、typed domain & domainSchemaVersion、canonicalVersion、mappingVersion、方向、已验本机/对端opaque scope、受权binding/generation、sourceInstance、batchId、snapshot/delta及明确检查点、完整groups(factRevisions及明确获准对象refs)。不得无线索猜目标/账户、从wire构造本机CAS或UI自报授权。共同支持域/动作/权限/时间精度/规定预算的交集才适用，未知/旧式不兼容保持本机、fail closed。除明确合法旧R0能力外没有fallback。

### 3.2 事实、操作、批号及回执的唯一性（覆盖各附件复合Key歧义）

| 对象 | 最终仲裁语义 |
|---|---|
| LocalScope / NativeRecordRef | 当前端account/principal/member或Androidspace/slot/owner lease是本地安全分区，不是origin。原生record/idKind/id与目标本机id通过持久映射，wire不给任意本机路径/ID/凭据。恢复旧资料须真实映射证明、非空验证、新localowner/key/replica；原记录的origin不能换成新owner，新作者修订用新authorReplica及其当前权限。|
| OriginKey / FactKey | 一份带类型的稳定源逻辑键：当前本机获准成员作用域内映射到**原主体的可信opaque namespace**与domain；手录=原写者replica+stable native id，设备/厂商=已证明provider/region/issuer/stable origin instance及原record/client ID（适用规则按源），FILE=原文件字节hash+稳定locator和源域类型。不是转发途径、receiver id、临时设备名、日志时刻、binding/gen或batch。可信同源跨通道可记录别名/等价证据，但不篡改原origin或回执；若证据不足分开保留、待审，不能按日期同值合并；事实映射反向唯一针对实际本地权威记录，等价/跨源逻辑协调另有可撤销映射，不借双写/同nativeid伪去重。真实本地 account/member只在获准加密归档证明/本机原生映射保留，不直接在wire明文外发。|
| FactRevision / OperationKey | 源原record+revisionRef/父链/动作、源native原版本、原字节/语义摘要、源保存时间和证据不可变；目的端另记本机native CAS、revision/op及查看/接收时间。源operation的逻辑唯一不含其digest；同op不同规范内容冲突。**一个源operation允许多个事实/修订**（C4 import group、BP多分量、区间和series等）：组operation记录不可变成员集合/原组摘要，逐fact/revision唯一并关联组；不能因为一op只配一local record而丢组。原本机journal-wide CAS、per-record expected、LifeBook.seq和原始operation UUID均不互换。|
| 批次 (BatchIdentity) | 唯一键仅由protocol+direction+经验证目的/主体scope+binding/gen+sourceInstance+batchId组成；canonicalDigest是创建后不可变属性，不是允许新逻辑身份的组成。不可采用“同batchId异digest生成新行”的索引。所有重复必须先按逻辑键查状态与原digest；相异严格冲突。跨批fact/组op也需查原键；版本/binding续代不创建重复事实。恢复旧批查original scope证据，不计算新身份顶替。|
| 分层摘要 | RawDigest绑定可证原字节/原文（若源无原始字节按明确证据类型保留，不伪造），FactRevisionDigest绑定版本化规范事实、parent/源版本、原precision及允许字段；groupDigest绑定完整组；wireBatchDigest绑定冻结的exact wire bytes/协议版本/范围；本机回执与派生映射再各自规范域/版本摘要。传输、授权、Mapper升级或恢复修改本机映射不能改原摘要。用户获准受限子投影只有新明确projectionVersion/独立摘要及可证明来源（不得送未批准原文/hash或用其侧信道推断原内容），标有限事实/待核，不能冒充原完整rev或覆盖其head。网络摘要不等于认证/身份；所有规范字节、Unicode/字符串/整数精度、重复键、数组顺序与原字段各端共享golden，不以普通哈希冒充签名/授权。|
| 独立回执 | 真实本机成员事务中原事实、head/原map、operation-group/idempotency、receipt与适用一次性许可消费全部耐久提交；本机确认提交才可发该范围原回执，不能以预览/受理/fixture ACCEPT/文件写成功/HTTP200代。旧回执字节和终态不改写。丢失/失权后只凭当前合法本机身份精确核查原scope+batch/operation/digest/generation，不能自动发新批、改投新成员或以未见ACK推断未落账。|

> 同一个特定一次许可稳定partition已消费，不能通过binding续代、重装或scope alias复活。此规则不是终身锁住某人所有新数据：合规后续分页或新修订要有独立明确审批的新操作与新一次性许可（权限模型允许时），原票不能跨代、不重用旧消费身份。

### 3.3 时间、原值、单位、质量/兼容

共同时间字段采用明确标签而非把所有用户活动变成UTC：DATE_ONLY（原本地日）、WALL_LOCAL（原day/minute等、未知IANA/offset不造绝对时刻）、INSTANT_WITH_EVIDENCE（UTC/原offset秒/原IANA可能未知/原精度、源时钟证据，接收时刻另列）。SourceMomentV1只覆盖其有证毫秒/整分钟offset约束子域，不作为普通经期/饮食/口腔/计划的必需UTC或来源授权。普通域CareMoment与桌面Moment的null/non-IANA规则、DST折叠/缺口和日期精度差必须在对端真实validator审核；P2a高精度REVIEW/P2b DENIED和旧R0/P2已冻门限各保留，正式admission取证实且共同允许的交集，不以“统一”降低严谨度。FIT UTC/Z不是原offset/IANA，SD原midnight cut与旧Activity偏移非同义；不导出未证原日或偷造截断。

原文/单位/精度/样本组、测值实际语义、未知null、明确0、source-incomplete/gap/provisional/unverified、有效/作废、原始临床语义明确分开。BP收/舒/可选MAP/辅助pulse同次组，不拆入其他指标；血氧/HR/CGM序列保原样本/原时间/组，HRS伪0拒；体重与体脂不同，体温保测量部位，指尖/间质液血糖分开；睡眠分期记录与手录类别不同；日步数单权威不叠加运动会话步数，多源协调不物理删。原参考区间及flag只显示，不自动诊断。普通自由文本由已明示功能/字段scope决定，默认本机备注与已授权跨端备注区分，无法表达/未许可原字段留本机；用户主动在普通自由文本输入任何内容时不能承诺自动识别所有私密语义，禁止的是自动读取/索引/链接/迁移独立私密域。

### 3.4 游标、水位和原生交易

至少区分下列实证状态，不使用一个`last-sync`或一个连续数字冒充：
1. source-native pull cursor/真实来源SDK游标（由HcLedger或相应native源仓管理，实际源事实+head/tombstone/receipt/cursor/权限使用该仓真实事务，不随目标审阅变化）；
2. 源本机 export sequence/snapshot watermark（持久原修订/组索引、一致snapshot与scope/版本/方向，读取分页不构造已发送身份。此期间新写入只进入下一delta）；
3. 受方 **staged** 水位（当前合法权限下，有界、耐久且可恢复的待审密文与原摘要已接收，不进趋势）；
4. **processed** 连续处理终态（明确持久拒绝或成功组才可形成连续终态；等待人工、冲突、未知不跳过。拒绝不能被动解释为已应用）；
5. **committed** 是实际事实、映射、同库receipt提交组集合，含真实成功的每个版本，不要求在存在明确拒绝时冒充全量连续成功。“已应用”只能计这些，**不能将processed=committed**。已提交未收ACK只是源端未知，目标证据存在；精确核账后更新源端视图，不补写旧事实。

源授权与发送授权、接收授权、确认授权独立。源HC已按真实读取授权产生的有效裁剪片段须保留原区间/映射证明/质量，不以发送权限任意裁剪或拼回原完整事实。不在目的端审阅期间卡死源原生cursor；出站封存、待审、回执与本地源权威分隔。权限、query/schema/窗口、来源实例/范围/版本、换机发生改变时，新的当前授权及fresh snapshot，不用历史游标假作活许可。普通归档只保留可证明的历史水位/原事实/receipt/原frozen bytes按许可的证据，旧pending/unknown留独立历史对账，不恢复可执行outbox/cursor/token。原Unknown不得换binding盲发同逻辑目标。

目的端先**native**权限/identity/版本/时间窗、类型、完整组、依赖和容量核查后才持久有界已批准候选。票据绑定当前目标scope/epoch、原摘要和原version集合+本地expected。撤权在先或第n项失败，整组零写；合法事务先提交，撤权后保留历史与receipt但不交付旧UI/ACK。H9 account guard与member事务分开：账户层只提供真实active grant/锁和预留意图；许可消费与业务写入、receipt在同一个真实member库短事务，不能两库事务假装跨库原子。R2 reservation仍不是ACK，目标不得重定向。网络、密码KDF或大文件解码不在短提交锁内。

**容量**：OD1初始每批≤100事件/2MiB是评审预算，P2每点/序列门限、C4原生1–500组、附件各有独立限制；完整原子组超预算则整组待核、不伪分批。后续只有独立审核的认证分片暂存、完整组验证和一次真实commit才可扩展。M4/R0既有限制不改。100/101用药计划容量差异明确，旧超限保留，禁止静默裁剪、逐出或伪造普通用药事实。

### 3.5 初期同步与冲突

首批只允许目标**只读原事实副本**，保持origin与源修订标识和受控展示；目标新增独立手录可，本机普通编辑不能偷偷把导入记录改源/变成新手录。若旧native UI/仓储无法表达只读imported来源、保留真实原字段或拒绝误编辑，先独立候选审阅/no write，不在普通Entry中伪造手录。双方明确另行批准后，才审可编辑共享记录与反向方向。相关父事实物理所在域、关联type、版本跨度和真实权限须存在，不使用同名/最新/猜的parent代替，不自动完成复查/用药或修改药箱。

首先判稳定origin、revision、payloadDigest与scope，一致则重放；更高且可比较的原版本/完整parent链才候选；同父并发、edit/void冲突、同版本异摘要、缺祖先或不同source等均保留原历史并待审（不last-writer-wins）。人工选择同源版本/显式新修订，保留两个来源分支、目标原CAS及可审计resolution id。源tombstone、用户void/restore、协调关系移除三种不同操作，不因失权/空页/未见/过期推断删除；已写事实不伴随撤权被远程清除。双方原历史/回执永不改写。

## 4. P0 私密排除和新普通归档：与T08及06f完全一致

T08已实读确认旧 `Full` 及 `HealthOnly`（仅省 W12 天气域）均走可能复制私密密文的helper，**旧合同及用户已有完整包保持原义、原字节、原完整恢复权**，绝不删除、重写、静默改名或宣称普通安全。新增 OrdinaryArchiveNext/OrdinaryOnly 是独立新格式+coverage/marker+原生普通正向allowlist，旧Reader/旧EXE/旧随附同版本布局靠标记与实际schema/DDL指纹非破坏性拒新；新普通Reader拒将旧Full/HealthOnly解释为普通。既有系统 backup=false、普通导出和Debug空HDMB不是非空档案成功证据。

普通归档只读取已批准普通域；不能走全量private copier或扫私密有无决定文件/字段/数量/大小/错误/UI。未批准的cross-reference按类型/许可本身统一拒，**不查私密目标存在**。同一普通数据下私密容器未建/有若干记录/锁定/停用/损坏/删除过程中，ordinary logical manifest/rows/attachments/output/大小和错误等不变（明确去除随机archive id/time等元数据，随机密文盐/加密不同不是泄漏）；必须实际解包、完整布局、ABI、签名、普通状态与日志合成哨兵负控。新归档零私密密文/存在性/keys/grants/objects/links/cursor/ui/计数；可分享摘要与可恢复档案不同。旧完整包如需恢复，继续其明确受保护、独立审核入口，禁止普通新格式绕过。

**恢复**：原位升级保持合法原local identity/key，不通过跨包或卸载清库伪升级；portable restore新空目标/new key/new localowner及经认证manifest原→新一对一映射，原origin/history/refs/raw digest/receipt逻辑身份原样，原tile/运行身份与当前权严分。旧R3原fact_ns不含generation，receipt_ns含generation且partition含native account/member/binding；新恢复owner计算新partition不能找到旧receipt，不意味着未入账。原receipt_scope完整链通过经合法当前holder的restore lineage proof本机只读核对，显示“历史原档已提交/当前同步待核”，不是当前ACK或发送许可；定位缺证维持未知。原已committed / unknown不能自动新队列。旧账户、binding、证书、SDK token、auth/session/cursor/任务不复活。文件发布/restore pointer/实际耐久commit点按真实读回及故障注入冻结，撤权先于发布不可见/零写，合法新发布先于撤权保留成果、不交付旧UI；不修改旧Full事后guard删除/旧family恢复合法发布保留的不同既有语义，不伪称已断电耐久。

**06f独立门**：九项先独立凭据+密钥+当前原生本人owner/恢复证明，固定读300s、写票120s且不超读grant、原凭据二次用途证明、当前本机book stamp/操作摘要、原子提交、失权即遮罩清空。普通设备认证、家人、代录、HC/BLE、私密其他模块权限不准继承；本机独立密钥、包装器、PIN、恢复秘密、权限、grant/ticket、活动会话永不进交换事实。原B2的 `b2_status.exists` 或旧完整备份行为仅历史证据，不套入手机普通功能。未来如明确获批的独立私密加密包/交互式选中交换须两个独立授权、明确受方和范围、审核及完整原修订链、组事务收据、恢复/冲突/撤权；既有 `PrivateBook.apply` 会生成本机新id/time，禁止批量调用 `b2_prepare_write/b2_confirm_write` 当成保留原事实交换。原链与本机identity/读写票另域分开；已合法外发的离线副本不可即时召回。没有自动私密交换、备份、设备或现实数据安排。

## 5. P1/P2次序与停止门（目标完备，不用计划替代通过）

**P1**：①按源和字段明确native兼容、完整/受限投影和独立版本；任何unknown/错精度/不可逆映射留本机，保留原值及失败证据；②明确组容量、源/目标关系闭包和受限外链（普通柜/报告原件需独立许可；07/SD运动会话保持原series/route/圈/区间），已知普通领域逐项native比对；③按真实构件完成非空ordinary-only档案、同包同签升级、旧版拒写、成功/故障完整恢复，独立真实双端授权与exact receipts；④ UI按自身能力显示事实有效、来源质量、是否已审、是否已入库/已发及是否已确认不同轴，能力许可独立，未知不可被绿灯替代。UI附件§5–6/§8–9补充仲裁：F业务/Q来源质量/A能力权限/S传输四轴共用显示词典但不共享账本；预览尚未冻结/未取得明确送出许可，不显示FROZEN或已入队，真实冻结才可显示；staged=PENDING，processed不等于COMMITTED，原档历史已提交另标“当前同步待核”，不由历史旧R3回执/受方预览/HTTP200得绿灯。原UI所谓background refresh仅指同一真实前台租约内异步只读worker，失焦/撤权即停止，禁止依赖后台定时/自动重新授权。普通选区仅显示允许范围与固定中性排除政策，不显示被排除私密域是否存在/条数。06d元数据/已确认候选没有真实受权PDF/原件证据时只可本机受限摘要、不得造正式桌面报告或宣称报告已同步；用户拒收与取消未送保持区别。同步中心依原R3窄路径局部承接，桌面账户/成员核对分区、原18导航与手机首页/记录/日历/我的四入口，不增第五栏、不新建全套表。
**P2**：未来逐品牌/地区/设备型号（国行OPPO、华为、荣耀、Apple生态、行者/iGPSPORT等）通过官方允许方式、用户明确范围、合法许可/真实SDK及revocation evidence、真实源身份/增量/质量；M7实际API36特定连接安全证据不足仍硬关闭，不能以bond/启动结果/任意加密声明替代。反向/双向共同编辑、附件、完整运动、真实网络拣选、普通家庭归档新scope及私密交换均单项后置授权，未获证保留关闭。无root/私有库或猜测私有协议、无真实用户数据实验。

任一P0/安全否决项（源/受方/当前权限不明、普通泄露私密及存在性、可能误写旧格式、原值或回执不可证明、未知原批被盲重发、跨库假原子、默认入口或真实设备意外可达、源时钟/范围/原生事务证据不完整）即停止该范围生产接线，保持旧可用功能与密文，报告缺证、精确源状态和安全的后继；不扩大门禁分母或擅改既有验收结果。可以继续独立纯合同/资料梳理。不得为追求“10分”跳过门禁、修饰失败或用模拟器宣称真人设备通过。

## 6. 六路分阶段执行矩阵（避免共享写状态；各路独立候选与交付）

执行分阶段统一标识：F0=冻结来源、只读静态和独立纯合成（可以在M567合并前并行）；F1=稳定宿主已确认、各端本机native候选与私密安全/普通档案验证（无真实用户数据或外发，涉及schema/IPC/feature需要明确审批和真实旧件/完整恢复证据）；F2=批准的隔离各端合成构件真实native/端到端、断点与权限；F3=用户按设备/域/方向/目标/范围逐项明确批准的实际能力与发布。F1–3不因为已有F0设计自动开始；F1独立合成native工程本身可建设/验证T08证据，但不得在证据未完成时让任何真实数据写入生产或开启正式能力。每批RED→最小GREEN→既有冻结回归；单一整合人核对Git、实际文件变更重叠与scope，禁止多个代理并行修改同一源/host/manifest/schema或触发构建/CI。

| 路线 | F0：可独立安全准备 | F1–F2：实际交付，前置/依赖/独占资源 | F3限制与验收出口 |
|---|---|---|---|
| A. H8原生来源和typed事实 | 固定f866117/1015013等实际source/P1/P2/SD接口，写独立只读mapper golden、原时间证据差异、HRS/缺测/step质量，HC现源真实引用设计；不碰App或R0 | M567宿主已合并且验证真实源/权限；先接现有HcLedger只读权威头，H8-A真实source proof后再H8-B/C native typed/手录；T08旧格式拒写及非空保全门，SD02 T01 Windows真门各自独立；和B在共同域模型边界合成不改同文件 | 按A01–21真实合成native，归原source身份/权限/单位/版本/回滚；逐域真实owner、厂商或M7证据另批，真实BLE不降级 |
| B. 普通七域M6 | 06b1/06c1冻结既有合同与差异；06c2/3/4/06d/06d1纯字段校验、时间/CAS/原始关系/统计黄金和反例，不接新业务持久化/owner | 先稳定宿主真实权限；从完成本机等价的域逐项实施native仓储、单域实际4K/16K和桌面Rust/Vue，不抢普通DB schema改造；合并各域须等E的migration/restore allowlist及旧拒写证据；由D定义公共交换，不造新outbox | 七域验收矩阵，100/101、C4整组、报告初始op、CareMoment、同成员relation等真实负控。每域合格再独立批准方向，未完成仅本机/未支持 |
| C. 06f独立私密9项 | X1私密schema/messages/stats独立Kotlin/Rust黄金，只用合成Event、原raw状态/29字段/29指标；测试private password/状态纯模型，不注册普通domain/模块、不真实凭据；与B普通经期不交叉 | 先1A独立当前本人、独立key/恢复/撤权、默认关闭的合成候选、实际安全门，才分别1–4共9项。E普通归档与私密排除需配套但**不共享数据或归档**；私密原件独立高层；X3交换仅新空合成容器、证据齐后用户另授权 | S10/E4/B10、X18为待验组；真实备份/恢复/交换另逐项批准，隐私安全任何一项失败不开放。不得乘普通双端同步扩大许可 |
| D. 单一OD1/H9普通同步 | H9-A同一envelope纯Kotlin/Rust合成，keys/digest/组账/游标/receipt、等价/冲突/撤权/旧R0拒新；与A/B共用domain schema引用/来源proof规则，不写生产协议注册或transport | A/B真实域owner和E非空保全证据、经审批native schema marker下，H9-B/C真正独立普通选区/冻结/确认/recv短事务，不调用旧codec；H9-D先现M4真双端/07b再单向typed体重合成试点，然后按域逐批复核 | B01–B21原H9真实待验，不重复计历史17/13 SQLite候选；真实每包签名/原摘要/作用域/受方receipt且授权再打开；反向、作废、共编辑另审 |
| E. T08/M8普通归档样式及恢复 | 现20/20模型冻结不重计；新增普通Only格式/旧reader拒不重解释、真实历史lineage/旧receipt映射/双水位/未知回执及错误附带引用的测试设计；不访问真实私密或备份 | 原生ordinary allowlist、schema/wire/完整DDL验证旧Full/HealthOnly另域保留；新普通归档解包/真实非空SQLCipher、Windows/native source/目标、同包同签API36 4/16KB实际升级、失败恢复及old EXE/APK不可写；独立源/target/独占资源 | T08原A–E、双端14真组均需实测，恢复后active grants/token/cursor不复活；原普通档案保全+用户签核之后方具备对端可恢复性 |
| F. UI、集成和验收发布 | UI-G0/UI-S1纯布局与F/Q/A/S词典、i18n/主题/非敏感路由和去敏状态向量；旧页面源与截图参考、失败/焦点/缺测/空值合成状态；UI验收脚本仅命令发现、实际构件证明模板；不创建产品route或读真实数据 | UI-G1公共MainActivity/ShellState/Desk/App/readGeneration、导航和共用原生DTO由唯一owner；A/B/C逐领域各自组件，H8/H9与E真实native scope/restore门过后再接UI-S1/S2，不让前端生成权威op/receipt。真实原生普通/私密失权、双主题/中英/折展/IME/读屏/焦点、Windows WebView2/DPI及SDK36两页现场验，F负责联调与证据分流 | 实际T07/T11、T09/T10及相应T门：320/360/412/344dp、599/600与839/840、真铰链和topResumed/屏幕/PIN；桌面1440×900/1280×720/853×480与100–200%DPI；100/130/200%字体、对比/键盘/真实读屏、无明文失权显示。T09固定真机Release万条合成记录/≥30轮，p95冷启至锁页≤2s/本机保存反馈≤300ms/90日趋势≤500ms目标仅实测认；真机/Windows/发布另授权，未验能力明确关 |

各路线是互补子任务，不允许A把事实写入B/C第二账本、B另造同步、C挂普通H9、E重新解释旧完整档、F将未支持模块/保存/审核/收据标“可用/已同步”。六路是可调度的实际工作包，不是必须同时全席占用的代理数；UI附件§8.1所列7细分工作队归并到这里的B/C/D/F，普通B域下各子任务按容量/CAS先B1/C1、C2/C4先于依赖其水量的C3、D0/D1在真实媒体/关系门后逐步进行，公共UI统一F。用户已批准的CI拆分专项另线，仍需总负责人按当时实际并发限制错峰，不能另开第七队而越过工具席位上限。六路可以分别由独立代理完成纯合同与开发设计，宿主公共接口、持久化schema、版本marker唯一责任人合成；当达到实际Windows/手机验收阶段按机器资源、真实隔离目录和serial统一串行/并行的现场许可，不自动起用户机器。真实资源当前不可用则只做F0，不以云端代真机。

## 7. 10分设计审查矩阵（沿原v1.5六维100分，产品分数另计）

| 原维度，10分换算 | 本次设计完备要求及明确归属 | 真实产品证据/否决条件 |
|---|---|---|
| 功能与便利 20/100=2.0 | B七普通域和C九私密项完整；A原始来源与本机唯一事实、F四入口/原18导航、逐域原始详情、D显式人审，用户不依别端使用本机 | T02/T11各已选域真实native+UI，新增源/能力未验必须关闭，不用stub作功能 |
| 契约与一致 20/100=2.0 | A/B/C/D精确原事实、origin/operation/group/batch/digest、单位/原文/日期和修订，OD1=H9的一套协议，旧R0不变，回执/游标/状态不混 | T01/T05、H8/H9同版黄金与原生提交、旧R0拒新、原源不伪造，重复协议或丢原值否决 |
| 权限隐私 20/100=2.0 | A/C/D/E/F真实owner与分域权限、取数/发送/接纳分别授予，普通输出严格零私密/存在性、独立私密密钥与恢复安全。失权前后/一次许可/设备硬围栏裁决 | T03/T04及06f S/E/B，普通archive真实解包和私密安全；任一隐私/越权不成立即禁止开放与发布 |
| 折展与无障碍 15/100=1.5 | F保现有theme、手机四入口、原桌面框架，真实铰链/尺寸/IME/中英主题/200%字体、焦点与失权树、实际四轴状态细节 | T07/T11真实折展/分屏、Windows DPI/WebView2、读屏/键盘和锁定，不用线框或固定viewport冒充实机 |
| 断网与恢复 15/100=1.5 | D/E source与export/processed/committed分离；原frozen/未知精确核账、同库事务、OrdinaryOnly旧件拒写、真实保全及新owner/新key、旧信任不复活 | T06/T08实际非空、同签/故障/回滚/旧reader/真实端间回复；fixture/旧档复制/历史receipt不计真实ACK |
| 性能与可维护 10/100=1.0 | 六路独立工作包/共享接口唯一owner、严格锁与依赖定位，F真性能预算，不删旧证据，M8与实际CI/发布门独立 | T09/T10，实际构件/签名、合法真实源/device、真实终端和性能RSS/帧/耗电/失败；设计式合成工具不计发布 |

**交叉审查结论**：在本文P0仲裁正式生效且五附件固定版本的范围内，按原6维100分核对方案覆盖与可审计执行路径，可作为**设计完备度10/10目标的已审实施总纲**。这不代表协议/加密格式已经逐字冻结或可上线；需要实际工程细化与门禁的部分已显式列为前置和停止条件。**产品实测分数未评**，不把未实现功能的计划或合成绿写为功能10分。安全P0任一未通过即禁止发布。各专项测试分母独立，历史证据按原范围保留；静态遍历、24+18私密、44三端、14档案、16 UI等待验case不得相加作成功数。实际执行按适用项成功/失败/不适用/未验证分别列证据。

## 8. 最终冻结与交付规则

1. 每工作包先记录真实source/tree/parent、实际关键文件hash、共同合同与golden输入sha256、依赖锁与工具链、边界/目标域、关联前置证据、允许写变更文件、隐私/设备许可与停止条件，先RED再GREEN，真实旧回归按原范围。无凭据/真实数据夹具；不读取外部账号或关联领域。
2. Android/Windows后续同一候选真正构件：APK app/test或EXE SHA/签名、构建feature与权限/manifest/DEX/ABI、Android实际SDK36、白名单隔离设备serial、真实getconf 4K/16K与禁16K兼容、正常系统凭据；Windows实际隔离/合成数据库、确切产物、正常验证、旧EXE、独占资源与启动/关闭证明。测试真实类/方法数量、命令/退出码/失败日志及合成哨兵去向，T08非空保全同包同签证据独立。CI只在用户约定的里程碑窗口，正式PR合并基于实际最新head/main适用门禁，不因这份计划或设计附件宣称完成。
3. 所有诊断和日志脱敏且不记录真实敏感事实、密钥或身份；私密内容与存在性永不出普通渠道。只读历史证据不是活授权；失败记录不擦掉，旧备份和真实数据库保留，不借用户“继续推进”绕过必要的授权和实测。
4. 整合裁决顺序：总纲匹配各附件冻结SHA；同领域专项负责实现细节，与总纲仲裁冲突以本总纲为准。新增变更须先更新明确版本及理由、证据、兼容与测试影响，不能静默分叉共享协议/归档/身份；给六路代理分工时引用本固定SHA，根线程汇总并负责最终整合与交付。

**本次为跨专项文档审查与统一计划。** 无生产文件、真实数据、真机、Windows、网络、Codex、远端CI或main修改；所有未来工作均按实际约束和上述阶段执行。
