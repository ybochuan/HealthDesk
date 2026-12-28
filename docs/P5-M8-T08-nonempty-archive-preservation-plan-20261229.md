# P5 M8-T08：非空加密业务档案保全专项（预验收计划，2026-12-29）

**状态：硬门禁未通过。** 本次仅核对实际冻源、设计后继最小分批、运行独立合成内存模型；未授权/未实施实际 HDMB 非空、Android Keystore、SQLCipher、Room 迁移、真实系统文件发布、产品写库或日用安装。M8-S0 预验收可以推进，T08 非空数据保全和正式发行仍 RED/未验，不能以旧 M1 空包或本目录测试替代。

## 1. 精确冻结源与已有证据

- Android 实际冻结 `04839a3816beec38eb2b6aa1155c7b641fc55c7a`、`80098c9371e8cc95da138b5524d90f2cf74ca9e0`，逐一读回下列 23 个关键文件，**23/23 Git blob SHA 相同**。04839a3 是 M5 SDK 测试门禁追加，不是非空档案实现；80098 为 Compose M5HC D8 修复。M8 总账 `docs/P5-M8-preflight-gate-matrix-20261228.md` @ `484cd1a76ae3a538e5176040c5e7fe0d07e8090a` 已将非空保全列为硬阻断。主规范 `docs/P5-Android客户端与桌面同步技术规范.md` §5.2a（L302–319），§5.2（L294–300），§5.3（L325–335）；`docs/P5-Android架构边界与契约深化.md` ARCH-06 等。旧文档中 Room 仅 member 表属于早期 v1.5 状态，**当前真实已到 v6**。
- 实际过去 M1 G06：API36 4KB/16KB 下合成空 HDMB/1 与原生 SQLCipher 创建/读写、错密、损坏、发布、跨 AVD、卸载重装恢复、移除 PIN 后旧密钥无法解封仍保全旧密文，有历史真实模拟器证据（详 `docs/P5-M1-v1.5本地验收.md` L42–43、77、90–119）。**仅空 fixture、旧构件，不证明 04839a3/80098 非空、旧/新版本无损升级、硬件密钥、OEM、真手机或断电。**
- 真实 v6 schema 为 `MemberDatabase.java` L13–16（member, weight_record, weight_revision, weight_draft, home_layout, home_layout_item, home_layout_receipt, weight_outbox）+ 候选 lazy raw tables（下表）。`MemberStore.kt` L95–109：已打开、单一 owner 校验、sqlite_master 固定允许表、weight/home/outbox occupancy 必须 0，任何非空或未知表直接 `restore.schemaUnsupported`。这是有意的 fail-closed，不是可以去掉的限制。当前 `Snapshot.restore` 和 `LocalTransfer.Staged.confirm` 仅验证空 fixture 后调用 `MemberStore.open(...,true,...)`，不导入业务数据。
- `MemberStore.kt` L116–304：noBackup 根、每次创建唯一 attempt/pending，96B 发布 manifest、随机 32B SQLCipher 密钥、AndroidKeyStore AES-GCM wrapping alias（设备 credential30s、slot/id marker AAD）、目录同步和无覆盖 rename，已发布缺 completion 仅完整验证后补记。Room 调用 `PreservingHelper` 及显式 migrations，TRUNCATE journal，在正常打开后核 member id 和 outbox.recover；错误关闭并清 key byte array，sqlcipher logger 禁原错文本。不能把现有 create/open 的空库指针发布当非空恢复事务的一部分，需新增审核后的“写入未发布阶段→校验→发布”分支。普通 `open(create=false)` 会迁移/恢复 outbox 状态，不是纯只读鉴定器，测试旧档先独立只读或复制合成源，再正常打开。
- `PreservingHelper.kt` L8–25：默认腐败处理被替换为抛错，onCreate 只能 creating，不能 delete 原库；onUpgrade/Downgrade 交给 Room，无 destructive fallback。WeightMigration 1→2；HomeMigration 2→3；OutboxMigration 3→4、4→5 scopeDigest、5→6 anchor。v4/v5 历史字段空值是旧授权缺失证据，迁移不能补成当前许可。
- `Hdmb.kt` L11–37、55–111：debug-only 唯一固定 `single-space-fixture`，JSON body 仅空记录、两帧、固定 99–4096B 验证；Argon2id13 ops=3/mem=64MiB，secretstream 认证头+seq+length、终帧 EOF、canonical metadata/body 严格 match。旧 parser 拒非空、未知格式；不通过放宽 fixed body/4096 限额实现业务归档。保持加密库受维护实现和原 KDF 参数。
- `Snapshot.kt` L26–90：本机私有空密文、SHA 绑定 UUID、fsync、回读鉴权、唯一 rename、完成 receipt；随卸载可丢。 `LocalTransfer.kt` L25–26、36–99、102–165、167–237：debug instrumentation 仅系统主卷 Download/HealthDesk，系统 provider/FD/所有者/唯一 URI/PENDING、密文 fsync+回读再限制条件 publish，unknown 停止不重插；系统本地 picker 只读、拒 tree/cloud/非规范目录、独占删除临时目录项、空包恢复只建新空间。未接真实 UI 权限、不保留 URI 副本作为当前权限；不把 MediaStore 可见置位等同本机事务成功。
- `app/build.gradle` L6–73、85–92、101–118：M4/M5/M6/M7Native 互斥 Debug 独立 applicationId 后缀，Release 关闭各实验；HDMB sodium/JNA 仅 Debug，所有现有 versionCode3/0.3-m2，不能把不同 package/签名覆盖或卸载重装冒充升级。主 manifest L7–8 allowBackup=false、cleartext=false、backup/extraction 9 域排除系统 cloud/device-transfer；**不证明非空换机恢复**。继续保持默认关闭系统自动备份，不为本任务打开任何 Android 权限、网络、公私域共享。

