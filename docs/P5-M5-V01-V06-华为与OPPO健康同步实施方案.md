# HealthDesk · 华为运动健康与 OPPO 健康同步实施方案

**V1.0 评审稿｜2026-12-28（北京时间）｜P5 v1.5 · M5 独立增补 V01–V06**

> 建议首项验证国行 Find N6 上的 OPPO 健康能否按类型写入 Health Connect（HC）。华为也先看是否有官方 HC 通道，无法证实时以获准的 Health Service Kit Android SDK 为首选直连候选。每家单独判断，若直连接口未获准且无可靠 HC 来源，只评估用户明确选择的官方原始导出。没有合格文件即显示“暂不支持”。本稿冻结合成契约。两家均无可上线的读取、留存或发送组合。

**评审入口**　先读第 2 节判定路线，再按第 8 节排任务，第 9 节逐条取证。第 3–7 节定义将来的行为。冻结指本稿的合成接口和验收口径，未冻结产品、SDK 或厂商授权。P5 仍为 50 项、T01–T11，原工作清单不增减、不打勾。05e、M6、M7、M8 各自收口。个人非商用、私有、离线优先，compile/target/min SDK 均 36，仅 Android 16/API 36。

## 1　基线与源码审查

[计划分支的固定快照](https://github.com/ybochuan/HealthDesk/tree/89c64bc05450ff93869d91dbf5f770ca18618b5f) 为 `plan/p5-m5-vendor-sync-20261228`，GitHub ref 与云端工作树初始 HEAD 均为 `89c64bc05450ff93869d91dbf5f770ca18618b5f`。从 `b7f422619aef3fff37c2aed776514a12c32821ea` 至此只有两次文档提交，净新增 `docs/P5-M5-华为与OPPO健康接入专项计划.md`。本稿另存，保留原稿的厂商首选与 Apple Watch 链路记录，按最新要求调整优先级。以下路径均相对该快照。

| 审查入口 | 实际基线与本稿约束 |
|---|---|
| `AGENTS.md`、`PROGRESS.md`、`docs/P5-Android客户端与桌面同步技术规范.md` v1.5 第 03、05–10 节、`docs/P5-M5-v1.5合成实施计划.md` | 本人系统源，三层独立决定读取、发送、电脑入账。业务手录、外部事实与发件箱独立。保留 ARCH-08、A16-G09 及正式验收。 |
| `docs/P5-M5-05e-接续记录.md`、`docs/P5-M5-05e-云端续修候选.md` | 旧 build5 原生 52/52、系统拒权 1/1。保留旧即时 aggregate 预期 2 实得 0 及新增删除迟到 RED 预期 0 实得 1。b7f4226 仅有 Python SQLite 模拟 5/5、Kotlin 证据规则 5/5，交接另报 contract 46/46（未见该候选同构件原始报告，单列待复核）。实际 Android 构建、Room/SQLCipher 及系统闭环尚待重跑。 |
| `mobile/android/app/build.gradle`、`src/m5Hc/AndroidManifest.xml` 与 `HcEntry.kt` | `-Pm5Hc=true` 独立 Debug .m5hc，AndroidX connect-client 1.1.0，仅健康 READ_WEIGHT/SLEEP/STEPS。与 M4、M5Lab、Readiness 变体互斥。它能读真实 HC，不能在日用机当无数据探针。 |
| `app/src/main/kotlin/org/healthdesk/preview/{MemberGate,MemberStore}.kt` | `experiment(epoch)` 提供 OpenMember 与 ExperimentLease，原生 `live/commit` 仲裁。`sourceStore` 懒装配到成员加密库。`verifyEmptyScope` 仍拒绝额外实验表，Room v6 空域校验不能证明非空备份恢复。 |
| 同包 `m5Hc/{HcPlatform,HcMapping,HcSdkEvidence}.kt`（以源集简称） | 当前源键为 [space,android.hc.v1,kind]，按类型先 token 后读页再 changes，取所在区前七个完整日零时起至本次 now，步数只聚合前七完整日。每页请求 100，循环上限 128，权限查询和各 SDK 调用分别 15 秒。没有按厂商限定的读取或已验历史选择器。 |
| `m5Lab/{HcLedger,HcPages,HcAuthority,HcWeight,HcSleep,HcSteps}.kt` | `write` 比对预期游标，`room.runInTransaction` 内写 hc_event/head/seen、hc_cursor、hc_sleep_range、hc_step_day/segment/visible、hc_sdk_deleted/identity，末尾 validate。修补针对 SDK 删除、裁剪、身份版本。05d 最高修订围栏的通用化及跨来源投影仍需新证据。 |
| `docs/11-外部采集契约R0.md`、`docs/21-R3手机配对与单向提交候选.md`、`p1/core/src/` 下述 Rust 文件 | v1.5 所列三 fixture 与实际设备专用手录例外要分开。`ingest_contract/r0_shared.rs` 的 device 路径另认 `android.manual.weight`，`accounts_device.rs::DeviceScopeInput.validate` 只准匹配类型及手录 capture。厂商、HC 和新文件域均未登记。 |

## 2　官方证据与允许范围

以下每个链接的核阅日期均为 **2026-12-28**。除单列的更新、生效或版本日期外，未取得可核实的发布日期。部分开发者网站直接打开只显示脚本壳，采用官网公开索引可读原文，不能辨认的权限图标、登录后信息与审批结论留空。只取官方文档和产品页，不采信论坛答复。**证实**限表述本身，**待核**须取得指定证据，**关闭**为项目当前不准使用，只有注明“厂商限制”才表示官方不开放。

### 2.1　华为 Health Service Kit

| 问题 | 已证实及官方出处 | 待核 / 关闭 |
|---|---|---|
| 平台与地区 | [H1 服务概览](https://developer.huawei.com/consumer/cn/hms/huaweihealth/)列 Android 等平台并要求用户授权。[地区列表](https://developer.huawei.com/consumer/cn/doc/huaweihealth-Guides/supported-country-or-region-0000002338108854/)含中国大陆。[大陆 SDK 合规说明](https://developer.huawei.com/consumer/cn/doc/hmscore-guides/sdk-compliance-usage-0000001707688221/)有特定适用范围。 | 分别核开发者所在地、产品服务区、账号归属、数据中心、Android SDK 与 REST 可用区、非华为手机服务依赖和版本。不将全平台国家数、行业 SDK、元服务或 HarmonyOS 清单当作本机许可。 |
| 个人申请 | [H2 资质要求](https://developer.huawei.com/consumer/cn/doc/HMScore-Guides/application-qualification-description-0000001425636570/)列个人基础数据申请的信用条件。**高阶数据暂不向个人开放**（厂商限制）。[端侧开放总览](https://developer.huawei.com/consumer/cn/doc/HMScore-Guides/data_description-0000001467889369/)说明分级。 | “基础能力”与单项“开放等级”分列。逐子项图标及个人可选范围待核，不以自用免审。私有、未上架产品能否提交材料待核。高阶项停止，不借企业身份。 |
| 申请流程 | [H3 开发流程](https://developer.huawei.com/consumer/cn/doc/HMScore-Guides/dev-process-0000001050166278/)、[权限申请](https://developer.huawei.com/consumer/cn/doc/HMS-Guides/apply_kitservice-0000001050071707/)、[扩展能力申请](https://developer.huawei.com/consumer/cn/doc/HMScore-Guides/extended-apply-kitservice-0000001211703555/)要求按实际业务申请。 | 后续另获本人授权才核实名主体、产品注册、包名/签名、用途截图、隐私说明、最小只读项、审核及上线条件。记录批复版本、有效期、地域、限制和撤销方法。未申请、未签约、无凭据。 |
| 数据类别 | [H4 权限示例](https://developer.huawei.com/consumer/cn/doc/HMS-Guides/data_collection-0000001050069752/)可核身高体重、步数、距离和爬高。[扩展权限表](https://developer.huawei.com/consumer/cn/doc/HMScore-Guides/extended-requesting-user-authorization-0000001071733944/)列睡眠、心率、血氧、体脂、压力、血糖、血压、体温等读项。[REST 变更记录](https://developer.huawei.com/consumer/cn/doc/HMScore-Guides/version-change-history-0000001233272401/)含运动记录。 | 目录不能证明个人可读、分期齐全、厂商 App 已同步或具备稳定 ID。扩展能力与基础 SDK 分表验；心率实时权限不能证明可读历史序列。 |
| 历史 | [H5 Android 历史读取](https://developer.huawei.com/consumer/cn/doc/hmscore-guides/historydata-open-0000001507675509/)默认授权后，SDK ≥6.10.0.301 才按该说明申请历史。另需平台批准与用户授予 `HEALTHKIT_HISTORYDATA_OPEN_WEEK/MONTH/YEAR` 中对应一项，最长授权前一年。越界可能整次失败。[REST 历史说明](https://developer.huawei.com/consumer/en/doc/hmscore-guides/historydata-open-0000001209921350/)另列历史 scope，变更记录 6.3.0.301（2022-01-14）。 | 默认不开历史；周、月、年按官方边界核算，不能自行换算为固定天数。每类型、地区、重授权锚点、分页上限和可追溯深度待核。禁止失败后暗中缩窗报全量。 |
| 同意与撤回 | [H6 华为用户说明](https://consumer.huawei.com/cn/support/content/zh-cn15797358/)列数据分享与授权管理。[Android 撤销](https://developer.huawei.com/consumer/cn/doc/HMScore-Guides/canceling-authorization-0000001192637063/)及 [REST 撤销](https://developer.huawei.com/consumer/cn/doc/hmscore-guides/canceling-authorization-0000001209549384/)要求应用提供入口，存在地区差异。 | 分清本机停用、平台解约和删除已保存副本。平台关于应用创建数据的删除规则不能套给本地导入记录。撤回结果未确认即停读，不能显示远端已撤。 |
| 存储与传输 | [H7 个人数据处理](https://developer.huawei.com/consumer/cn/doc/hmscore-guides/personal-data-0000001488852434/)区分处理角色和用户控制。SDK 是端侧集成选项，REST 是另行授权的云接口。 | 未证实本项目获长期保存、派生展示、备份、导出、转交同人 Windows、跨境或再分享许可。逐项默认拒绝。SDK 也需审网络、初始化、依赖许可和数据流。REST 若需后台、回调或保密凭据，当前架构关闭，禁止把秘密嵌入 APK。 |
| 文件 | [H8 隐私 FAQ](https://consumer.huawei.com/cn/legal/privacy-questions/faq/)说明通过身份验证申请可选服务的数据副本。 | 大陆账号能否选择运动健康、具体格式、字段、完整性及受允许用途未核。不承诺下载功能或固定 JSON/CSV。 |

### 2.2　OPPO 逐端核对

| 路线 | 证实 | 待核 / 关闭 |
|---|---|---|
| 国际 OHealth → HC | [O1 OPPO Watch X 全球页脚注 27](https://www.oppo.com/en/accessories/watch-x/)列 OHealth ≥4.20.23 可连接 HC，该产品另有手机及 Google Play 条件。 | 没有逐项证明向 HC 写入体重、睡眠、步数、心率、运动、血氧，方向、历史、修订和删除均待验。逐类型核双方授权及实际 DataOrigin。**不外推国行**，不要求换区、换 App 或装其他服务。 |
| 国行健康 → HC | 本次未取得 Find N6 国行健康向 HC 写入的正式清单。 | 六类均待核。系统有 HC、App 有分享按钮、手表可连或其他写入者有记录都不够。先确认国行版本、入口和类型，再在隔离环境验证完整来源。 |
| 国行正式合作 | [O2 欢太健康平台](https://www.heythings-iot.com/health)官网索引列申请合作、用户确认后的本地及云端双向同步，另有 H5 服务。 | 个人资格、签约、可用 SDK/API、方向、类型、历史、增量、撤回、留存、转传及 Find N6 覆盖均待书面依据。仅考虑获准的单向读取；要求写入或云服务即停。 |
| ColorOS 查询 | [O3 开放平台 13624](https://open.oppomobile.com/documentation/page/info?id=13624)官方索引列 ColorOS 7+ XML 场景可查步数、心率、当天最高/最低心率。 | 无通用 Android 三方历史读取、稳定事件身份、授权链或删除保证，不接入账本。 |
| 国行导出 | [O4 官方手机备份说明](https://support.oppo.com/cn/answer/?aid=SI2106013)是手机资料备份。未核得国行健康可供本项目导入的正式结构化文件规格。 | 仅当官方菜单、格式版本、使用许可与无敏感样本均可证时开放对应解析。备份、截图、分享卡、其他 App 数据包不能替代。 |
| 可选手表 | [O5 Find N6 国行页](https://www.oppo.com/cn/smartphones/series-find-n/find-n6/)列 iPhone 已配对激活、watchOS 11+、安装 OPPO 健康互联并授权。[互联政策](https://connect.oppo.com/privacy/OPPOHealthConnectPrivacy.html)更新 2025-08-29、生效 2025-10-21，说明健康和运动记录进 OPPO 健康及开关。 | 只证到 OPPO 应用。用户尚未连接，默认跳过，不配对、不重置、不迁移、不阻断任何 V 项。后续与 Apple 文件并存仍按跨来源核对。 |


### 2.3　HC 与项目能力矩阵

[Android 记录类型](https://developer.android.com/reference/androidx/health/connect/client/records/Record)、[原始读取](https://developer.android.com/health-and-fitness/health-connect/read-data)、[变化同步](https://developer.android.com/health-and-fitness/health-connect/sync-data)、[聚合](https://developer.android.com/health-and-fitness/health-connect/aggregate-data)支撑以下基准。对其他应用数据，默认最多回到首次授予任一权限前 30 天。未使用的 changes token 可在 30 天内过期，两个期限独立。聚合对活动与睡眠按用户优先级处理重复，不保证所有指标或跨直连通道去重。HealthDesk 不申请扩展历史、后台、写入权限。

| 每个独立路径 | 体重 / 睡眠 / 日步数 | 心率 / 运动 / 血氧 | 增量及删除 | 当前决策 |
|---|---|---|---|---|
| 05e HC 平台 | 有点 / 会话 / 聚合候选 | 不在 reader 权限 | 分类型 changes 与 ID 删除 | 专用 AVD 合成复验 |
| 华为 → HC | 三项均无本项目写入证据 | 均待核 | 仅在 HC 实际写入后讨论 | 禁品牌归因 |
| 华为 SDK | 权限项存在 / 分期待核 / 闭日口径待核 | 逐项另审，见 H4 | 三类的稳定版本、页和删除均待核 | 个人批复前关闭 |
| 华为 REST | 不继承 SDK 批复 | 不继承 SDK 批复 | 服务端语义独立核 | 本版关闭 |
| 国际 OHealth → HC | 三项逐一待验 | 三项逐一待验 | 写入后的变化传播待验 | 限国际样机 |
| 国行 OPPO → HC 或本地合作 | 两条路径各三项待验 | 两条路径各三项待验 | 未证实 | 优先核入口，云路径关闭 |
| 华为文件 / OPPO 文件 | 两家各三项待格式证据 | 不导入 | 快照，无删除推断 | 不开放通用解析 |

每单元按 `地区 × App/SDK版本 × 路径 × 指标 × 操作` 记证据。操作逐列记录探测、读取、历史、增量、删除通知、保存、展示、备份、导出、桌面转交及撤回，每项值为未知、拒绝、允许（含证据和到期日）。允许取产品开关、正式条款、已批权限、平台状态、本人选择、原生租约的交集。未知按拒绝执行。当前生产全关。文件只在 API 不能获准时由用户另选，即使用户有副本也要核允许的用途；禁止绕开同一数据的使用限制。

## 3　实现边界与依赖

沿用 Groovy 的 `:app` 与纯 Kotlin `:contract`，先分包，以下为拟增职责。复用账本语义和短事务入口，不把其他厂商事件伪装成 HcFact。

| 层 | 依赖和责任 | 禁区 |
|---|---|---|
| Compose / ViewModel | `HdTheme → 来源列表 → 类型、范围预览 → 用户确认 → 结果`，只收不可变状态、发一次性意图 | 不接触 SDK、数据库、网络、密钥或从导航恢复授权 |
| 原生用例 | `MemberGate.experiment` 内确认本人、空间、epoch、前台、设备解锁及有效 lease。拼接许可快照，调只读端口与仓储 | 代录 B 在进入前拒绝，连探测、缓存、授权页和文件选择都不得触发 |
| contract / domain | 定义下表值对象，复用 `SleepRules`、`DailyStepRules`、既有 Failure，时钟/权限由原生传入 | 无 Android Context、厂商对象、密钥、网络或 SQL |
| source adapters | HC 继续用 HcPlatform；华为 SDK、国行合作、两家文件各自独立实现端口，合成实现放隔离候选。SDK DTO 在边界内转换 | 不直接入账、发送、修改平台数据或切换下一渠道 |
| 本地仓储 | `OpenMember.sourceStore → Room/SQLCipher`，提供同库短事务，事件、头、核对、墓碑、覆盖、游标与审计一致 | 禁第二授权内核、应用级明文缓存、手录表或直接复用 WeightOutbox |
| 发送与接收 | 后续独立 `冻结用例 → 受限 R3 客户端 → Windows 原生绑定/核对 → ingest_ledger` | 适配器不得持有传输凭据；日用无监听、无自动联网、后台任务、云中转、自动回写 |

**只读端口 v1**　`capabilities(context)` 返回逐项能力与版本；`inspectGrant(context,kind)` 返回许可状态及可读界限；`authorize(intent)` 仅响应新鲜前台点击；`begin(window)` 返回快照起点及可选变化起点；`readPage(snapshot,pageRef)` 返回行、下一页和覆盖；`changes(changeRef)` 返回 upsert、删除证据、下一水位及 hasMore；`aggregate(closedDay,originScope)` 返回日证据；`disconnect(scope)` 分别返回本机停止和平台撤回状态。所有方法只接受原生生成的受限上下文；不支持明确返回 Unsupported。删除是输入事件，接口没有 delete/write。文件没有账号登录与 changes。厂商不提供能力时不能伪造空页代替。

## 4　冻结数据字典 D1 与字段映射

逻辑记录，非本轮 DDL。必填字段缺失时拒绝或隔离；`?` 为可空，空值必须伴随原因。仅在留存许可内保存最少证据，无法保留必要证据时不入账。所有引用在当前成员加密空间内解析。

| 对象与字段 | 类型、约束与含义 |
|---|---|
| Source | `spaceId,slot=self,provider,channel,accountPartition,instance,kind` 非空。provider 取 hc/huawei/oppoCn，channel 取 hc/sdk/partner/officialFile。HC 的写入 App 另列。分区为本机不透明 ID，HC 用平台资料空间，文件用已确认来源空间。绑定稳定后持久化；未知账号连续性、更换用户或安装重新建分区。 |
| Grant | `leaseRef,epoch,authGen,policyVersion,scopeHash,expiresAt,allowedOps,from,toExclusive`。引用和操作票仅内存，代次单调不回绕。许可摘要不含秘密，不替代平台实时授权。 |
| Origin | `writerApp?,deviceDescriptor?,originSet[],recordingMethod?,spnMatch?,priority?,proof,appVersion?,region?`。区分写入者、上游设备和转交手机；不收硬件序列号。多来源只存可证集合，未知不填默认优先级。 |
| Identity | `sourceKey + issuer + kind + externalId`；另记 `clientId?,revision?,revisionProof,opaqueVersion?`。ID 大小写精确保留。HC 删除按原 sourceKey + SDK ID 定位，不能依赖删除包携带 origin。文件用原文件 SHA-256 + 版本规则下的条目 locator，不能用路径。 |
| Fact | `eventRef,identity,op,rawValue?,rawUnit?,scale?,representation,precision?,sourceModified?,observedAt,receivedAt,mappingVersion,canonicalDigest`。op 为 upsert 或本地删除证据。数字原文或 SDK 位模式、单位与测量精度分列，原始禁止改写。摘要只加速比对，冲突核原语义。 |
| Time | 点 `at` 或区间 `[start,end)`，每端有原始时刻、UTC instant、分辨率、东向 offset 秒?、IANA zone?、规则版本?。记录采集/接收与来源修改时间，禁止替代测量时刻。 |
| Checkpoint | `streamKey,scope,stage,pageRef?,changeRef?,generation,serial,coverage[],gap[],lastSuccess?`。流按 sourceKey + 授权来源过滤 + 窗口及规则版本分隔，授权代次变化必须重验并废弃旧任务。游标不透明、加密、不备份、不写日志，serial 做 CAS。身份不含读取窗口和页号。 |
| Ledger | `headRef?,maxReliableRevision?,state,reason?,tombstone?,seenInScan?,supersedes?,projectionVersion`。不可变事件与当前可见索引、待核记录和删除证据分开；旧版回放不解除审核。 |
| Decision / Audit | `decisionId,memberRef,eventRefs,action,reason,priorSelection?,newSelection?,policyVersion,time,operationRef`。来源选择、解除、撤回、拒绝和更正可追溯；授权审计、事实和外发回执分账。 |
| Transfer | 以后才有 `bindingId,generation:u32,batchId,digest,frozenBytes,eventVersions,deliveryState,receipt?`。冻结副本不可改，单独记录状态；无厂商账号、凭据、缓存、原始 SDK 包。 |

### 4.1　输入到目标

| 源字段或候选语义 | 本机处理 | 将来 R0 v1 可表达范围 |
|---|---|---|
| HC `metadata.id/dataOrigin.packageName/clientRecordId/clientRecordVersion/lastModifiedTime/device` | 按 ID 锚定原 App 与 clientId（含缺失）。仅同锚点、非空 clientId、正且可靠的版本可比较，换 App/ID 进 sdk-identity。华为/OPPO 只采官方保证的同类字段，未公开名称不臆造。 | `source.namespace/instance` 与 `identity.external_id` 单独核准，`origin.app/device` 未知 null，`revision` 无保证 null，`source_modified_utc` 可选。身份超限或 opaque 不可替代时禁发。 |
| `WeightRecord.time/zoneOffset/weight.inGrams`，华为候选 `HEALTHKIT_HEIGHTWEIGHT_READ` 或官方文件重量列 | 保存 SDK grams 原始 bits、BigDecimal 可往返表示及来源标识，不能推断秤的单位、显示小数或精度。文件原文 `60125.00 g` 保持 2 位，展示十进制 60.125 kg。身高不得顺带保存。 | `weight.at/value/unit`，g/kg，非负十进制字符串，整数 1–9 位无多余前零，小数可选 1–9 位，明确缺测 null。原单位或精度语义受损、需舍入时禁发。 |
| `SleepSessionRecord.startTime/endTime/startZoneOffset/endZoneOffset/stages` 或许可的会话与分期 | 记录原阶段码，经对照才转 awake/light/deep/rem/unknown。未映射不可冒充 unknown。只有总时长、评分或缺边界时待核。 | `sleep_session.start/end/stages`，分期为 kind 和 UTC 起止，确无可用分期 null。 |
| `StepsRecord.startTime/endTime/count` 与 `COUNT_TOTAL/dataOrigins`，华为 `HEALTHKIT_STEP_READ` 或明确整日文件 | 分段仅作证据，整日按 date、zone、rule、来源集合及口径证明。厂商当日计数或累计快照不可补算闭日。 | `daily_steps.date/start/end/value/unit=count`，0 至 9007199254740991 的整数或明确缺测 null。多来源无法表达则禁发。 |
| 心率/运动/血氧 | V05 分别定义采样时刻及 bpm 序列、运动类型与会话/暂停、血氧百分比与量纲；记录原值和设备上下文，运动路线默认排除。 | 无 v1 负载，必须新契约；不把连续心率当手录 pulse。其他健康类型关闭。 |

**时间投影**　R0 时间格为 `{utc,offset_min,zone}`，UTC 精确到毫秒 Z，偏移需整分钟，已知 zone 必须有相符偏移，按固定 2026f 验。未知区名保留 null，不用手机当前区补；无法解歧的墙钟、非毫秒精度或规则不一致不自动映射。安卓 tzdb 等价性独立验证。例：起止分别为当地 23:30 和次日 06:30，若同为 +08 且连续则跨度 420 分钟，归醒来日；若存在时差按实际 UTC 差计算。

**睡眠**　保留原会话和 1–256 个有序、不重叠、会话内正长分期；相接允许，空隙不补。elapsed 为跨度，staged 含 awake、unknown，knownAsleep 仅 light/deep/rem，覆盖完整且无 unknown 才给 netAsleep。缺分期时相关统计留空。跨午夜不拆，小睡与主睡不互推，重叠会话及扩窗重放重查，未选前不重复计入。

**日步数**　同一 IANA 区内两个日期各取最早真实零时，允许 23/25 小时，缺零时、混区、非完整授权日、今日未闭合禁止造日事实。只保留完整授权闭日内的原段证据；越界段取与闭日窗交集，起上取整、终下取整到毫秒，非正交集不留，禁止留越界 count、设备或原文。聚合缺值且无来源时查可见索引，有交集为 gap，无交集为无记录；来源明确声明缺测才是 null，明确零才是 0。今天仅可临时显示已获准的值，不落库。逻辑日键含来源实例、日期、区名、规则，优先级变化或同日冲突待核。05e 当前 aggregate 未给贡献区及优先级，来源不全应留待核，不能仅凭值晋级。`android`、扩展 22 公共接口证实的当前设备 SPN、其他写入 App 与未知来源各自记录；不由包名猜设备品牌，不硬编码 SPN。


## 5　读取、失权与恢复流程

1. **关闭 → 资格核验。** 功能开关、策略、地区和构件先行。本人明确点击后，原生同时核 top-resumed、焦点回调、实际窗口焦点、Lifecycle RESUMED、设备解锁及当前成员。保留系统认证 90 秒、已有 1.5 秒门槛、Keystore 30 秒及 15 分钟会话边界，不因分页或 UI 重组续期。代录不展示源详情，不查询系统或厂商。
2. **可用 → 逐项授权 → 范围预览。** 展示来源、仅读项目、历史起点、用途、保存/删除和网络条件。系统回调只触发重新检查，不直接读。外部授权页造成失焦则先撤旧票，回来重新认证和点击。拒绝、取消、部分授权分开。取用户窗、授权窗、平台实际窗、已核许可窗的交集；展示被排除区间，用户确认后才能缩窗。无交集不调用。不得先全源读取再声称只获某品牌授权；无法在请求端限定时，要么取得明确的全来源该类型许可且只展示可证归属，要么关闭该选项。
3. **建立基线。** 支持变化流时先为每类型取水位 C0，再固定绝对起止、区名和来源范围逐页读取，结束后从 C0 补变化直至 hasMore=false。令牌只用于所属实例与类型。不能按来源限定删除事件时，按既有类型流和已证身份处理，不能向其他分区广播。无变化流时只支持用户确认的有界快照重扫，缺页或缺记录不推断删除。无一致性保证则标覆盖未证。
4. **每页短事务。** 调用前后核 lease、源代次、真实权限及范围；SDK/文件 I/O、解码及聚合在事务外有界完成。进入 `lease.commit` 后复核本地权限快照与吊销标志、库属主及 expected cursor。先立墓碑，再写事件、修订围栏、待核、索引、覆盖及新游标，末尾 validate 失败整页回滚。外部权限改变与本地提交不能假设跨系统原子性，交付前再确证，结果不明立即隔离，禁止继续发送。已合法提交的前页不回滚，不把中断显示为全窗成功。
5. **完成或中断。** 仅末页变化补齐且应查聚合完成才更新对应范围 lastSuccess，缺口另列。超时、重复页令牌、类型错、结构错、超界页、循环上限触发停止，不推进问题页。记录级可解释语义冲突按允许范围进入待核。进程重启先锁定；重新授权后核身份与 checkpoint，只有原范围、快照和有效游标都吻合才手动续页。令牌过期、窗口移动、时钟倒退或规则变化，标旧覆盖断点，告知后在可读范围重建。连续过期停止，不能无限重试。
6. **撤回或失权。** 锁定、切人、退出、取消、失焦和授权变更立即使旧任务、页面与缓存无效，A→B→A 不复活。停读、停止新冻结和未发批、清活动凭据，独立记录平台撤回是否完成。用户可在平台设置撤销；禁网络时不自动调用远程解约。合法已存历史按已核许可隔离保留，不自动补拉或联删；若条款要求清除，必须先有可验证的本机、派生、备份和接收端处置方案，否则不准该源进入。已送达或结果未知按原批核对，不能承诺远端撤回。

### 5.1　冲突决策表

| 情形 | 处理及不变量 |
|---|---|
| 同身份同版本同事实重放 | 不增事实与回执，重算当前窗可见性和重叠，已有待核不消失。 |
| 同身份稳定递增修订 | 高于所有可靠修订且同类型、同锚点、无未决冲突才追加。旧版拒绝，同版异值、无可靠版变化、同 ID 换身份转核对。待核高版同时挡低版更新和删除。修改时间、接收时间和游标都不作修订。 |
| HC 删除先到或同页到 | 同 source + SDK ID 留最小墓碑，未知删除不伪造事实或计数，迟到旧值不复活。已知事实保历史、撤可见索引，步数仅撤原段并重查所涉日，不把段 ID 当日 ID。缺失的旧 WIP 墓碑不能还原，历史标缺口。 |
| 厂商删除或 ID 复用 | 仅经证实、同域且语义明确的删除进入墓碑。可比较版本须高于围栏；不可靠或复用不清时冻结可见投影待核。禁止按“本页没有”删除，禁止发 R0 delete。 |
| HC、直连、文件、手录、其他设备重复 | 路径各自保原始事实及修订。同值同刻只提示，不能跨域合并。可靠共同身份加本人明确选择才建立可撤销的关联；否则只可选统计来源，不认定同一记录。相同或相交日、睡眠区间跨源复查，未决不叠加，禁止平台合计加原段、运动步数或厂商日总。 |
| 已冻结后更正、删除或失权 | 未发旧批封停，取消后另行预览。已发保持原字节和回执链，标“来源已变更，需电脑核对”，禁止改原批自动补投。 |

### 5.2　官方文件通道

每个厂商、地区、导出版本独立白名单。先取官方导出说明、本人归属与用途证明、空模板或纯合成样例，再定义列名、编码、单位、时区、缺测和稳定 locator。仅系统选择器单次读取本机明确选择的文件，不扫描目录、持久化路径、触发云下载或接收厂商密码。输入受限，建议合成首版仅单个已核格式、≤10 MiB、≤10000 条，拒绝未知压缩包、嵌套、外链、脚本及非法编码。未核加密格式不解析。

同一输入流绑定原始字节摘要、解析规则和预览票，列明有效/待核/排除条数及范围；提交前再核原字节与本人，改变即失效。支持整次取消，分批须逐批清楚显示已存范围。相同字节改名幂等，重新导出字节变化不能冒充修订。无可靠记录 ID 的文件只保留文件身份，禁走手机 R3，不把文件包装成 R2 .hdi 或手录。保留原件由用户自行管理。

## 6　用户界面与错误

入口为 **我的 → 设备与数据来源 → 华为运动健康 / OPPO 健康**。日用未开放时隐藏实验动作。候选首屏列版本、区域、路径、每类权限、覆盖区间、最后成功时间、缺口及待核数。详情依次为“检查可用性 → 选择类型和日期 → 核对用途 → 读取到本机 → 查看来源”，撤回入口常驻，发送另页另确认。失败保留已完成范围，未尝试不显示 0。锁定即遮罩敏感内容，不恢复上次结果。

| 状态 | 简体中文 | English |
|---|---|---|
| 不支持 | 此版本暂无可用的官方读取方式 | No supported read method for this version |
| 缺服务 / 需更新 | 健康服务不可用 / 请先更新健康服务 | Health service unavailable / Update the health service |
| 未授权 / 取消 | 尚未允许读取睡眠 / 已取消，本次未读取 | Sleep access required / Canceled. No data read. |
| 历史受限 | 只能读取所选日期中的一部分，请确认范围 | Only part of this date range is available. Review the dates. |
| 成功无记录 | 已读取，所选时间内无记录 | Read complete. No records in this range. |
| 缺口 / 冲突 | 有步数片段，缺少整日汇总 / 来源冲突，请核对 | Daily total missing for recorded steps / Review conflicting sources |
| 已失权 | 已停止读取，平台撤销结果待确认 | Reading stopped. Provider revocation unconfirmed. |
| 中断 | 已保留完成的部分，请手动继续 | Completed pages saved. Resume manually. |
| 本地 / 桌面 | 仅存本机 / 电脑待核对 / 入账结果未确认 | Saved on this phone / Awaiting desktop review / Receipt unconfirmed |

复用 `docs/14-错误码与错误处理方案.md` 和 `docs/error-codes.json`。能力/权限状态单列，输入错、失锁、抢占、未知服务故障按已有语义映射 `input.invalid/session.locked/operation.conflict/internal.unavailable`，新增码需双端登记。只给原因、已保存范围和可执行下一步，未知禁止自动重试。日志仅规范码、随机追踪号及非敏感阶段，禁健康值、身份、批号、摘要、令牌、路径、原始异常与响应。

浅色/深色跟随 HdTheme，文字加图标区分状态，TalkBack 读原值、单位、状态与来源。窄外屏单列，600–839 dp 优先单主栏，≥840 dp 且两栏足宽才列表详情；避开铰链两侧各 12 dp，半折上览下确认。中英、100/130/200% 字体、分屏、旋转、键盘、预测返回取消和 A/B 往返不得重复申请、读或发，焦点不足禁止解锁。

## 7　Windows 与 R0/R3 独立门槛

**当前拒绝所有新增源。** 手机本机可读、可留存、可向本人另一设备发送、Windows 可接收和用户同意入账是五个独立判定。只在另行验收的隔离构件启用。日用不引入 INTERNET、厂商初始化、TLS 测试信任、任意地址、监听或后台。厂商网络与桌面专网分别授权，任何一项都不能隐含开另一项。

1. **来源登记。** 沿用拟议 `android.hc.weight`、`android.hc.sleep`、`android.hc.steps`，直连建议 `android.huawei.<metric>`、`android.oppo.cn.<metric>`，文件另域。全为提案。冻结实例生成、写入者证据、原值、删除、恢复和双语展示。同步审核 `p0/fixtures/mobile-ingest-r0/batch.schema.json`、Kotlin 编解码、Rust `ingest_contract.rs::validate_device` 与 `r0_shared.rs`、旧客户端拒绝、历史读取和 `ingest_ledger.copy_guarded`。不借 fixture、android.manual.weight 或旧证书。
2. **冻结。** 仅已核对、可无损表达、未失权的原生事实。R0 v1 单来源、1–100 条有序 upsert，UTF-8 无 BOM ≤2097152 字节，拒重复键、未知字段、非法 Unicode、同批重复身份及不安全数字。token 1–96 ASCII，首位字母或数字，其余另可用 `:._-`。设备 channel=device_bridge，稳定 external_id，不携目标成员。审计必需字段若无法表达须升约，禁止悄悄裁剪。
3. **授权。** Windows 原生 `device_agent_open → device_pair_begin/approve`，`DeviceScopeInput` 校验当前成员与 expected_revision、同意、self/system、单 namespace/instance、单 metric（weight/sleep/steps）、时间、一次性及有效天数。现有 1–90 天，一次性须 1 天。以设备/槽位/绑定及 u32 generation 作历史分区，同一未分区系统库禁止多成员占用。`r3_delivery.check_batch` 按毫秒 `[fromUtc,toUtc+1ms)` 检查点与整段，只有区间终点可等于排他上界，溢出拒绝。
4. **提交。** 只用既有五 POST，前缀 `/api/v1/`，`pair/start`、`pair/complete`、`device/renew`、`ingest/batches`、`ingest/receipt`。可信配对、mTLS 与限时接收窗另验，窗最长 15 分钟，挑战 5 分钟。先冻结再显式点击，短事务先记在途，网络在事务外。`accounts_device_ingest.r3_upload_checked` → 内存 pending → `r3_inbox_review/confirm/reject`。核同成员、票、权限、代次和最末 OS 状态，`ingest_ledger.commit_tx` 保证事实、一次性消费和回执原子，任一冲突整批不写。无历史下发。
5. **回执。** 202 待核，200 依 committed/rejected 分流，核原 binding、generation、batch、digest 和当前任务。同批同义回原回执，异义冲突。崩溃、超时、503、摘要错均结果未知，先手动查原批，必要时桌面 `r3_local_receipt` 核账。401/403 停权，409 不换代接管，429 按 Retry-After 且至少 60 秒。关窗、暂停、换档或锁定终止旧投递。禁止自动重试、改批、换人或经新绑定追认。电脑已提交的事实不因迟到撤权自动回滚。


## 8　V01–V06 施工批次与时间安排

全部为拟实施，未改变原里程碑完成状态。顺序为 V01 与 V02 合成并行 → 05e 原生通过后按来源独立做 V03、V04 → 各自 V05。V06 可先审契约，再按已验类型放行，不等全部 V05 或手表。某厂商无资质只关闭该路径。每次实现另开独立候选，固定 SHA 和依赖，不修改冻结线。

| 编号 | 可执行拆分与交付物 | 前置、退出和失败处理 |
|---|---|---|
| V01 许可与选路 | 01a 每路径建证据行，01b 逐指标核地区/产品/账号、权限与历史，01c 核保存和桌面转交，01d 输出准入或关闭决定 | 白天可做公开资料和否定清单。个人适用性、协议及审批另验；未知标待核，不生成生产配置。 |
| V02 共享契约 | 02a 合成 provider、可控时钟和撤权点，02b D1 正反向向量与来源分区，02c 事务和崩溃恢复，02d 跨源选择与 UI，02e 文件预览与格式白名单 | 白天可只做纯 Kotlin/合成向量设计及后续独立研发，无厂商依赖。退出需 JVM、真实加密库、迁移/拒绝恢复、五包隔离及负控分别有证据。 |
| V03 华为 | 03a 先判 HC 写入，03b SDK 批复/地区/依赖锁和最小授权，03c 单体重，03d 睡眠，03e 闭日步数，03f 撤回和历史。每一项可独立停 | V01 对应批准、V02、05e 原生及隔离服务验证。无批复仅保留合格文件路线。REST 另案。 |
| V04 OPPO | 04a 国行 Find N6 能力观察，04b 国行 HC 来源验证，04c 本地合作或官方文件，04d 国际 OHealth 单独验证。手表另列 optional | 观察无需等待 V03。真实读需 V01、V02、05e 和另行授权。每条路径按 App、地区、类型举证，不借另一市场结果。 |
| V05 类型扩展 | 05a 心率点/序列，05b 运动会话，05c 血氧等逐一立项。每项补单位、精度、原值、缺测、聚合禁则、隐私、迁移与差异报告 | 依赖该来源实证，新权限、映射和桌面协议另审。无等价语义保留关闭。 |
| V06 两端对账 | 06a 两端注册与拒绝向量，06b 原生来源选择、批次冻结与失权阻断，06c 桌面确认/拒绝和回执，06d 恢复与 M8 发布清单 | 每一源/类需读取、留存及转交许可，R0/R3 双端、可信配对、Windows 与设备验收。未过仅允许获准的本机能力，M8 不列为支持。 |

### 今晚及以后按以下顺序核实

- **今天白天**　只交设计、公开证据和离线契约检查。下一轮可按 V02 用纯合成数据先做端口、错误状态、冻结向量、映射与负控。没有 SDK、账号、健康权限、网络、生产来源或真机要求。
- **今晚 Windows 可用后，单独安排 05e**　依据两份接续记录，先确认独立干净源码、API36 x86_64 专用 HD05eSynthetic、唯一设备及固定 writer/reader 签名、哈希和预置状态。不明即停。以既有离线 strict Gradle 入口重建 .m5hc Debug 与 test、lint 和 contract，记录新构件哈希。先复验 `HcPlatformLedgerTest#sdkDeleteFirstAndKnownStepDeletesFenceLateReplay`，再跑全类（当前 7 项，以实际发现为准）与原 49 项、`p0/hc05e/check.py` 适用的 denied/fresh 或 seeded/revoked，保留历史失败和新日志。不得假设空库、清他源或复用旧构件数字。
- **今晚 Find N6 仅做无资料观察**　仅由本人在不展示读数的系统信息、应用信息或公开帮助中核销售地区、Android/API、ColorOS、OPPO 健康与华为运动健康是否安装及版本、公开 HC/导出/授权入口有无。遇健康主页、登录或授权请求停止。只记录版本和是/否/未知，不取截图、设备唯一标识或账户。`docs/P5-M5-真机准备隔离验收.md` 中 PLP120 API37/ARM64/4KB、U ext22、manager 与 step feature 只属历史准备证据，不推定为本机当前状态。若读回 API37，仅作环境记录，不能冲抵 API36；不要求降级、不安装 .m5hc、不启用同步。
- **后续正式申请与独立验收**　本人另行决定后才进行平台注册、条款确认、资质申请和隔离测试身份配置。先用无既有健康记录的隔离环境及合法合成来源复验，再按另行授权范围核实真实厂商软件行为。未获准前不登录、不联系厂商、不签协议、不取凭据、不读健康资料。禁止 Root、注入、逆向未公开协议、私有库、抓取或借用令牌、绕开审核。无正式路径保持关闭。

## 9　验收矩阵与回退

以下均为未来用例，未执行。每行先留失败基线，再记录精确构件结果，跳过和阻断分列。

| 用例 / 层 | 输入与操作 | 可判定结果 |
|---|---|---|
| VT01 资格 | 地区版本错、批复过期、SDK 缺失、只允许平台读取但禁止留存 | 对应项禁用，零越权读取、写库及外发 |
| VT02 本人 | B、A→B→A、同机不同账号、伪造槽位、旧回调晚到 | B 零探测/授权/读取/文件操作，旧票不交付，不跨库 |
| VT03 权限 | 分类型同意、拒绝、取消、撤回、重授、锁屏、分屏、系统返回 | 仅批准类型可读；无自动重试，代次不同拒绝，系统设置变化再验 |
| VT04 范围 | HC 首授前 30 天边界、华为无历史/周/月/年、夏令时切换、越窗 1 ms | 不越界，不隐截，回溯不足标缺口；点在排他上界拒绝、段终点相等允许 |
| VT05 分页 | 105 条跨页，中断第二页，期间更新和删除一条，过期、重复 token、页乱序 | 可续页或明示重建，正确夹具最终 104，无双计，失败页不前进 |
| VT06 原生事务 | 写事件后、写游标后和 validate 处撤权/断进程，磁盘满，重开 SQLCipher，提交后失焦 | 前三处未提交则整页回滚，已提交事实不丢，旧交付拒绝，无明文缓存 |
| VT07 删除 | 未知 ID 先删、同页删改、已知步段迟到、另一来源同 ID | 未知零虚构事实、旧值 active=0，原段不可见，其他源不变，逻辑日未被误删 |
| VT08 修订 | 旧 v2、同版异值、待核 v5 后来 v4、异 client 或 origin、空 client 的高版本 | 不覆盖准头、不跳过待核，重放不增版，冲突可追溯 |
| VT09 体重 | 60125.00 g、原单位未知、超 9 位小数、子毫秒时刻、明确缺测 | 可无损往返才可冻结，保留尾零和时间证据，不舍入或补零 |
| VT10 睡眠 | 跨夜跨区、分期间隙、unknown、相邻、重叠、257 段、仅总时长 | 醒来日一次，空隙与 unknown 有别，净值条件不满足为空，非法转核 |
| VT11 步数 | 7 日，0/1234、明确缺测、无记录、无聚合有段、23:50→今日 00:10、23/25 小时与无零时 | 七日逐日有分类，实际有值精确比对 0/1234，来源不完备仍核对；裁剪仅时索引，无今日数值 |
| VT12 重复 | 同值异 ID、HC+直连+文件、旧头扩窗重叠、来源优先级改变 | 保留各自证据，统计只有明确选中的口径，选择和解除均可审计 |
| VT13 文件 | 错版本、未知列、过大、同字节改名、预览后换文件、重新导出 | 未许可零入库，重放幂等，换文件旧票失效，不推断删除 |
| VT14 UI 与包 | 中英×浅深，320/344/599/600/839/840/884 dp、横竖缝、折叠与焦点切换 | 无遮挡/重复操作；普通/M4/M5/Readiness/HC 各查 manifest、DEX、签名、ABI、互斥、实验 Release 禁用；后续新增包同验 |
| VT15 恢复 | 旧库缺身份或墓碑、非空备份、错成员、恢复新账号、4KB/16KB ARM64 | 不能证实时拒绝并保原件，历史与当前许可分离，不恢复绑定、游标或凭据；真机证据单列 |
| VT16 厂商 | 逐地区/版本/指标用官方许可的隔离样例核写入者、时间、值、删除延迟、断连重连 | 记录逐字段差异及方向，不以来源应用显示替代可读证明；两家、两版 OPPO 分开 |
| VT17 桌面 | 未登记源、借手录、代录系统、跨成员、越窗、整批一条坏、pending 后锁定、重复提交、断线换代 | 默认拒绝，失败零新增；允许后同批同义一次入账，原批对账、单次消费原子、旧代不接管 |
| VT18 出站与撤销 | 默认包冷启/重启、撤回时待发和已发、许可到期、关闭候选 | 无新增权限、自动任务、监听或上传，未发暂停，已发保持历史并按许可处置 |

**证据准入。** 每个用例登记日期、负责人、精确 Git SHA、构件/依赖摘要、系统/API/扩展、ABI/页大小、地区和 App 版本、授权证据编号、合成夹具版本、入口、预期、实得、总数/失败/跳过及撤销后状态。公开文档、资格批复、合成 JVM、原生加密库、系统交互、厂商实测、Windows 两端、发行各单独判定。只留脱敏记录，禁止上传真实健康值或凭据。通过范围精确到来源、版本、类型与操作。升级、换区、换安装、许可变化重新核验；旧通过只证明旧条件。

| 风险 | 触发与回退 |
|---|---|
| 资格拒绝、接口下架或条款改变 | 关闭受影响来源与读取任务，保留必要审计并按许可处理旧数据。仅允许另有依据的官方文件，否则暂不支持。 |
| 厂商 SDK 带网络/额外权限 | 停止候选装配，恢复已验默认包的依赖和权限闭集，重新核 manifest/DEX，不在日用中静默降级。 |
| 身份漂移、漏删或重复 | 隔离受影响流，停投影及冻结，保留原头、墓碑和审计，在合法窗口内手动重建；无法补证显示缺口。 |
| SQLCipher 迁移失败或断电 | 关闭新写入，保留原加密库与失败证据；禁止删表、清库或用旧程序强开新库，等待验证过的恢复方案。 |
| 已发送但回执不明 | 停止发送，核原绑定与电脑原批；不得借新来源重投。来源停用不影响手录与其他已验来源。 |

**交付界限**　本次仅审查固定快照、检索官方公开依据并新增本稿。未运行 Android、厂商、联网、Windows 或真机试验，未批准任何实际接入。P5 既有门禁、主线、冻结分支、M6/M7、日用与生产状态不变。
