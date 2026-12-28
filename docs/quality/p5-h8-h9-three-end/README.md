# HealthDesk · H8/H9 三端统一接入、普通健康事实及确认同步实施方案（2026-12-29）

**本次交付：基于现有代码的专项实施和验收设计，非产品同步实现。** 保留既定 H0–H10、M5/6/7/8、07a–d、SD、T01–T11 原编号；以下 H8-A 等仅是这些门禁内的实施包。桌面、手机、采集端分别独立程序、独立权限和加密存储；统一的是真实事实含义、证据、版本及可验证的交换/回执，不是必须通过手机、不共享进程或数据库、不指定桌面为所有数据的永久中央数据库。已有本机功能继续独立使用。本次不改生产源/协议/数据库、不给厂商/BLE/网络/真实设备权限、不改主线/CI、不启动已关闭的用户电脑或真实数据，不创建新Codex任务。**默认新数据源和新交换方向仍关闭，06f永远不能进入普通来源/同步合同。**

## 1. 当前准确水位和差距

|冻结对象|已核对的实际范围|当前裁决|
|---|---|---|
|[main 3a02888](https://github.com/ybochuan/HealthDesk/commit/3a028883af3fdcb542fd90e47a155d7b21e8b132) tree a61adbe3ae08aba4ae6f2f497c1c6d46a2d5fc80|D6及M1–M4已合；#19/#31历史合并CI绿；主线 R0/R2/R3 已有普通测量、手录体重、原位对账/回执|合并源码不等于真两手机LAN、正式BLE或完整新构件/发行。|
|[PR20 b34ecaf](https://github.com/ybochuan/HealthDesk/commit/b34ecaff306678acbdfecf8f33edacfe5873b059) tree 96bf7abe9f8bdf95315717c7a091c38a4be79f3d|正式待合候选，产品与冻结80098/b860及04839 test-only一致；235/235新合成/纯合同与原R0，依赖及围栏核查见其证据文档；此前不同构件M5最终冷4KB/16KB 1/1各一次、M6最终16KB原生17＋前台1（32阶段）＋A/B/A3＋真实锁屏8、M7最终16KB7＋5按原包保留|不是该PR新安装/全部原生复验；M5原两次冷权限夹具RED及73f teardown RED保留，两日source-incomplete仍review；M6/M7新4KB未复跑。实际PR/CI状态按晨报实时复核，不将此方案当CI通过。|
|[f866117](https://github.com/ybochuan/HealthDesk/blob/f86611719c006665aa76f2d3c4000604153ae2de/mobile/health-source/CombinedQualityReview.md)|14个独立来源main Kotlin文件；HRS拒假零与SourceMomentV1，37 JVM、12旧冻结SQL探针、M7承接8，原冻结P1/2 Kotlin 92/107/126及R0按该文档实证|standalone，不在main/PR20 Gradle/App中；real Owner/Storage、真实源、真实数据接入未开发。|
|[1015013](https://github.com/ybochuan/HealthDesk/blob/10150133290f2c69fe38ac3abed83a0539ee2b26/contracts/health-exchange-p2/COMBINED.md)|P1两端92、P1b17+5，P2a两端107、P2b两端126，原R0全向量；保留原数据类型/时间/字节边界|隔离 Kotlin/Rust evaluator，不是正式wire、ACK、原生账本或生产传输。两套输出DTO并非新协议。|
|[882d548](https://github.com/ybochuan/HealthDesk/blob/882d548e14ddd4b3031a0cf38870a38db00dc416/contracts/health-exchange-p2/desktop-handoff/README.md) 与 [ed4adf0](https://github.com/ybochuan/HealthDesk/blob/ed4adf0199c2ce5ae9242f03644d8a9e0f3437cc/contracts/health-exchange-p2/desktop-handoff/atomic-review/README.md)|17 Rust测试（真实旧R0/旧投影+合成review）/13真实SQLite内存事务测试，预授权负控、组原子、one-shot跨代与restored history检查|不等于新typed生产SQLCipher持久库、native到账、真实授权及真实传输。两者只在独立分支。|
|[SD01见证17241af](https://github.com/ybochuan/HealthDesk/blob/17241af2d2dbda10c3f2432f20d34ae822e36fbb/docs/sport/source-clock-witness/README.md) / [SD02 T01 2518352](https://github.com/ybochuan/HealthDesk/blob/2518352212ec5e0c0941e72a15eb86c5c0161a16/docs/sport/sd02-t01-tx-helper-evidence.md)|原18文件SHA共同生成、实际Kotlin新增5组，桌面有限Rust FIT parser UTC；[4d7eaad](https://github.com/ybochuan/HealthDesk/blob/4d7eaad4369222d6c4a2e14de9b716d54c0d5cec/docs/sport/sd02-t01-linux-core-closeout.md) 真Linux core 19正向+两默认OFF负控|旧Activity事务抽取非全新typed运动入库，Windows正式T01与新schema/marker(+3200未批准)/备份旧EXE/新运动UI和同步待验证。已有TCX手录路径与未来FIT/APP会话不得制造两套权威。|

以[84b16e9 H0–H10 原矩阵](https://github.com/ybochuan/HealthDesk/blob/84b16e9d6135f105f6b4357893c897e6e4323d69/docs/quality/p5-m5-m6-m7-unified-handoff-matrix-20261228.md)及[784ae38进度](https://github.com/ybochuan/HealthDesk/blob/784ae38b0482169034adc45fd950850d1bb4a83e/PROGRESS.md)保留历轮证据。当前静态复查发现：现有main与PR20的15个关键桌面/手机旧核心blob相同，其中11个桌面关键blob在ed4adf0也同源。通过连接器按精确ref读取46个实际文件，与非截断Git tree逐路径blob核对；[source-map.tsv](source-map.tsv)列出全部commit/blob/path/职责。源Reader、P2b、atomic review三个独立文件均不在main或PR20实际树，不能把原独立合成候选当作产品已接线；M5/M6/M7对应现有实验源码在PR20中，未在当前main。

## 2. 现有实际实现必须承接，而不是新建平行系统

|现有路径（完整精确blob见source-map）|真实代码能力|承接设计 / 必守边界|
|---|---|---|
|Android `MemberGate.kt` 的 experiment/ExperimentLease/authorizedWrite、`LeaseArbiter.kt`、`Scope.kt`|native前台/焦点/系统凭据/屏幕和成员租约；commit线性化，旧请求/旧epoch不能deliver；SYSTEM与MANUAL、SELF与DELEGATE分开，系统源只本人|来源授权和交换授权分离；每次I/O、读历史、确认、提交发布前后由真实owner验证，不让UI或响应声明代替。采集端若为独立程序须自己的native owner及合法主体绑定；不拷手机租约。|
|Android `MemberDatabase.java` / `MemberStore.kt`|Room v6: member、weight_record/revision/draft、home_layout/item/receipt、weight_outbox；成员SQLCipher、noBackupFilesDir与原生密钥；实验另有lazy SQL表；`verifyEmptyScope`只接受空对象/已知schema|不得新建一个通用健康库覆盖原成员库。每个实际域有唯一写入入口并纳入明确schema/迁移/恢复；实验表不是已发布Room schema，不能原样无审查纳入正式归档。|
|`HcMapping.kt` / `HcSdkEvidence.kt` / `HcPlatform.kt` readFreshWithFact/scan / `HcFactFence.kt`|真实SDK证据含 origin package、Record.id、clientRecordId、可比较version、raw g/SDK double bits、原时间offset、无IANA；检查当前许可与lease；原分段裁剪和闭日总量分开|H8第一真实来源使用已有授权与账本事实，不能把HC任意Id改成通用字符串或手录；设备接收/查询时间不能当测量时刻。|
|`HcLedger.kt` write/currentSdkHead/cursor、`HcCurrentFact.kt` decodeSdkHead/classifyClosedSdkDay|现有源 cursor/event/head/seen/sdk_identity/sdk_deleted/sleep_range/step_day/visible/segment 权威；事务中原ID墓碑、版本/冲突/复扫。current仅当前已确认的Weight/Sleep摘要，读入须实际grant；没有完整可发送body，日步数当前仅分类：NotCurrent/NoRecord/AggregateGap/SourcesIncomplete/NeedsReview（已知两日raw 0/1234仍来源不完整）|不要把摘要当全原始数据/ACK；若需更多字段，扩展同一受控原生只读selector返回经证实的既有原事实引用，而非重新拉历史/复制账本。复用HcLedger的ID-only tombstone，严格原可比版本规则。|
|独立来源 `Source.kt` Registry/Permit/Sample, `Binding.kt` BoundPort/ReadTicket, `Reader.kt` stage/snapshot/view/select, `Owner.kt` Storage.commit/reconcile|现Registry仅WEIGHT/PULSE/SLEEP/DAILY_STEPS/BODY_FAT_PERCENT/EXERCISE，SDK/BLE/FILE/API；Reader为一个permit的有限内存轨迹，owner默认disabled，只synthetic可注Storage；每页≤100、最多64页、有限checkpoint/continuation、ticket/issuer/adapterVersion；本地COMMIT_UNKNOWN须精确reconcile；显式单源选择，不累加|复用其证明/分页/只读视图思路，**native原生事务先权威化**；只在独立非HC尚无原生库的来源域增加经审查的source事实结构。HC已有权威，不给Reader第二次write造成双账本；必要的只读桥与非HC新storage必须职责分离。Reader operationId/readRequestId只是本地尝试，不是跨端收据。|
|`SelectedFile.kt` ParsedFile/ParsedRecordFile、`SourceTimeEvidenceV1.kt`、`Exercise.kt`及U07|实际选中字节SHA/稳定定位符(运动session-0)、不可变快照、原时间证据UTC_ONLY/OFFSET_ONLY/IANA_AND_OFFSET；V1仅结构，不是Body或授权。有限文件语法（其他文件需自己的解码证明）、FILE必须hash，两个相同内容异字节来源不能合并|采集/桌面可分别用本机选择的文件，不要求手机中转；每次绑定实际授权句柄/字节及parser版本。FIT规范UTC/Z不等于原offset/IANA；TCX/GPX原+08:00不等于Asia/Shanghai。半开区间、原缺测与真零均保留。|
|M7 `NativeFixtureSession.kt`、`ProcessBleOwner.kt`、`NativeCallbackBinding.kt`、`SigMeasurement.kt`|仅合成owner、严格callback对象身份、单设备一次绑定/阅览，SIG weight/BP/HRS/HTS合成；HRS仅原RR ticks、接触/接收时钟，HTS可空设备local time而无可信UTC/offset|M7真实API36.0 attempt-bound link proof 缺失，仍UNAVAILABLE；不因蓝牙开启、已bond/广播名/收到frame或合成信号批准写入/上传。未来proof必须绑定实际同连接client/service/characteristic/attempt；按原始时间和真实源ID分别验证。|
|`WeightRepository.kt` change / `WeightOutbox.kt` freeze/claim/recoverOriginal/query/finish / `ManualBatch.kt` / `Weight.kt` ReceiptKey / M4 LabChannel|现手录体重独立revisionId、operation/digest、parent CAS、ADD/CORRECT/VOID/RESTORE；旧出站只当前有效head，逐链计R0 revision，冻结确切batch bytes/digest；1..100、2MiB旧限制；原binding/generation/batch/digest对账、UNKNOWN、PENDING、COMMITTED分开，旧receipt只ack原revision|这是现有**唯一**R0业务发送路径（候选隔离M4且用户许可）；保留原包/旧schema/授权/协议。源事实、M6手录其他域、作废、typed六类及运动不使用WeightOutbox，不伪造manual namespace，不把void当R0 delete。|
|M6 `ManualMeasurements.kt` ManualStore / `ManualSleep.kt` / `MotionStore.kt` / `CareStore.kt`|06e BP双值/mmHg左右/未知、pulse,bpm、glucose mmol/L场景、temp °C含部位; 06a手录睡眠/运动身体尺寸；append-only scope/record/operation(UUID=revision)/parent，原字符串/本地clock，SELF_MANUAL/CAREGIVER_MANUAL。CareStore独立照护，当前真实测量record+revision链接；无provider/outbox|普通手录始终本机独立；统一的是值语义、时间与版本历史，不是把manual UUID当厂商数字revision。先做真实同域typed只读mapper；原因/备注仅原本机，默认不跨端。温度部位在mobile scene中，桌面Entry context不能无损表示，必须新typed模型或待审，不能丢字段。血压组、睡眠/运动不拆或伪造。06b、06b1、06c、06d独立真实业务授权；外源绝不自动完成复查/服药/扣柜存。|
|桌面 `p1/web/src/model.ts` `001.sql`、`ingest_contract/r0_shared.rs` / `ingest_ledger/projection.rs`|普通Entry是五kind(bp/pulse/weight/glucose/temp)，现有固定单位、BP与glucose context，普通本机业务；旧R0 v1只weight/sleep_session/daily_steps upsert，设备专门policy android.manual.weight与既有fixture源，不接受P2/运动Session/删除|展示模型和原事实模型分离；来源绝不写成普通手录Entry，保留原始语义与可追溯派生。未获新typed存储/旧版本拒写、备份兼容及独立权限前，保持旧parser及投影不变，typed source/sequence在独立候选内准备。|
|桌面 `accounts_device_ingest.rs`、`r3_delivery.rs`、`ingest_ledger.rs`、`accounts_ingest.rs`|实际native account/member lock与active binding grant；R3 pending+显式ticket确认后成员IMMEDIATE事务提交receipt/fact/head，历史fact stable partition、receipt含generation；R2文件账号reserve先提交再成员事务，非跨库原子|复用原生guard、授权/事务/receipt语义而非套旧R0表和serializer。新typed组另schema版本及native交易（新表是已审的同一域持久权威，不是第三份账本）。R2目标reservation是意图非收据，失败后只许原目标复核，不得重定向。|

补充：普通06b1独立合同[e8da021](https://github.com/ybochuan/HealthDesk/blob/e8da02175d68f60ad0bfb0d294e84a9565656230/docs/quality/m6-b1-contract/README.md) 揭示桌面per-record expected与手机journal-wide CAS不同、100/101容量差异，不能直接复制expected或裁掉记录；普通03–06域先各自真本机权威，通过域合同/恢复再讨论范围化同步。独立私密06f[5410c8c](https://github.com/ybochuan/HealthDesk/blob/5410c8c9471fd6b9c6fbbd60c8869ca2c0fc149e/docs/P5-M6-06f-private-health-plan-20261229.md)是独立密钥、凭据及许可容器；普通经期06c1与之无互通。本专项不引入任何06f domain、源标签、字段、链接、UI存在性、数量或备份资料。普通授权不代表私密授权，绝不自动同步私密事实。

## 3. 权威事实的持久化设计（待实现）

选择：**沿用各端已有域权威、增加经审查的原事实引用和逐范围交换，并仅为缺失能力补版本化typed存储。** 不选“一份云端主库”、“所有源先写通用第二库”、“每品牌业务表”和“手机是中央采集宿主”；前两者违背独立/授权，后两者重复已有架构。独立程序在没有网络/别端时仍应完整使用已交付本机域。同一程序内一个记录的原始事实/修订/墓碑只由其所属的native仓储事务管理。各端独立持有经许可的原事实副本属于必要持久副本，不是在单端多个仓储双写，也不产生另一条本地手录事实。

|逻辑对象（职责，不是当前SQL DDL或已批准wire字段）|最小不可丢约束|
|---|---|
|本地主体与授权|account=安全管理域，principal=实际操作人，member=被测人，设备/实例=binding的传输身份；手机space/slot只是原生本地作用域，绝不用昵称/slot字符串跨端认人。可信绑定关系由两边当前native owner产生，未经用户确认的来源/成员关系拒绝。authorizing epoch/generation/permission operation/read window与事实身份分离。SYSTEM只本人；MANUAL可为被授权代录。读取源权限不等于送达权限。|
|原事实稳定键|本地授权member分区、真实provider+region+稳定source instance、经验证issuer/origin、domain/kind、原external record_id/稳定locator；provider身份必须来自原SDK/句柄/签名或选择的文件实际digest。另留transport/relay, adapterVersion, grant provenance。不把接收路径、batch_id、uuid操作号、临时设备名称、采集时刻当原身份；同底层源经不同传输路径只有可信归属证明和明确绑定关系时才协调原身份。接收方按自己的合法member mapping存本地原事实副本，原出处另保存。|
|原修订与墓碑|保存原client ID/可靠正数字revision及原始字面值和原始digest；手录op UUID/parent与厂商 revision 分别保存，不相互冒充。HC SDK ID-only删通知只能由既有原生source规则解释，保留删除位置/可靠元信息，不猜v+1；同一原ID迟到旧回放不复活。设备缺稳定ID/测量时钟时保持只读待核；文件hash+locator无client/version时精确同字节回放幂等、异字节不能推定版本。墓碑是来源撤销某条事实，用户普通作废/恢复是本地有父修订动作，权限撤回是禁止访问/传递，并不等同删除数据。|
|原payload与时间|保留原文字/原单位/原小数尾零、原UTC、可空原offset秒/可空原IANA与时钟类型：SOURCE/RECEIPT（接收时刻）各分离；未知不补。端上规范值与单位换算/舍入版本只作视图，不回写原文。SourceMomentV1仅当前毫秒/整分钟±14h结构；SDK本地可能更宽，超域留native原证据/待审，不降级时间精度或把证据形状当授权。P2a较高精度授权内REVIEW与P2b DENIED原保留，正式准入均毫秒。|
|多分量/区间/系列和质量|BP收/舒（可选MAP/辅助pulse同组），温度真实测量部位，血氧点/系列，体脂百分比与体重组关系，HR瞬时/运动/连续样本及原附属RR/energy/contact，血糖指尖/CGM间质液分开。睡眠stage、闭日步数/原合计及来源证据、运动session/lap/segment/route、原样本ID与时间保持独立。P2已冻4096/512B/2MiB检查和R0既有限制各自适用，不截断、拆组或混合同；无记录/null/真0/GAP/provisional/source-incomplete明确不同。P2组内结构和授权全部可证，整组待审/接受。原数据质量、用户复核、传输状态三种不同状态，不能把ACCEPT当同期临床判断。|
|派生视图/可逆协调|一个源事实引用，至少绑定原键＋原revision/operation＋original digest、mapper/algorithm version、当前授权/质量；优先查询现有原生权威head，不复制SDK历史。需要新本地typed事实时独立schema、同成员加密事务、显式旧版拒写/备份兼容。展示投影只消费经授权且有效的事实，用户选择源或待审，不与原日志双写。|
|源增量事务及独立外发日志|source native commit以当前owner/源/adapterVersion/原cursor/序列验证并持原不可变批；fact/head/tombstone/cursor＋本地操作journal必须同一实际原生事务，失败回滚。checkpoint只在完整页链和最终确认后推进；过期无有效关系时REBUILD，不丢墓碑。原operationId精确对账：NOT_COMMITTED只能真实证明无写，异常/撤权后提交结果不明为UNKNOWN。Reader重启后内存pending消失，原生durable operation和当前合法holder才能查询，不根据Reader phase重造新批。外发另有独立选区确认/出站批/receipt，不因本地commit而产生发送许可。|

### 3.1 不同来源接续顺序

|路线|第一轮可开发承接|真实生产关闭/何时进入|
|---|---|---|
|HC（M5）|首先现有HcLedger→已确认weight的只读source引用，Sleep endpoints/stage合法评估后，再做步数分级状态。读取时重新验证实际SDK许可/当前cursor serial，保留现真实有效/待核对象和墓碑，不改原写入。|正常系统权限、逐类型读、重启/撤权/无记录证据后才本机展示；原来源不完整步数保持review。不直接扩R0或发送。|
|文件（U07 + SD）|实际用户选中的本机文件字节hash、解析器版本和stable locator已冻结；先选择已证交集，不重复开发FIT parser。采用[SD01五组见证](https://github.com/ybochuan/HealthDesk/blob/17241af2d2dbda10c3f2432f20d34ae822e36fbb/docs/sport/source-clock-witness/README.md)与原先18SHA；桌面SD02按现T01门禁后推进，不提前启marker/schema。|按具体格式、范围、原文件授权及原始字节证明；某个格式另一端未实现时只本机，不用另一端预期facts冒充真实parser。|
|BLE/M7|先继续合成回调/元信息/权限测试及P2a/b型事实映射。BP/温度/心率原始组、体重与可选辅助字段不伪称BCS测量；设备无可信测量时间或稳定ID不可形成可交换事实。|真实 API36 attempt-bound安全证明目前缺失，保持硬关闭；USB/NFC/SPP/WiFi等预留无读取；不得重置荣耀旧配对、使用隐藏API或猜协议。|
|官方APP/API|华为、国行OPPO、荣耀等按新版正式文档、地区/型号/授权范围；行者/iGPSPORT先合法导出/文件，保留官方路线研究；Apple生态仅合法可读/导入路径。复用Registry/Permit/BoundPort而不创建每品牌业务结构。|PLANNED/UNAVAILABLE；必须逐厂家拿到真实可许可读、有效token/权限撤回/原ID/增量删除及限制证明。没有用户实际授权则无调用，更不访问私有App库或凭据；正式联网另批。|
|普通手录（M2/M6）|本地权威在各程序：先旧体重（真实R0已有）、06e四指标与06a睡眠/运动/尺寸读入共享事实语义，分别保留原域版本、源身份和输入scene/date-time精度；普通新域用自己的已审native合同。|所有除原M4体重的跨端能力保持off，候选P2只是外源类型资格。M6普通域不借HC/厂商许可写入或传送，未完成业务域先独立本机；专有药柜/照护/私密规则不接普通源。|

## 4. 去重、修订、删除及跨端冲突裁决

以下规则先在冻结合成双端合同定义后实施，不以一个宽松的normalize覆盖原P1/P2或原R0。任何前史关系计算之前先校验当前合法holder、member、source/issuer、metric/operation、grant、proof和半开范围；DENIED不能泄露历史存在性或原值。

1. 精确同源去重：相同stable key且同可靠版本与相同原payload/digest，精确回放只引用原事实/原结果，不新增head或业务数量。重放不同payload/同revision冲突；同client且更高可信版本才追加新修订，同client低版过期；client/原身份/来源不匹配、版本无法证明或候选不可比，整组待核，不用到达时间/数值相等/last-writer-wins自动覆盖。既有HcLedger的admitted head/冲突/墓碑优先，不能靠只读mapper重新解释。
2. 同源转发：保持真实底层origin与transport relay信息；手机从HC收的源如果桌面从合法另一渠道收到，只有来源归属证明相同且能明确当前主体/record/revision时才可建立同源引用，否则分别保留。传输的batch/digest/receipt id不同也不能创造新原事实。避免双端往返把自身镜像作为新source回灌。
3. 异源协调：手录同一时间或来自两APP/两设备同值不是同一事实；L2原字节+locator相同可精确幂等，异字节但相同运动事实仅待核；L3候选同一次训练/测量的关系需可撤销用户核对，不删除任何事实、不猜来源或时区。闭日步数不多源相加、明确主来源与覆盖；同一运动两个源不重复累计圈/时间/距离；体脂/体重是独立值，确有原测量组才关联；辅助pulse不作为另一个独立HR。缺测不能作为0进行图表统计。
4. 普通手录双方独立：首批将记录origin保持为原写端，另一端获准后仅只读原事实副本与来源展示；允许本机新增普通独立手录，不把副本或投影改成新测量。后续若确需跨端编辑共同记录，另定方向+权限+native expected parent→新修订+操作人证明；双方持同parent提出不一致修订，保留分叉待确认，用户选定后新增显式resolution revision；不复用另一端per-record/journal-wide expected，不按最后时间自动裁决。
5. 删除/作废：旧R0 v1永久upsert-only。未来typed tombstone必须来自真实来源或普通本地有权操作的明示修订；明确删除操作、原稳定键和可比证据、范围内授权，不以本地隐藏/没有记录/旧source token超期冒充删除。旧版、其他来源、其他成员不得受影响；新协议未协商、旧接收方未验或ID-only删除外发契约未确立，一律保持本地墓碑/待审，不转换成空值或负数通过R0。

## 5. H9 新版本双端确认协议（设计门禁，不是已上线wire）

采用既有R3的安全原则而不是直接扩旧R0 payload/namespace：先冻结**新的双语言版本合同**和独立typed schema，默认OFF，协议/类型/时间精度/方向/权限/限制及摘要必须显式协商。对端只R0时，原已合法手录体重仍走原R0，其余类型、元数据/删除和接收端没有实现的方向不发送；不默许降级或伪装类型。新合同的真实身份来自native binding，发送方声明不可决定接收成员；不会拿现有R3会话、测试Grant或本地source permit当新方向的开放。数据授权另于连接授权，用户须明确知晓源、指标、区间、数量、方向、目的成员以及原单位/质量冲突。

|步骤|发送方（采集端/手机/桌面皆可，只在将来对应方向获许可时）|接收方（独立程序）|
|---|---|---|
|协商/准备|本人或合法普通代录按具体域，当前授权绑定、对方native身份、协议版本和功能集合；新类型/旧版不兼容立即停止，原R0不变。|真实账户/principal/member/active-binding/epoch/generation、read/import scope、协议及方向一起校验；先证明本地有兼容的原生schema并明确确认策略。|
|明确选集→冻结|在当前原生lease下从域权威选确切可交换head/原payload，审核显示真实源/类型/范围；取得针对原目标范围的确认后冻结immutable bytes+digest+protocol version+source identity+original record/revision+batch id及唯一scope/direction。该批与源 cursor/Reader Commit不同。编辑、切成员、锁、撤权、目标/版本变化后旧确认失效，不改旧批内容、不自动发。|合法身份检查通过才允许读历史或创建pending预览；验证全组及可比事实、匹配scope/版本、内容完全只读；PENDING不是应用或预约成功。取消/过期/错误范围使单次ticket失效。|
|用户在接收端确认|提交调用需真实前台、当前grant/claim token，明确一次发送；网络不在DB事务内。发送前重新核对冻结原状态、目标与当前资格，若已变不能悄悄重新生成发送。|受控native确认票据绑定同一组/目标/原digest/当前权限代次；账号grant锁/guard及成员事务，重查冲突、整个原事实及原修订/墓碑/投影索引、对应receipt与一次许可消耗同一事务提交。新typed表需真实SQLite/SQLCipher故障、schema与旧版拒写实证。R2 reserve只保留原目标意图，不能算commit。|
|提交与准确回执|只有经认证的对端且完整配对原协议版本、binding/generation/batch/digest、目标及范围的结果，才能为确切原revision标已提交；PENDING与已提交分开；晚到rev1结果不能解除新rev2待审标记。|只有actual native成员COMMIT、完整不可变事实/receipt/身份核查后才产生真实COMMITTED；Seen/Preview/fixture ACCEPT都不是ACK。回执逻辑scope含授权代次/内容摘要，事实stable partition不因原合法授权续代而重记；一次许可稳定partition耗尽后续代不可重获。|
|失败、紧急锁、撤权|无明确提交证据时UNKNOWN/待原批对账；不重试、自动重配、自动生成新batch、迁移绑定、跨成员查receipt，不能把不见回执推断未送达。当前合法授权只查原冻结binding/generation/batch/digest，若不能证明仍冻结。|提交前撤权/异常整组回滚；提交后撤权/返回异常保持已提交事实但不泄露/不发旧ACK。原接收日志/receipt仅由合法native holder精确历史查询；错误/缺回执不是未提交证明。若重启恢复定位，保留原事实与处理历史、独立新owner授权，原live grant/票据不恢复。|

**首批传输范围**：现有手录weight旧M4完整实际双独立Android16/Windows局域网与07b双桌面核对先补证，仍不扩旧合同。H8真实native体重本地与H9新版本后，选择一类明确只读的源体重、一个方向、普通成员前台确认、合成隔离构件做新类型最小试点；Sleep、steps（完整可信日）随后。之后分别启用P2a与P2b合格类型、完整运动Session和06e普通手录四类，按各自数据模型/权限/实际设备、跨端重复和恢复证据逐类开。双向普通事实编辑/删改是更晚独立能力；任何未证厂商/私密/后台方向禁止。真设备、真实局域网与真实数据读取/发送必须单独授权，不能由合成试点推出。

## 6. 分批实施与明确的完成定义

不推翻原总路线：**合并稳定宿主与T08非空保全硬门禁 → 各端本地权威及类型 → 交换合同 → 受控真实端对端 → 按类型/厂商/方向逐步开放**；可以在云端对冻结源做H8/H9合同与本地设计/合成测试并行，不等待所有厂商，但没有上述前置不得接真实数据/开启发送。实施者每批先冻结实际代码、RED/最小修改/GREEN、回归与负控，真实Windows/Android原生门禁由后续明确授权的独占合成环境验证；不重复已完全相同产物的历史用例，也不拿旧产物充当新成果。

|实施包/优先|工作、依赖、可并行|必须产生的可核验出口|
|---|---|---|
|H0–H7 / P0|PR20精确main/head及实际CI，不改变候选；保持普通APK/default关闭、M5/M6/M7互斥、真实源和新方向off；H7新五路真实Release仍独立待门禁；按影响范围补最新原生4K/16K。|源/tree/锁/构件+签名/设备+页和退出真实绑定；#31旧CI不替代#18真正Release，PR20新结果实时查；既有证据保留。|
|H8-A / P0 源地权威|先明确统一来源adapter→现有HC ledger权威引用；实际原生MemberGate当前lease+permission fresh，不接Storage第二份写入。既有文件Reader只读或新域原生authority评审。M5 H4结果与H1冻结合约提供前置，H2真实BLE仍阻塞不拖HC/文件。|新源测试实际验证A01–A15，真实同成员SQLCipher当前头、授权变化、重启/游标/墓碑/无值；quote raw g/UTC和真实ID。原05e SDK4/16KB及当前受影响native事实按实际APK严格复验。|
|H8-B / P0 各端独立typed事实契约/存储|P1权威三类、P2六类、SD共同运动的原payload/原时间/分组/quality模型对齐；现有源Registry不含BP/SpO2/temp/glucose，新增类型通过一份共享新版本合同再逐源域扩能力，不能只加字符串枚举。真正缺失的typed权威采用native schema migration/旧版拒写/加密/保全，原R0和已存在HC/M6/Activity账本不重建。可和正在做的T08/SD/M6专项并行合同，不提前生产接线。|共享Kotlin/Rust同向量、原P1/P2/R0回归保留；native真实Android Room/SQLCipher和桌面Vault实际故障回滚、旧schema/旧EXE拒写/非空恢复、跨成员；A16–A19、A21等实际门禁。SD02仍需真Windows T01及后续schema批准前置。|
|H8-C / P0 普通手录和对账/展示|复用Weight/M6普通各域仓储，显式来源标签、原单位/上下文、revision/parent差异、只读交流模型，不强写旧Entry；照护仅引用有效同成员本地record/当前rev。新普通域先本地完整交付，06f排除。|实际域A/B/A/编辑/作废/恢复/历史/错源负控、睡眠与运动半开、温度部位/血压组/缺测质量、原UI和无障碍；A18–A21。未验证领域显示“仅本机/未知”，不宣告已同步。|
|H9-A / P0 新协议纯合同|H8类型/身份/版本/范围成熟后，冻结新协议版本、capability/direction、规范字节有界、raw/typed结构，完整可验证授权前无读/关系、全组失败；旧R0不改。暂时离线实现双合同和test-only负控，不开transport。|两端Rust/Kotlin相同黄金/反例、真实旧decoder拒新、B01/B02/B04/B07–B09/B15–B16；原合同全量（1015013、f866、T01等独立报告）保持。|
|H9-B / P1 native发送端|复用原WeightOutbox的冻结/claim/token/UNKNOWN/reconcile思路，不调用旧codec或旧outbox实现新的域。从已确认合法typed记录出发，选集→原批→独立成员加密outbox，并验证backup非空可保全。|B03/B11–B14/B18/B21真实原生回放、掉线、旧receipt/旧revision/切成员/锁屏；原M4回归，受支持T08保全及同包同签实际升级通过前禁止进入真实数据。|
|H9-C / P1 native接收端|原Accounts/Vault及MemberGate真实授权+原子交易原则；先882d548/read-only与ed4adf0成员组原子合成，后新typed表与独立确认/实际收据。原scope单次许可与R2目标预留不变。|B04–B10/B11–B15/B17–B18真实SQLCipher交易、write fault、commit前后撤权、掉盘、重启/回执、保全与旧版拒写；只返回实际已提交receipt，不给旧R0或M6照护错误确认。|
|H9-D / P1 真实三端/双端接线|单方向限定合成域，实际相应两端独立构件与真实合成隔离授权；原M4双机LAN/07b双桌面、07c逐合法体重、07d逐域新增按现流程；培养反向方向前另批协商。|至少B19–B21，记录两端实际收发前后源事实标识/原raw/原时间/归一化值/版本/确切receipt摘要、撤权和再读；跨端不重复/不串member/无隐式后台。冻结实际源/SDK/签名/协议、真Android与Windows，不能用公共网/真用户健康资料或模拟ACK填缺口。|
|H10 / P2 厂商/真实设备|逐具体型号、地区、公开SDK/API/条款/权限/实际证明，经用户单独许可；可并行做合法文件与公开资料研究、不涉及真实账户。|C01/C02，型号固件/实际官方授权及撤权、同源识别/数据范围/端对端真实证据；本次不改变关闭状态。|

[acceptance-cases.tsv](acceptance-cases.tsv)为新增44项明确**待运行**的合成/native/端间场景，H8 21、H9 21、H10 2；不是44个已经通过的测试，不创建第二个业务evaluator，也不重复给旧runner计新成绩。实际执行者依原冻结机制实施参数化失败/成功负控，包括真正原生错误前后的事实数、head、cursor、receipt、scope与当前可读视图（未授权仅中性），不只比UI文案。

### 6.1 可复用的实际前置入口及门禁

- H1 合同：`bash contracts/health-exchange-p2/check-combined.sh`、`python mobile/health-source/check-combined-quality.py --deps <locked jars>`，严格固定真实源/依赖、原R0；P1b桥、现有规则勿复制；新增跨端合同必须真实Kotlin/Rust同向量且默认不发送。
- 桌面候选：`bash contracts/health-exchange-p2/desktop-handoff/check.sh`、`bash contracts/health-exchange-p2/desktop-handoff/atomic-review/check.sh`，17与13测试原范围；新增生产SQLCipher须实际Accounts/Vault原生许可、真实事务/故障及Windows复验，不把内存夹具作收据。
- M5原验收 `HcCurrentNativeLedgerTest/HcCurrentFactTest/HcFactFenceTest` 和 `p0/hc05e/hc_final_ui_grant_probe.py`，API36真实独立合成4K/16K、正常公共UI授权、撤权后零可读，不使用真实用户权限；保留原真实合成冷RED及后续独立GREEN，保持原步数缺口语义。M6/M7沿原H5/H6配置/测试及 `m7PlatformContract/verify.py` 独立合成、真实GATT关闭不降级。SD按[T01真实门禁证据](https://github.com/ybochuan/HealthDesk/blob/4d7eaad4369222d6c4a2e14de9b716d54c0d5cec/docs/sport/sd02-t01-linux-core-closeout.md)推进。
- T08/08a按[非空保全8853053](https://github.com/ybochuan/HealthDesk/blob/885305350bf3c95423d284ba494e0963106150fe/docs/P5-M8-T08-nonempty-archive-preservation-plan-20261229.md)及[同签升级4eeb5d2](https://github.com/ybochuan/HealthDesk/blob/4eeb5d2312efd753303dcd3015b2d94e68f0766d/docs/P5-M8-08a-synthetic-upgrade-pair-20261229.md)当前两工具门禁；实际非空archive和合法同包同签升级仍BLOCKED，不清库、不用卸载冒充升级、保全原日志/绑定历史不恢复活许可。正式发行按原M8全部适用门禁。
- H7/CI及真实终端环境由各自负责人另行执行。本文件仅静态对照和计划，不重跑已经归档的证据，也未新触发远端测试。

## 7. UI与工作台的共同数据状态约束

三端按自身功能布局，不要求相互依赖的UI。已授权的来源详情显示真实取数方式、兼容状态、scope与最近有效同步/读取时间、数据种类、原单位和质量、冲突待核与去重解释；连接成功≠有记录≠数据已同步；把仅本机、部分/来源未知、待审、待发送、已收待确认、UNKNOWN、实际已确认分别呈现。查询之前没有当前许可时只中性状态，不能显示上一成员统计或privileged记录；真实撤权后不显示旧缓存，不自动重新请求。失败界面仅给可执行安全动作与通用错误码，不能将无记录/零值/权限不足、真实原单位与显示规范值混为一谈。运动工作台只消费有效会话+原series/route/圈分段引用，普通健康首页不强塞源细节或把同源重复显示为额外测量。

## 8. 结论

本轮确实完成了46个精确源码/合同blob的静态对齐、15个现有关键文件的主线/PR一致性及11个桌面既有文件的三树一致性核对、44个待验用例的分组/编号/字段静态核查和此实施计划。没有新native构建、真实运行或生产修改；全部未实施功能保留待验状态。第一件可落地的实现是H8-A **只读接通现有M5 native源事实到共同证据合同**，并为有效体重、睡眠、步数质量和原生撤权通过真实原生测试；其次并行H8-B/C各端独立存储和普通手录域。H9新版本/方向与真实传输坚持后置，原R0/M4不扩权限，厂商与真实BLE保持关闭，06f永不纳入普通源交换。