### 1.1 23 个共同 Git blob（均为 04839a3 = 80098）

`mobile/android/app/src/main/kotlin/org/healthdesk/preview/`：
- MemberStore.kt 1c0ea3c39afc4936c39d74df6c9d27e81664540c；MemberGate.kt 9d0b71bd8bbb5b74486df4b4368c09cd5464a96f；PreservingHelper.kt cc4b16818a963226ff2bfa7b4fe86b4e7005efb9；WeightMigration.kt f7a6cb4e2491c38bd78c9d49ef2b813cf0c6a200；HomeMigration.kt 01ce0706313b75af7a31e08044967a1194970df7；OutboxMigration.kt e43d70306b7056a02e95c099f04546c09d58cdfd；WeightOutbox.kt 7c69d0f0ca2a90e8c1d1f7f1ee6416d62bdfc152。
- `main/java/org/healthdesk/preview/`：MemberDatabase.java b1a47cc490323cf831f3d0a0392a7e277c5a5aee；WeightTables.java 9be84035674a28efc5df8301eb678bfe752f006d；HomeTables.java 37cf6ae9fe69571078d296fa7b72c1ea49577861；OutboxTables.java f745d44e19f538e6985377bc90eb3495ee89243d。
- `debug/kotlin/org/healthdesk/preview/`：Hdmb.kt 3ca6556b0a0c2aabcc4feafaff6d8fee2dac1090；Snapshot.kt 172095126db48362c5949be685f951543e006845；LocalTransfer.kt 8bd983190ad521345f703985e03244ffcab94950。
- `m6Lab/kotlin/org/healthdesk/preview/`：ManualMeasurements.kt 5f1eedeede582542181cb83500ae7be32d8928a3；ManualSleep.kt 795207fa5500a7ad776886a3e9179544b742316e；MotionStore.kt 22042be05d11c528346f83d12b62b0e066df3a2b；CareStore.kt e5eb42ff2c605c8327604682d5cb6c7b0e9d66c2。
- `m5Lab/kotlin/org/healthdesk/preview/HcLedger.kt` f81c530d956033913c4669d80b254f10557b5242。
- main/AndroidManifest.xml 87c3f4ca00c18fb1fbe5c99232feb84a1a3e3f17；main/res/xml/backup.xml 3e88e57ac9a2871a1b121cb3837b4cc26bce7062；main/res/xml/extraction.xml 60bc9b63b3325932e0b80bff57178c07b14f3f49；mobile/android/app/build.gradle 6672f8224cf8a4e9f0b04e46099b92a039fde6ee。

另在 04839a3 对 WeightRepository.kt（blob e1ce405c87c337f0e5b9d3ca371433077e08b80f）、HomeRepository.kt（ca98ccc4a78a3037a38e842823270bfcf97be7b5）、HcAuthority.kt、M4Entry、Manifest 的 Debug profile 做源码审阅；不将额外切片冒称 23 可比文件之一。

## 2. 最重要的非空保全差距

| 数据域/实际代码 | 必须保存 | 恢复后不能复活 / 需先修 codec |
|---|---|---|
| member（Room v6） | 原逻辑空间身份及角色、创建/版本的历史证据 | 由新真实授权决定新本地 owner/slot/random spaceId 和新 Keystore alias；不复制原数据库密钥、manifest、Keystore 封装、系统 credential/证书；旧空间及半成品原样保留。 |
| weight_record/revision/draft（WeightTables L14–103，WeightRepository L54–124、147–161） | 每个 record/head、所有 revision/parent/action/reason/原值单位/precision/time zone/offset/instantMinute/savedAt、原 source/sourceInstance、操作 ID+原 digest、草稿和 editVersion/原 parent（陈旧草稿作为待核对）。 | `toDomain` 要求当前 space=sourceInstance 且 slot 派生 source；`digest(cmd)` 同时包含原 space/source/record/parent/draft id/version 等。新空间不能 copy 然后修改 space/source、重算旧digest；已保存 revision 未持久化全部原 draft 输入结构，不能假称可从投影重算所有原 digest。用版本化不可变 original provenance + 一对一 local mapping/restore receipt，旧 digest 不改，local new operation 是独立操作。原始精度、作废/恢复链不被“当前值”截断。 |
| home_layout/item/receipt（HomeTables L11–64，HomeRepository L32–49、63、111–117） | committed、draft/expectedRevision/draftId、可见/置顶/排序/density、原操作摘要和 receipt 版本；原 register/capability 版本。 | 旧 receipt digest 含 space，不能变新空间的 idempotent 已保存确认；恢复历史凭证与新有效配置 revision 清晰区分。仅已交付卡片可实际配置；未知卡不静默删且不激活预留能力。 |
| weight_outbox（OutboxTables L14–92，WeightOutbox L13–34、56–90、92–131、147–205，OpenMember.originalTransfers L55–78） | 原 binding/slotId/generation/once/范围/source/anchor（仅证明）、原 batchId/digest/recordId/revisionId/sequence、最后确定状态、未决正文按原 bytes/摘要保全，终态 COMMITTED/REJECTED/CANCELLED 原正文已清除（不能凭空重建）。 | 绝不能把原 grant/binding/anchor/任务令牌、retryBoot/elapsed/cooldown、system permission 当新授权。IN_FLIGHT/非空 task 变**对账未知**、保留原状态证据但不携带 task 本身；FROZEN/PENDING/UNKNOWN 一律冻结待核对。若仅导入历史到普通 outbox，`claim`/`freeze` 可能重复；必须独立不可执行归档回执+持久阻重复规则（含已 COMMITTED、未知、原 record/revision 映射）。权威旧绑定已撤销/错成员/原 batch digest 不同不回放；新配对不自动获旧身份，只有当前合法用户及桌面端 exact original key proof 经另审授权才能核账。禁止重新生成同义批、自动发送、把原 pending 改已提交。 |
| M5：HcLedger（L26–142及后续） | 已交付的 immutable hc_event、head/seen（经 verify 重建或保留原审计）、hc_sdk_deleted 墓碑、hc_sdk_identity 原 origin/client/record anchor、sleep/step 原区间与真实覆盖/缺测，保留 original provider/time/units。 | `hc_cursor` token/scope page/delta/serial/rebuilt 和当前许可不入包；`currentSdkHead` 需要真实同轮 SDK refresh 与 cursor lease，恢复旧事实只能历史/未验，不能导入旧游标而呈“当前”。仅新本人空间经系统正常许可+fresh scope+historical replay/dedup 核账之后可接。墓碑不得删除或由 fresh import 自动复活；新 scope 新主键和原源血缘必须区分。候选尚未生产开启，不承诺 M5 全域。 |
| M6：manual_revision/manual_sleep_revision/manual_motion_revision（实际 raw tables）；m6_care_event（CareStore L24–69、92–159） | 已批准的普通记录全部不可变 revision/事件、测量量/单位/时间段/作废/恢复、原操作、照护计划设置/前台回执/来源引用；同成员引用闭包，睡眠/运动跨午夜、care 尚未完成的状态。 | 新成员原历史引用重映射并验证当前授权及 true local measurement proof；不能仅靠迁移原“完成”状态自动产生服药、扣库存或后台提醒/新健康事实；任何未支持原件/独立授权域不得混入普通包。已验 M6 是独立 build，未获 true business 恢复。 |
| M7 / 其他 planned adapters | 仅已真实落库且经批准的原始普通源事实（当前 M7 合成 review/驱动并不等于 durable 业务记录） | 不归档/恢复 BLE owner/配对授权或真实设备凭证；未注册域不伪造或静默跳过。桌面、采集端、手机各自独立，不能直接复用桌面 SQLCipher 或家庭/药柜包。 |

**布局漏洞风险：** M5/M6 候选在 Room v6 之外 lazy CREATE TABLE，旧 Reader 可能不会因原 schema version=6 自动识别新域。因此未来实际合并业务前须冻结完整表/列/索引/feature layout 指纹，旧版本/未知布局先拒读写并保全原件，不能靠 Room schema version 或 package 后缀一项证明跨版本安全。未登记表即使空也应明确拒绝；不默默只备当前八表。不得把恢复原包的来源盲写入 R0/R3 业务同步或普通 export。

## 3. 最小渐进实现顺序（均待授权/验证）

### T08-A：封存、原位升级与非破坏识别

- [ ] 先冻结真正的 same applicationId、合法同签/签名继承、严格递增 versionCode 的旧/新 APK 对及 SHA、Room exported schemas、SQLCipher/native ABI/API36 expected。不能借 debug 互斥后缀跨包盖装。用专用合成 A/B 原档、目录与 alias 清单、历史/草稿/回执哨兵量、源业务快照 digest。旧 APK 只在隔离合成复制件上验证开启/写/故障，不在用户原档测。
- [ ] 以独立只读路由鉴定 header/owner/schema/完整表清单和权限边界，避免 `attach(open=false)` 的 migrations/outbox recovery 副作用当“只读”；对低版本显式逐段迁移并检查 schema+数据闭包，对高于支持/不明 layout、错密/坏密文/alias 丢失一律保留/拒绝。失败不得重新建空库、自行 downgrade、删库、rename 覆盖、修复密钥或清 unknown artifacts。
- [ ] 真原位升级证据：同包升级保持 member identity/role、key alias、原 revision history/receipt/未决/草稿，逐字段 compare 逻辑摘要、integrity/外键、owner 索引；只有经规范允许的迁移字段/IN_FLIGHT→UNKNOWN 等差异。禁止使用正在运行 SQLCipher 活库单文件复制作为可恢复包，不能忽略 journal/WAL；如果单独保全原位迁移前密文原件，先在隔离根停止访问并证明一致性，不能将过去的原机 key/字节打到 portable backup。旧版/未知版本拒绝写已迁移档，回退以独立已验证备份/兼容迁移为准，不打开真用户旧档试错。

### T08-B：第一批非空逻辑档案（手录/布局，其他域尚不支持则拒完整备份）

- [ ] 不导出 raw SQLite、库钥或系统 token。实际 native `BackupPort/RestorePort` 按一份不可变 member snapshot 从同一受控读事务抽取已批准域，校验实际 table/schema、owner、行/reference closure、稳定 order/版本；每个对象 manifest count/length/SHA和实际 byte/hash一致。备份前 source owner 再认证、明确单空间/预计容量/覆盖与排除项、独立备份口令；未批准非空域、附件、未知表或 outbox 暂未支持时，**完整备份拒绝**，不是成功的漏备；如将来提供用户明确选择的部分档案，必须明确“受限对象/不支持完整换机”的不同状态与确认，不得冒充 T08。
- [ ] 复用主规范 HDMB framing：固定头含 version/suite/Argon2id=3/67108864、盐16B、stream header24B；1–65536B 明文帧、流序认证、严格终帧 EOF、manifest ≤1MiB、对象≤1000、文件≤512MiB 且不压缩。上述为**规范上限**，非现存原型实现。先独立登记受支持业务 schema/object type/version 与跨语言固定合成向量（原 fixture 仍按旧 decoder）；需要 wire 不兼容时另升 outer version，不偷改旧 parser，不降低加密/KDF；按实际内存/空间逐步提升已测上限。未验证 512MiB 禁宣称支持。对象数、长度、引用、manifest 日期/规范 UTF-8 JSON/重复键和 duplicate ID、实际 KDF/流终帧/边界验证在分配前进行；没有随机输入重用。加密流写私有密文 staged，秘密字节及时清理，不持久明文临时文件；不持长权限锁等待 I/O 或 KDF。
- [ ] 恢复先从用户选择真实规范本地源复制**有界密文**，先鉴密/摘要/结构/引用/容量/受支持 schema 并冻结 exact snapshot/digest，再向合法 owner 展示范围、来源、排除项、角色、全新目标 slot（普通独立空槽首批），单独再认证并确认；目标身份不从归档/UI 参数自行授予。新 native member gate/独占操作 id，授权线性化只保护短提交，前/后复验，不延长原会话；长解密/校验不得阻塞锁屏撤权。现有 `MemberGate.scoped`（L326–345）和 `ExperimentLease.commit`（L115–129）是模式参考，但 auth for source≠目标恢复发布，旧 debug harness publish 不是真实用户授权。
- [ ] 新授权 owner/new spaceId/new alias/new DB；必须版本化一对一 ID mapping（原 owner/record/revision/operation/refs → local new IDs，不靠 display name/date/value），原 canonical history bytes/origin IDs/digest/source/type/role/time/precision 独立保留，不重写成新原始事实。只有已批准的 local projection/restore receipt codec 可以生成新的身份/操作摘要，旧投影不许直接进入 active WeightRepository。目标 slot A/B 是否允许本人→代录或反向必须独立授权；首批仅同角色且空新目标、无合并/覆盖，历史来源与本地 owner 分离，不复活旧 binding。保留 draft，过时 parent/记录作废显示待核对，不可自动提交。
- [ ] 在全新加密临时空间构建业务内容，复核全部对象 count/hash/role/ref 外键/SQLCipher integrity、原历史与精度、头/派生视图一致，关闭/重开实际 staging 再验证后才原子 publication。不要先调用现有 MemberStore.open(create=true) 发布空成员再填非空；须调整为经批准的 staging creation 与 final pointer commit 原子线性化（实际 schema/marker/codec 另审批）。最后 fsync/private parent & receipt，失败保留旧源/已知合成副本，未发布 stage 永不可见，不借目录扫描采用未知 artifacts。post-commit/late revoke 不删除已完成事务，但旧 UI 不显示；仅 fresh current exact op+digest+source/dest owner 重新对账，无二次恢复/覆盖。同 archive 在首批同安装只允许一次已确认恢复，重放回执与目标绑定；明确另外授权复制/跨账号另审，不硬塞另一 member。
- [ ] 私有备份再独立 MediaStore pending 外部发布（显式同一主卷范围），保留当前 LocalTransfer 系统 provider/URI/owner/seekable fd 及 no replace 约束；所有 hash+完整 HDMB 回读后一次可见切换 + 重新查询，状态不明停止、只补 receipt 不再插一份，不删除不明归属。系统下载目录可能被其他系统工具同步，明确提示；应用不自动上传或借 cloud。未验证 OEM 主卷 semantics 永不启用正式出口。

### T08-C：原传输对账保护（未决/终态可归档后才能支持含 outbox 完整包）

- [ ] 首先用 frozen fixture 在测试隔离声明性布局验证历史 receipt 与 active grant/task 物理/类型隔离、原批 exact key/摘要/正文/owner/source scope/ledger 状态及 ref mapping。原未知批正文≤100 或32MiB原 pending 限值保持；终态无正文不构造。新空间故意不恢复 `WeightGrant`、当前 window/anchor 权威、task token、retryBoot/elapsed、HC 游标、LAN/credential。必须冻结新的 durable “restored origin already transferred/unknown” 防重入规则；仅在 `dao.blocked` 查询不到旧行就允许新 freeze 是 RED。旧 binding/revision 匹配的 historical proof 不等于授权。
- [ ] 仅对账已批准 current member 能查看原 ID/digest/状态；本地 `unknown` 不能猜桌面是否入账。由未来真实重新配对后的独立 authorizer 与桌面原收据精确匹配证明核账，无法确认则保持暂停，不重发、不生新批。对账结果另记不可变 receipt，不改历史。候选不自动建立网络/后台，不从包中重载互斥实验入口。

### T08-D：候选目录逐域扩范围（M5→M6，M7 无真实 durable 业务则仍关闭）

- [ ] M5 原事件、原始 anchors/head/seen/墓碑/coverage 一致，恢复后的可见性明确“历史/待重新授权”，不把旧 HC cursor 或 read permission 交付为当前 SDK。新 raw provider 权限须由系统正常 UI，fresh epoch/ref scope/source identity，SDK 新旧 ID reconcile 按当前 native 规则防墓碑复活/不同 source 混并；拒绝覆盖、授权撤回后旧历史只遵循明确保留语义，不恢复执行能力。
- [ ] M6 ordinary raw manual measurement/sleep/motion revisions、照护 journal 原事件和局部引用闭包、头/未完成/撤销及时间/单位精度；同成员 source provenance+local owner mapping，恢复事件只作为历史，要求真正同 scope 的当前凭据和测量 revision 才能触发后续动作。未交付域/待单独授权域继续不属普通档案，不添加原件或权限。M6 恢复不会自动记药、扣库存、激活系统通知。
- [ ] M7 仅允许在后续真实已审批持久源对象之后登记；当前 BLE driver/review/owner 合成证据不是普通业务档案。设备配对/credential/原活动 token 永不恢复。

### T08-E：实际 native+真实移动环境门（M8 发行的硬前置）

上述所有步骤的真实 Android API36、SQLCipher、Keystore、Room、MediaStore evidence 独立冻结、审核。先同签合成 AVD 4K/16K（16K 兼容关闭）+ 受支持 ARM64 真机/不同 OEM local provider/硬件Keystore，逐表读验、错误码、不泄露；后实际旧 APK、迁移关闭、重启/换机/失钥/低存储/断电。只有 scope 完整且真实验证通过可声明该分批 T08 合格；未覆盖域能力保持默认关，无全量发行或用户设备真实数据。新 ddl/schema/marker、正式 SDK/Release/发布皆须另外批准。

## 4. 真实验收矩阵（现在均待执行，禁止用合成内存模型代替）

| ID | 真场景/动作（合成资料） | 判据/应留证据 |
|---|---|---|
| T08-01 | 精确包升级同 package/合法签名、versionCode ↑，4K/16K | frozen old/new APK SHA/signer/Room schema/ABI/profile；合成 A/B 原密文目录/alias、逐表计数、修订、草稿、prefs、receipt 完整。失败包拒绝，不卸载覆盖。 |
| T08-02 | 真实旧 Room v1→2→3→4→5→6 / 未来批准版本迁移链 | 每段显式 migration 与 foreign/integrity/cipher check，旧体重原值及源/time/digest/revision 稳定；仅 schema/default predeclared 差异和原 in-flight 状态转换。 |
| T08-03 | 未知 layout、额外动态表、真实旧 APK试读/写新 layout、错误版本 | 旧/未知布局 fail closed，拒写不截断，源密文/marker/历史不变，非默许 v6 旧读；未登记域不产生“成功备份”。 |
| T08-04 | 真 SQLCipher 错 key/损坏/旧文件、alias 未找到或失效 | 无自建空库/删文件/放宽 key；原件及发布 manifest、旁文件隔离保留，脱敏错误。旧历史证据不代新 APK。 |
| T08-05 | 非空 HDMB codec + 独立口令、真实 libsodium 双向向量 | 原 HDMB fixture 仍原样互读；新业务对象 now explicit，不兼容旧拒；固定资源参数、随机盐/stream，head/frames order/final/EOF、manifest 对象原 bytes+count/hash/ref、原数值精度；口令错误、未知对象、重复键/ID、超界/截断/删帧/乱序/追加、tamper 全拒，零明文残留。 |
| T08-06 | 非空单空间 A 源，正确新身份新钥恢复到空新目标 | 真源/目标授权与角色匹配，source original provenance exact，独立新 local mapping/DB key/slot，逐对象/全部父链/头/草稿/布局/回执/索引闭包；停止在原旧 ID/foreign owner 导入；原空间及其他 member 完全不动。过时草稿保存但需重审。 |
| T08-07 | A/B/A、wrong source owner / destination occupied、错角色、old token/late callback/lock/timeout | 不导入/不覆盖/不串成员，不泄露是否存在其他人的记录；preview 后内容变动/来源 revision 改变或权属失效，旧票据 refuse；复制档案无 active old credential。 |
| T08-08 | 真实每阶段 failure：staged read/crypto/fsync/verify/cipher open、最后 INSERT/外键 fault/空间满 | 源/目标旧档完整；未发布 stage 不可见，准确错误/清理条件；旧 archive 可恢复，新 stage 不被自动采用；容量先验+IO 错误严格 fail。 |
| T08-09 | 真进程 kill：意图、stage写入、多对象tx、commit前后、private fsync/rename、shared pending/copy/verify/visible/receipt 前后 | 旧包仍可读，未发布坏包无外部可见，完成后重启 fresh auth exact 回执只补记，无第二 publish。已提交后撤权不显示或假称失败后自动 replay，恢复只 fresh authorized reconcile。真实 failpoint 与物理掉电分列。 |
| T08-10 | 真 MediaStore 官方 provider、规范卷/目录、FD 和 picker；假的 provider/cloud/tree/移动路径/同名覆盖/TOCTOU | 未经确认旧 URI/错误 authority/owner/size/不规范 MIME 与正向路径明确区分；不覆盖/不扩大读权限、不随意清未知；公开密文回读整包一致、没有 raw plaintext。 |
| T08-11 | 备份/恢复过程前/中/后锁屏、失焦、取消、native 授权撤回 | 原 lease 不自动延长，pre-publish revoke0写/可见，post-publish evidence 已落账但不交付旧结果；所有暂存密钥/明文清理、日志/通知/最近任务不泄露具体对象。 |
| T08-12 | 原 outbox 各状态含 in-flight/未知 send、重复/同 batch 不同 digest、提交后 ACK 丢失、真实原 receipt | 原 batch/digest/binding/generation/ref 与正文保全（终态无正文），原 grant/task/cooldown 不复活；未知不得重新 freeze/replay/body 清掉；全新手机仅合法核账，无自动发送、无重复计入，历史状态独立。 |
| T08-13 | M5 原来源修订、SDK 墓碑、source/version/anchor 冲突、授权移除与 fresh SDK | 原 immutable source history/source proof 精确；HC 游标及旧许可未归档；restore 无 current claim；fresh 实际系统许可之后 source dedup/墓碑规则通过，同成员历史/新 active head 明确，不跨成员。 |
| T08-14 | M6 测量/睡眠/运动修订及 care journal/引用、作废/暂停/延期/撤销 | 原时间/单位/原因/数据索引与 reference closure 保留，真实当前合法同 scope 测量才可后续操作，恢复历史不自动服药/扣库存/新记录/提醒/权限。 |
| T08-15 | 真实设备 PIN/Keystore 失效/更换/卸载后新设备，用户依法提供备份口令 | 仅以前已验证独立口令密文可恢复到新空间，新随机 key/owner；原机被加密的新资料未备可能永久丢失。旧 alias 丢失原密文留存、不试探密码/绕过设备安全。若 archive 口令丢失无代找/后门，无自动清理。 |
| T08-16 | 可用真实硬件（ARM64、16K）、另一 OEM/系统主卷及物理断电 | 真实页大小、compat 状态/API、SHA/signer、设备平台凭据正常、实际低空间/断电/重启、新旧档 hash/恢复 proof。AVD 进程模拟不能等同物理断电。 |
| T08-17 | 旧未知 schema、失败后重启/回退；原包反复打开但不可重复恢复 | 只支持已声明逻辑业务 schema 与明确新空间复验；同 snapshot/operation/digest 绑定 receipt，错误/失权/不同目标（除独立合法批准）不重复 publish 或数据翻倍。正式回退不直接 downgrade 已迁移原库。 |
| T08-18 | 全档案范围/记录/日志审查；完整已支持对象和未支持对象分别明示 | 未注册/未批准域、独立授权数据/凭据/附件均不得混入；非空未知表、漏 row/原字段必须拒绝完整备份，已支持和未验证项目分别审计，不把部分成功称完整、不中途打开日用。 |

## 5. 本次实际验证：独立合成 SQLite 设计模型，非 Android 实证

两文件位于 `docs/quality/m8-t08-fixture/`：
`t08_archive_model.py`、`test_t08_archive_model.py`（标准 Python `sqlite3 :memory:`，无任何真实输入/文件加密/Room/SQLCipher、Keystore、Android auth/IPC、真实权限或网络）。只演绎**设计状态**：原 JSON+普通SHA不是 HDMB/受信来源证明，模拟 Approval 非真实身份；记录/域/任务表是测试模型，非正式 DDL/wire schema。SQLite 的事务、FK、唯一主键、回滚实际运行；角色/读权限和 no resend 是合成业务不变量，不能凭此声明实际旧 grant 已拦截。模型的“can_resend=false”仅说明没有任何发送能力；真实 `WeightOutbox.freeze/claim/query` 防重复仍须另测。测试中所有 bytes/ID/医疗数值均为虚构，不使用私密档案。

云端 Python 3.12.16 / SQLite 3.55.0：
```sh
cd docs/quality/m8-t08-fixture
python -m unittest -v test_t08_archive_model.py
```
- 初始 17 个测试对未实现模型实际 RED：17失败，exit1；实现之后17/17 exit0。
- 复查添加 source 预览后改变/destination role 错配/历史已提交无正文三条：2项 RED（exit1），修订模型后20/20。
- 按真实 enum 补历史 REJECTED/CANCELLED 终态，原实现拒 REJECTED 真实 RED（21项、1 error/exit1）；补齐终态不携带正文/任务后 **21/21、exit0**。
- 最终模型 SHA256 `3418b2dae2dbf3abae07b0b2bc6fb05bc5167f621f2951b102799a20bbb4475e`；测试 SHA256 `de881ac897de9d35ffdcb50c7c07adae841d9a5e42121608c02090a2d1cb3dc7`；初 RED log `38cff6dc8090603795da9cc03c6dfacd030214147211e2f4259cb11745a7f916`；复查 RED `f1032f745e81a94e4a0d2d29029dd60b106a1ad8779398d8b419fc1e5f7aa3da`；终态 RED `0f34f3ba02a63b3c533b72c288452bad3f20c2ca8cc603b452767dfc690a38ce`；最终 GREEN `4a3db1915a3b2fc3d719d8bb78dc8903a2ded70fa5afae14fbf261d984c62592`（日志耗时可变）。不将其他 agent 或历史 APK 的实证计入本次。
- 实际测试覆盖新源身份映射/原始修订与 draft、作废头/墓碑保留、已提交/拒绝/取消及未知原批只读、原正文 digest/ref、错误 digest/format/closed ref/未知字段、角色/成员错配、已占 slot/dest 拒写、operation/snapshot 重复、阶段 rollback、撤权前零写、提交后旧会话只能 unknown+fresh exact reconcile。未测试真实密码/加密/密钥、Room 任何 DDL/migration、业务 API、系统 provider、真实文件持久性、阻重复发送、权限认证、物理中断；真实矩阵 T08-01–18 全部未验。

**下一步**：先在已授权隔离候选完成 T08-A 真合法升级对与 owner/schema guard，再 B 首次受支持非空业务对象 codec/临时空间 atomic publish 的独立 native 试验，C 补原 outbox 只读回执/未知防重复，D 逐域纳入，E 双页/实体完整回归。未达门槛前保持所有现有 empty-only/Debug/默认关闭/系统备份禁用围栏，不以 M8 预验收代 M8 正式结项。
