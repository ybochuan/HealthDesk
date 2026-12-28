# 普通成员档案保全、迁移与桌面↔手机同步恢复交接（专项方案附录，2026-12-29）

**用途：** 将 Windows Vault、Android Room、M4/R3 历史入账、六类统一原事实和后续业务同步的保全/恢复边界对齐。桌面、手机、采集端始终是各自独立程序、各自加密库；同步对齐事实身份/语义/状态/版本而非共享 SQLite。基于源码只读核查和独立合成设计模型，**未实现正式普通档案格式、迁移、真实数据库、授权、传输、IPC；不能宣称 T08 或双端真实同步完成。** 不改现有完整档案或旧合同，不碰真实私密数据，不启用尚未开发的域。

## 1. 冻结证据与已经存在的边界

| 实际冻结输入 | 证明的范围 / 不可外推 |
|---|---|
| main `3a028883af3fdcb542fd90e47a155d7b21e8b132` | Windows 以下代码实际读取；M1–M4 源码入主线，不是生产启用。 |
| M5–M7 待合 `b34ecaff306678acbdfecf8f33edacfe5873b059` | 对应独立 Android 候选；历史冻源 `04839a3816beec38eb2b6aa1155c7b641fc55c7a` / `80098c9371e8cc95da138b5524d90f2cf74ca9e0`，T08原附录已逐blob核对关键23/23；不能将此候选当已入 main 或日用。 |
| M8-T08 原附录 `885305350bf3c95423d284ba494e0963106150fe`, `docs/P5-M8-T08-nonempty-archive-preservation-plan-20261229.md` | Android 1→6 Room、独立 key、空 HDMB/1、分阶段 A–E/18组真机测试、纯内存 SQLite 21/21；真实非空、密钥、升级、换机仍硬阻断。 |
| 六类源合同 `10150133290f2c69fe38ac3abed83a0539ee2b26` | P2a血压、血氧、体脂；P2b体温、心率、血糖。两端合成各107/126，P1各92，P1b17/5，R0原 oracle 全绿；是合成资格而非生产 wire/写入/发送。 |
| Windows 只读承接 `882d548e14ddd4b3031a0cf38870a38db00dc416`、原子合成 `ed4adf0199c2ce5ae9242f03644d8a9e0f3437cc` | 真实冻结 R0 reader/projection 17/17、独立 SQLite 合成13/13；不等于实际 Vault/Accounts/SQLCipher、迁移、恢复或 typed IPC。 |
| SourceMoment 组合 `f86611719c006665aa76f2d3c4000604153ae2de` | 严格结构的 UTC_ONLY/OFFSET_ONLY/IANA_AND_OFFSET 并保留时钟证据；37/37 JVM、独立源查询合成12/12、M7→统一源承接8/8、冻结原合同；真实设备来源时间、权限与业务入库尚未完成，不用回调序号当源身份。 |

源码与依据实读：Windows `p1/core/src/lib.rs` blob d8ac3b8dd06542d61a5595350cf2402e427cb7d6、`family_backup.rs` 110014e3f779b67de019f4049b3aa136974477a4、`accounts.rs` f564b8712e17ea47dfe2485225534c83df883ac8、`accounts_ingest.rs` 015128e709362c28fca85530289849616c470604、`accounts_device_ingest.rs` 99f654d98872ef1b3c80f6e2183fc8702c97377b、`accounts_device.rs` d7cfa3d57d2660e8e08ad4aa76b8f2db65d97be9、`r3_delivery.rs` 03d600e730a2180958ea2794adf79793c65f5ccb、`ingest_ledger.rs` 7337fae992124bb523986a62471812335027a、`staging.rs` 33330ddd5f6046a02f4394a6634562b4e633e751、`ordinary_export.rs` a4cbf5ec3e2d54de4f355406b9a353f2ce2e6941。既有 `docs/P5-Android客户端与桌面同步技术规范.md` §5.2a、§5.3 同时要求新空间恢复、显式授权、原冲突/未知入账不自动重发、普通业务同步是不同于 R3 的未来通道。

## 2. P0：普通备份必须彻底排除私密域（真实源码发现，不是现状已达标）

**现有完整档案不得重解释。** `lib.rs:copy_rebuilt_known_core` L579–583 主动读取/复制独立加密 private store，L602 检查该 store 完整等价。因此 `Vault::backup_scoped` L855–875 使用 Full 和 `family_backup.rs` L198–203 原 Full 打包不是“普通-only”。即使 `p4_weather_history/scope_v2/scope_copy.rs` L222–241、`scope_v2/restore.rs` L62–89 / L161–180 的 `RequestedScope::HealthOnly`、`HealthOnlyRestore` 也仍走该公共 copier，**其 HealthOnly 特指 W12 天气历史省略，不排私密 storage**。不得把原 Full/旧 HealthOnly 的用户档案删除、重写、静默重命名或宣称普通备份安全。维持原格式、完整读/恢复规则，若需要独立私密归档须独立授权和入口；本附录不开发其内容、不读取真实空间。

新 **ordinary-only 覆盖合同（暂称 OrdinaryArchiveNext；仅计划，未注册）**：

1. 与普通打印/CSV/JSON 导出、旧 Full 与 weather HealthOnly、Android HDMB 空 fixture、Windows .hdfamily v1/v2 各自独立。显式格式+对象类型+版本+coverage（native allowlist），旧读者必须拒新 archive header/marker（沿 `scope_v2::reject_legacy_header` fail-closed 模式，补真旧件测试）；新普通 reader 不接受旧 Full/HealthOnly 作为普通-only 输入，不做 fallback。完整旧档可走旧明确授权的恢复路径，绝不被普通流程重新解释。
2. 实际 artifact 只从已登记普通域的 native typed copier 创建，不走会读取/复制私密的全量 helper 分支。拆分共用普通域重建和显式完整域策略后采用正向字段/表/索引/attachments allowlist；拒未知域、未知表、类型/marker/schema。不扫描排除内容以生成统计。不只删密文附件，还排除私密表/原材料/链接/ID/标签/摘要/watermark/keys、私密存在性、大小/计数、私密 source/attachment path、缓存、IPC 字段、派生索引、错误日志和 tooltip；公开 manifest 永不披露私密存在与否。普通域本身若含无法无损分离的未批准交叉引用，整体 fail-closed 并返回中性“档案范围不可处理”，不暴露私密类别、记录、存在性；只有可证明不丢普通语义的批准投影才可纳入。
3. 人工改变排除的**合成**哨兵内容/有无/大小/名称后创建两份真实 encrypted candidate artifact，独立用合法合成口令完整解档分析：剔除明确归档 id/time 等随机外部元信息后，ordinary logical manifest/rows/sizes/hash 相同；ciphertext 随随机盐/key不同属正常，不能要求原始密文字节相同。比较真实数据库 schema、所有 tables/index/triggers/views、data/attachments、manifest/receipt/导出 UI 的 payload/ARIA/日志，对 synthetic sentinel 原文和引用做遍历负控；不访问任何真实私密数据。普通档案无条件不得携带独立授权域的副本，即使其已加密/仅导入同一 owner。
4. 成员 ordinary-only 不恢复账号/柜/家庭全量文件。已有单家庭备份含用户选择成员及**一个 account-level household cabinet**（`family_backup.rs` L185–187,L429–430），不能逐成员复制一份。若另推出普通家庭 archive，明确选定成员普通范围+独立声明一次家庭柜是否属于该包的 approved scope，原家庭完整合同仍保留；单成员恢复不重复库存、不因照护历史改变记账。普通打印、CSV/JSON 仍由 `ordinary_export.rs` 的十四类允许列表/current revision+MemberAuthority/catalog→permit/digest→commit（L47–119、241–334），是可分享**摘要**非可恢复包；不从新图表、源明细、原序列或普通备份内容直接绕过 permit 导出。

## 3. 双端迁移与恢复兼容矩阵（基于实际代码）

| 已存在源/实际布局 | 当前可保留/迁移证据 | 未来目标与真实阻断 |
|---|---|---|
| Windows base profile 1..15 与特性 marker | `lib.rs:encrypted_db/profile_schema` L280–378，首次 authenticated read、SQLCipher/foreign_keys/secure_delete、明确版本门并调用各域 native schema；历史只读/恢复未知布局拒绝；`verify_copy_layout` L416–429 低层历史 v1..10 仅在 allow_legacy 及 exact trusted DDL 校验时迁移重建。不能直接把旧档开成新普通格式。 | 真实冻旧/新 EXE/候选 SHA、所有支持布局及完整对象名单、逐版实际迁移/失败 rollback/备份还原；现 family current_format 11..15（经 base_version）保持，未识别的额外表/marker，不论是否为空均明确拒绝。 |
| Windows R2/R3 外部来源 | `ingest_ledger.rs` L19–22 receipt/fact/head；+400 R2、+800 R3、+1600 manual marker 在真实事务内写入，mark/device/manual 与表内容同校验（L141–228）；旧版拒不认识的 marker。receipt 原 wire/previous/hash/seq/range/投影/计数/头链复核重建 L771–865；历史可保留但旧 grant 不复制。 | 保留整个原始 chain+所有 fact/version/labels/receipt；新六类 typed 是独立新作用域/codec/layout/marker，不能在旧 R0 表旁加未知记录仍让旧程序当兼容；禁止借 +1600 或运动 marker；实际升级验证旧写入拒绝，不认低版数值替代完整指纹。 |
| Windows 既有 Vault + family Full/scope V2 | copy native known domains + source read transaction + target rebuild/close/readback（`lib.rs` L489–615）；family 每空间≤256MiB、总≤1GiB、64KiB chunk、64 人、128KiB manifest，独立口令/内层随机 archive key；账号 IMMEDIATE + 选成员独占 lease/cabinet，manifest+SHA+chunk校验。scope V2 仅天气覆盖。 | 增加 ordinary-only 新明示格式/reader/guard；保持现有 Full/HealthOnly 兼容但不进入新 ordinary-only。真实 artifact 排除存在性与泄漏是 P0；不得将现有 staging 清理策略改成粗暴删除未知目录。 |
| Android Room v1→2→3→4→5→6 | MemberStore/PreservingHelper 有明确 migration、noBackupFilesDir/key alias、owner check、outbox recover、schema chain；同包同签升级需实际验证，当前候选包名互斥且 versionCode3，不能跨包覆盖/伪升版。 | 见 T08-A；对 true 4/16K API36/ARM64 同签合法版本递增的原/新件做非空 A/B 原位升级、异常/失钥/旧 reader；用完整布局指纹识别候选 dynamic tables。 |
| Android HDMB/1 debug fixture | `verifyEmptyScope` 拒非空/未知表；Hdmb/Snapshot/LocalTransfer 只支持空对象小包（≤4096 B）、恢复只建空库；系统 backup=false/9域排除不等于 portable backup。 | T08-B/C/D/E：新逻辑普通档案对象注册、独立口令、实际新空间/new key/new slot/映射、原 revision/source/draft/receipt/unknown、墓碑保全；不把 Windows SQLCipher/family 包当 HDMB、不放宽旧 4KiB/空限制来跳过 codec/auth。 |
| Android M5/M6 raw/lazy tables 与 M7 来源 | 现 Room v6 marker 之外仍可有动态 manual/HcLedger/care tables，旧同 v6 Reader 不一定识别全文。M7 合成 review/driver 尚无真实业务存储。 | 先登记 typed provenance、完整表/字段/索引/feature/version 指纹与旧件拒写，再实际持久化/可恢复；M5 token/cursor、M6 活动通知和 M7 device grant 不恢复。若未批准或不支持域存在，完整备份拒绝而非静默漏备。 |
| 两端新 schema/wire/ordinary-only 格式（尚未开发） | 仅 P2/SourceMoment/typed review 合成合同。 | native owner + real SQLCipher repository + ABI/permissions + actual restore/old reader 拒绝 + 确定性跨语言 vectors + region/source/precision/time contracts 先通过，之后再授权 schema/原子收发；现有 R0 路由、普通 Entry、旧 backup reader、默认 package 不得收新六类或未知 schema。 |

**禁止误用版本号**：同一数字（例如 Room v6）≠同一 layout/业务语义；每个发布轨道登记 schema/wire/object version、features、marker、完整 DDL/索引哈希、db integrity + 已支持普通域。升级前只在复制的合成原件上试旧 EXE/APK，任何错误密钥、坏文件、高/未知布局、未识别动态表或迁移中断均拒绝并保全原件。真实回退只能到可被验证的旧布局密文的独立已确认恢复或后续合法升级；禁止直接 downgrade 写新档、删库重建空库、卸载重装当升级、旧同号跳门禁。原位升级保持原 logical identity/key（合法迁移和已定义 in-flight→unknown 差异除外）；portable restore 使用新 key/new local owner，与原位升级独立计验收。

## 4. 恢复身份桥：历史身份与当前授权必须物理/逻辑隔离

现 Windows `family_backup.rs` L416–467 用新 account/principal/member/secret，新旧 ID 不等，保存 sourceAccount + sourceMember + manifestDigest 的历史 event；新 account schema/cabinet初始化，无旧 R3 grant；L485–489 publish_dir 是 commit point，后撤权保已发布账号且不 auto-login。现 `accounts.rs::create_member` L186–247 也是新 member 和独立 staged proof。Android T08 §2 已发现 WeightRepository.toDomain 强校验 new space/sourceInstance/slot source、weight/home 原 digest 包含原 scope/原草稿等，并不保全全部原 request 可恢复字节，不能 rehash 旧 digest；需真正 versioned restore-aware mapping。保持旧普通/完整格式原行为。

### 4.1 三种身份与凭证（概念字段，正式 DTO 需单独冻结）

- **原始来源/provenance**：origin account/member/space/source_namespace/provider/instance/issuer/source ID/client/revision/原始采集时钟/原始 operation + digest + receipt link。原始事实字节、原精度、历史 UID/sequence/链不可变。不能仅因 app 重新注册或物理设备名相同把另一个成员认作原来源；同局部 source 在不同 member 保持独立。
- **新本地 owner**：由当前合法 native operator 选择新空成员/槽位、新本地 member/space、角色与独立随机库密钥。源 ID 映射由恢复过程证明，不是账号/设备登录凭证。默认同角色、禁止覆盖旧空间及跨 member/账号合并；若存在另行批准的家庭恢复，完整 source account→new account/member 一一映射且 role 保全，不恢复旧 owner principal/session/binding/permission/credential。Windows 与手机的新 owner 分属各自程序的独立空间，关联须重新建立明确授权。
- **映射凭据（restore lineage proof）**：native 持久记录明确授权恢复操作、exact verified archive manifest identity/digest + ordinary coverage/version、源 owner 和目标 current local owner、ID/refs 一对一稳定映射、原已存在的 operation/revision/fact/receipt proofs、完整性摘要、结果状态和审计。映射只有当前合法 owner 重新认证后才能读取；不将 archive 自述、UI 参数或手机 payload 当授予权限。查不到或无法证实同源/跨成员/失权一律中性 unknown，不泄露存在性。新绑定必须由实际系统/设备/账号 native 流程另行批准，不能从 restore proof 签发 grant。

### 4.2 特别风险：R3 原回执“复制了但查不到”不是未入账

- `r3_delivery.rs::historical_scope` L170–190 按 **原 account/member/binding** 算本地 partition 哈希，原入账事实 key `fact_ns` 不含 generation；receipt key `receipt_ns` 含 generation（`ingest_ledger.rs` L284–295）。同一 binding 续代不产生重复同源事实，原批 receipt 有代次，一次许可消费由稳定 partition 的任意已存 receipt 判定（L673–685），不能靠续代解锁。另外新 binding 与旧来源无自动等价；不能用自报 namespace/device name 或相同测值/时间合并。
- `accounts_device_ingest.rs::r3_local_receipt` L64–109 仅当前已开 member holder 用 native authority 推导 account/member/原 query binding/generation，确证 batch/source/digest、receipt positions/完整 ledger；异常/缺失/损坏返回 None，不是未送达。因此恢复至**新 account/member**后直接旧 locator 计算出新 partition，即使原链复制完整也不会自动匹配。禁止把新的 account/member 硬换回旧身份、重写老 ledger/partition/digest、接受手机自报旧 origin 或自动重建 credentials。partition 是哈希、不能反解原 binding；需要原被认证 backup manifest 的 owner 映射与当时已有可验证的 original locator/receipt 证明（若缺失，保持 unknown）。
- **独立历史对账**候选：仅 Native 已批准恢复映射、本地 current owner/record ref 拿到 original receipt scope proof，再走完整只读 ledger 校验与 original batch/digest/position/whole chain；页面显示“历史已提交（原档案证明），当前同步待核对”，不等于当前活跃绑定 echo 或网络 ACK。只读证明不能为新设备执行发送、续代或查别人的 receipt；同成员原档/新绑定真实哪一份统计有效须通过本地 native 引用/显式冲突核对。原记录已 COMMITTED 或 UNKNOWN/PENDING 不得因为移动端换库新 ID/desktop 新 binding 而进入新发送队列；必须 durable 防重复/未决阻断（不是 UI 按钮）。缺原定位或 digests 不一致便保持 unknown 与保全。
- **实际当前通道**只有原合法 owner 已经持有 native current credential/binding/generation/scope 等真实权限时，才可按 M4/R3 已定义 exact Renew→Lookup（不能重新 Start/Complete/Upload）。过去合成 M4 的证据仅历史 6beaa5d：同一 AVD/Windows native loopback，真实响应200丢失、原证书/原绑定/代次/批号、重新打开 window 只2连接 Renew→Lookup、A/B/A 隔离；真实物理私网/OEM/新版恢复仍未验。新恢复身份不继承旧证书 alias 或 R3 grant，重新配对是新 binding，不得借新授权自动重发旧批。

## 5. 事实、冲突、游标与生效版本对齐

### 5.1 六类原始事实保全，不把 newer schema 打进旧 Entry / R0

| 统一候选原事实 | 档案/迁移必须保真 | 旧通道边界 |
|---|---|---|
| 血压组 | 收/舒同次组 ID，原单位/精度、可选 MAP 与辅助脉搏；原时钟/方法证据 | 不拆成两个体重/普通脉搏，不把可选缺失变数字0；同组修订保持原关联。 |
| 血氧点/序列 | 原 ID/版本/原文数值/每点时间/单位与质量、分段/coverage/设备证据 | 不插值、不拆成伪普通点；缺/零及真实来源范围明确。 |
| 体脂百分比 | 原方法/部位/源设备与 measured/estimated 区分、原单位/精度；同一测量健康值映射的 provenance 保留 | 不自动按体重/BMI推估，不假明确定型；历史设备与新 binding 不自动同源。 |
| 体温 | 原 °C/°F、原部位码、真实测量 vs receipt clock、质量/精度 | 旧普通 Entry 分钟/单值无法无损保真，不自动单位转换或把接收时间当测量时间。 |
| 心率点/连续/运动内 | 原 sample/Session IDs、来源时钟/contact/RR 原样、本地 offset/精度、每轨样本；HRS 真 0 bpm 原合同拒绝（不能用 receipt clock 放宽），明确缺测与其他遥测真零区分 | 不把 BP 辅助脉搏/运动均值/推导心率变独立观测、无可靠源ID/time 的回调只合成/待审，不自动入库/发。 |
| 指尖血糖 / CGM | 原方法（血液与组织液）、原 mg/dL/mmol/L、原餐时声明、单位/精度、原样本/时间与质量 | 不把 CGM 平均/缺测插值当指尖、不同设备算法不强合并。 |

保留六类候选原冻结字节门限≤4096点/512B单点/2MiB字段、严格 UTF-8/合法时间/原ID/递增/半开授权窗。P2a 4–9位小数合成 REVIEW vs P2b DENIED 的冻结差异不能统一到宽松；SourceMoment V1 正确表达时间证据不授读写权限。`ACCEPT` 仅合成保留资格，生产发送/R0资格恒 false，真实 native repository/typed wire/object archive/migration/实际 UI/传输独立批准后才开放。原 R0 v1 只有现有手录体重/合成睡眠/步数子集，不增加未知字段/成员身份/新类型；普通 Entry 仅已批准现有结构，不抹掉 source/context/raw series。运动 SD01–SD04、照护与报告仍各自明确 typed 领域，不能把曲线/summary/派生医学值冒充原事实归档。

### 5.2 版本与历史冲突

- 每域区分原 fact ID、源实例/client 身份、源 revision/operation/native revision/baseRevision、payload canonical digest+原文、source evidence/本地 projection version、授权 generation、提交 receipt。值相等、时间接近、同名设备不等于同一事实；同源同 ID/同 revision/同 digest 是原事实无变化，源 version 增加且 reference/parent/shape/owner 均合法才追加新 revision，历史不降级。相同 ID/version 异内容、同父并发、主源选择冲突、不同来源同一实际事件疑似重复须进入待核对，不最后写入获胜、不按设备时钟决定胜负；保持各历史不可变，选择生效原生指针必须 exact expectedRevision + 独立授权 + 可审计可撤的操作。
- Windows R0 `classify` L360–398 已保留 same-event Unchanged、同正确 identity/kind 且更大 source revision Revised、否则冲突，不能借此实现新双向/删除。新同步域需冻 owner-scope stable source root、source/client/kind identity + append-only history + projection/head + relation + operation receipt，才允许回滚/恢复对账。原有 R2/R3 已提交 source 事实保留原 provenance，与未来业务同步入账链接须有桌面确认，避免一次测量同时在外部账本与普通记录/运动统计重复计入。
- tombstone 三类明确区分：原 provider SDK 删除/authoritative source tombstone（保留证据/版本，fresh source 不自动复活）、普通记录 void/reinstate（append-only user history/权限）、待审重复关联取消（可逆展示，不等于删除任何原事实）。R0 v1 不支持删除标记，不能以空页/未授权/超时/扫描不到/设备断连猜 tombstone；跨端与恢复后不得“还原”墓碑掉历史或恢复过期授权。M5 HC 已有 hc_sdk_deleted、源 identity/seen/head；旧 Cursor token/page/delta/serial/rebuilt 不归档，历史 restored facts 不冒充当前 SDK。M6 原测量/照护 references 在单新授权 owner 中核实，恢复的完成只是历史、不产生新服药/库存/背景通知或记录。

### 5.3 游标（本地历史与 executable cursor 分离）

1. 历史备份可保存已核账的 origin fact/revision/digest/receipt/已提交的历史水位证明；**不保存任何可继续执行 cursor**（HC token、SDK delta、LAN handshake、设备/业务 sync cursor、临时 read lease、token、后台任务、旧 key/cert/active grants）。
2. 未来双向业务同步 single owner 先重新明确授权、协商 domain schema/read/create/correct/void/restore 能力+范围、重建 authoritative snapshot/read generation/site owner/device binding/epoch/sync generation 固定 proof。批准加源不等于自动 scope 全开。Native opaque cursor 只允许绑定 current account/member + granted source scope + snapshotId/window + contract/schema/version + generation + direction + query/page digest；每页限定条数、校验 exact expected cursor/所有事实、顺序、位置/引用、byte limits、当前权限前后；重复或乱序/旧 owner/旧 generation/旧 scope →拒绝/重新 baseline。cursor 只推进当且仅当同一目标成员事务所有事实/revision/index/墓碑/receipt/应用 digest 一起**耐久提交**，回执另查；失败/未知不能 advance/半写、不能 blank page 删除历史。终页完成另记终止而非把旧空 cursor 当初始。若 cursor 过期/恢复/换机必须从 fresh 新 snapshot, 保留本地未决 operations，并与旧 origin receipts 对账后冲突协调，不盲覆盖。
3. 源保留区间/授权窗口和“历史完整性/当前可见性”分开；撤权后停止分发/清当前 UI/cache、旧已合法保存事实按保留策略继续受限；同 A→B→A 不复用 live cursor/late result，只有 fresh member authority 才能查自己的历史归档，旧授权不能复活。

## 6. 原子事务、断点/已提交未回执、恢复保证

| 场景及真实实现依据 | 后继必须满足 |
|---|---|
| Windows 原单空间 `lib.rs` L489–509、517–615 | 源 auth+同一 read snapshot 核完整源/布局；不同临时库中固定结构重建完整普通域 → stage transaction commit → close/readback → integrity + row/hash/ref + ordinary privacy proof → sync+原子发布。旧源无修改、无任意 SQL、未知拷贝拒。普通-only 不调用全量私密 copier。 |
| Windows 家庭 backup/restore `family_backup.rs` L158–219/L394–489 | 明确成员选定+遗漏清单（不打开遗漏 profile）、account IMMEDIATE+独占 member lease 同范围/cabinet；restore 每新 member stage 验完、fresh account/cabinet 一次、owner mapping events、账号 commit→全文件 proof→publish_dir；失败清理只认精确已证归属，不批量递归删除未知 artifact。Windows `sync_dir` L370–372 仍 no-op，依赖文件系统语义，不声称已真实断电耐久；实际 NTFS/断电和低存储必须验证。旧 backup 路径 stage.finish 后 guard 失败会删除本次生成档（L217–218、Vault L871–874），而旧 family restore publish 后明确保留（L485–489）。新 ordinary 路径要区分真实 commit/publication point 的语义：prepublication revoke 未发布；post publication 如果已达到合法 durable commit 保留并不交付旧 UI（需批准/验证），不能把旧备份删除策略误记作新落账安全证明，也不暗改旧路径。 |
| Android MemberGate/T08 | 源与目标再认证、有限 scope、long crypto 不占短提交锁、独立 staged room/key+data/ref verification 后原子 pointer publish、真实重开和 receipt，前撤权0可见，后撤权已合法提交保留且新授权查询。系统公开主卷 pending→copy+fsync+回读→可见，与本地账本不跨库原子；unknown 停止核账、无重复发布。 |
| M4/R3 现有确认 `accounts_device_ingest.rs` L257–290、`r3_delivery.rs` L501–550 | lock order Accounts→account IMMEDIATE→member IMMEDIATE，原 native active member/grant/generation/epoch/credential/scope+short guard，exact ticket 单次消费；member facts+head/receipt+一次许可消耗实际同事务，最后 commit → guarded response；precommit failure 全部 rollback，postcommit lost ACK/撤权 **事实不删、UI/网络不再发旧成功**；仅 current exact original receipt 可核账。模型或 source acknowledgement 不是 durable ACK。 |
| R2 离线包 `accounts_ingest.rs` L303–349 | 账号目标 reservation **先提交**，再成员 ledger 事务，不假设跨库 atomic。成员失败只证明该目标预留，无事实/receipt；不能把 reservation 当 ACK 或跨成员重定向。保留原目标并仅明确重新确认该目标/原 package/digest/authorizer 后重新按幂等核账。 |
| 新 typed 双端同步（尚未开发） | 本地 record/operation/receipt/outbox 的短原子事务与网络 IO 分离；窗口/权限/源版本验证；先 true native validate full group，再同一个 member transaction 写 immutable facts、links/head、conflict decisions、tombstone、receipt+cursor、一次许可/兼容 marker（不借当前 R0 表）。预览零写，拒绝半组成功。ACK lost 时发送端保存原 frozen identity/digest/body 或终态只读最小 receipt，受权 exact lookup，未知保持待核，新程序或 new binding 不自动入网。两程序各自事务，不声称分布式跨端数据库原子性；确认基于 durable receipt 对账。 |

失败恢复通用：错密码/密钥、坏 archive、KDF/大小资源不足、磁盘不足、旧 Reader/未来 schema、dup ID/错误 ref、损坏某一 chunk、并发会话/revision/撤权、掉电/强退各阶段均不得写坏目标或变更源。原档完整保留，未知半产物只按已证明操作归属处理；原机 Keystore 失效或归档独立口令忘记不可绕过，只有此前真实验证备份能恢复，未备新增事实可能永久丢失。显示错误只稳定码；重新认证不自动执行过去未确认动作。

## 7. 执行任务与阻断清单（全部需后续独立授权和真实证据）

| 次序 | 文件/执行入口、RED→GREEN实际验证 | 放行门槛 |
|---|---|---|
| X0 归档冻结（本次预案） | main、M567、T08、六类型及各合成证据冻结；登记各真实构件/支持范围；运行下文模型。 | 不计生产通过，不改 DDL；现有 Full/HealthOnly 私密误读列 P0。 |
| X1 Windows ordinary-only | `p1/core/src/lib.rs`、`family_backup.rs`、实际 scope/archive reader、staging/native authority helpers，先批准新 ordinary archive coverage/header/marker 后实现严格 native allowlist；新独立 tests（拟 `ordinary_archive_scope_tests.rs`）运行真实 SQLCipher Vault/family、普通/私密纯合成差分+独立合法解档验证，对照旧 Full/HealthOnly，旧真实二进制旧读者拒新，不动旧完整档。默认/R3候选分别复验。 | **P0** 真实 artefact/manifest/表/附件/索引/日志/存在性完全排除独立域；老文件/功能原样可恢复，无 fallback 和目标冲突/跨人；真实 Windows 旧件/NTFS/掉电未验。 |
| X2 Android 非空与版本 | 复用 T08-A/B：MemberStore, PreservingHelper, Room exported schema/migrations, WeightRepository/HomeRepository；Hdmb/Snapshot/LocalTransfer 新业务 codec/真实 staging。实际 frozen 同签 versionCode↑ upgrade APK/旧APK、API36 4K/16K（compat off）真 native SQLCipher/Keystore + actual system auth/picker、ARM64/另一OEM、空间/断点；T08-C 保 outbox 旧批/新 scoped holder。 | **P0** 21模型不能代真实 T08-01–18；非空、失钥/错 key、保留旧历史、未决不重发、无新老身份授权混入；同包签名和真 native 未过不开放真正数据/正式发行。 |
| X3 恢复身份桥 | Windows `family_backup.rs` / native source archive proof / `accounts_device_ingest.rs` historical-only lookup；Android `WeightOutbox` / MemberStore/restore mapping，独立 native owner/receipt tests（拟 `restore_lineage_tests`、androidRestoreLineageTest）两端原备份事实+同ID/different digest/成员错配；真实对账不复活 grant。目标 mappings/digest 不能由 renderer/包内自述授予。 | **P0** 先证明 same owner/new identity，查 original partition→历史 receipt 不充当 live/current ACK；原未知阻重复 durable；失败/错 scope neutral；桌面/手机恢复后独立新授权，原旧绑定不得 revive。 |
| X4 同一版本六类 native domain/migration | 原 frozen contract 1015013/SourceMoment/P2a/P2b → 真原生 parsed input/facts/revision/head/conflict/receipt 存储；旧R0 读者拒新，不新真假混装；SD02与数据归档共用原事实版本而非 UI/runtime shadow store。已成合成17/13不得直接宣称真 transaction。 | **P0** 完整真实 precision/time/source/tombstone/head/ref/旧Reader/备份恢复一致及原生同成员作用域；未批准 schema/marker 不写产品。 |
| X5 双端 actual sync | native same scope snapshot/wire negotiation、opaque cursor、每页 facts/head/receipt/cursor 同 txn；旧 binding exact M4 recovery（只原授权范围）与新业务边界分开；真 Windows+API36 cold/4K+16K+ARM64、新 package+合法签名证据，真实物理两端授权 LAN、遮罩/撤权、断网/重启/掉电/错 digest/丢 ACK、双向冲突与回滚脚本。 | **P0** 新 typed/业务同步端到端真实成功且 unknown/重复/冲突可对账，none/old cursor 不推断删；无跨人/旧权限或者两端普通统计重复。 |
| X6 正式移交及 M8 | 独立 supported-capability 矩阵与 T08/SD02/SD03/SD04 真正同一冻结 source+artifact、SBOM/license/签名/ABI、更新和 nonempty restore/回退、默认 IPC/feature/permissions 不变；旧 scope 可用。 | 正式发行/日用安装另授权。任何失败保持候选关闭；不能以全局“10分方案”字面当质量实测。 |

推荐已存在的定向命令（未来冻结真实构件和隔离缓存后原样执行，**本轮未执行**）：
- Windows `p1/core` 原 `cargo test --locked --offline family_backup`、`cargo test --locked --offline --features mobile-r3-candidate r3_`、`cargo test --locked --offline ingest_ledger`（先 `-- --list` 确认确切测试捕获数；候选新增测试走已批准 feature/真实本地 SQLCipher root）；完整默认和显式 R3 回归/真实旧 EXE WebView2 隔离版。实际 NTFS 不用 Linux 内存事务替代。
- Android 真实 SDK36+ 已锁定依赖下的 Gradle `assembleDebug assembleDebugAndroidTest lintDebug`、专门合成 AVD/真实 hardware page size/compat/signer/hash、旧版本升级和 native restore tests（新 test class 在 X2 批复后冻结，当前未存在）。不要卸载用户程序或用不同 package/signature 冒充覆盖。
- 冻结合同 `bash contracts/health-exchange-p2/check-combined.sh`、`bash contracts/health-exchange-p2/desktop-handoff/check.sh`、`bash contracts/health-exchange-p2/desktop-handoff/atomic-review/check.sh`、SourceMoment `python3 mobile/health-source/check-combined-quality.py --deps <locked-jars>` 须使用各自冻结树/依赖摘要；可复跑不代实际新 native。R0 原 oracle 保持原样。日用/CI/main 本次不启动。

### 7.1 真实验收矩阵（均待验；不能借本次模型）

| ID | 测试事实与判据（实际加密合成档、真实 member auth） |
|---|---|
| D01 | 真实 Windows Full/旧 weather HealthOnly 可复验原格式；ordinary Next 对除排除域外完全相同的合成输入两份独立解档等价；排除资料/存在/大小/标签/链接/缓存/receipt/summary/manifest/UI/日志均无，旧 reader 拒新普通档案且不修改密文。 |
| D02 | 普通备份 unknown table/extension/version/普通域无法无损拆引用、错误 key/坏 hash/manifest+chunk超界，完整 backup 拒绝、原件/枚举不变；不会 fallback Full。 |
| D03 | Windows 支持旧 base/marker、R2/R3 原链、实际新 marker/精确 layout，真实 old EXE拒写/迁移失败，原历史/receipt/source/projection hashes 保全；旧领域普通流程回归。 |
| D04 | Android 真 same package/signer/version ↑、Room 1→6和批准新 layout、A/B 两槽；真实低空间/错误 key/Keystore失效 old files 保留与完整 revision/草稿/原批/源，拒旧APK未知 layout。 |
| D05 | 全新合法目标恢复：新 account/principal/member/space/secret、原 ID/Digest+映射、全部普通历史/生效/墓碑/冲突闭包，已存在目标 refuse，源及其他成员不动；家全量恢复一次柜/单成员不改柜。 |
| D06 | 越 source/target owner、错角色、重复映射、原 archive digest/preview change、切成员或撤权；恢复未发布 zero visible/不泄露原成员是否存在，旧/new operation 不重放；复验真实 native auth。 |
| D07 | Windows 账号 reservation precommit vs member commit fail；source snapshot 及多级 stage fault/最后 SQL abort/真实磁盘低空间、fsync/rename/receipt 之前后中断退出；源保全，新 stage 未发布不可见，postcommit fresh exact reconcile，只已知归属清理。 |
| D08 | Android 非空 HDMB/实际独立口令/libsodium 与 SQLCipher/Keystore、用户 picker/系统主卷；多步 commit/visible/receipt 断点、旧包/新设备、真断电与进程死分列；无明文、错口令零发布、独立口令遗失无后门，未备数据损失明示。 |
| D09 | 原 R3 ACK 丢失、原 exact batch/generation/partition、同一 digest和不同 digest、新 owner映射后的 historical-proof 路径、错/未知/其他成员都中性 unknown；实际新成员旧 grant/证书/anchor/cursor不能 revive，新 binding 不使 old UNKNOWN/COMMITTED 重新 freeze/send。 |
| D10 | Six typed 每类原 source/issuer/client/version/原字面值/units/时间证据/quality/series+缺测、同源revision和 cross-source conflict，逐点/nature/aggregate计数一致；legacy R0 不接受新 payload；作废/SDK墓碑不复活，不因无权限/空页删除。 |
| D11 | 真实业务 snapshot+opaque cursor，旧/新 epoch/generation/schema/source/window/page id、终页、空页/失时效；读前后 auth，事实/索引/receipt/cursor commit 前断点 whole rollback，commit 后丢 ACK 精确核账，未决本地修改保留。 |
| D12 | 同父并发修订/原源和普通 R3 记录关联主源冲突：两边并列全部原 revision/source，用户明确决定新的 expected revision/生效指针、可撤销且不改旧史；同一运动/测量只计一个有效头，历史各自可核。 |
| D13 | Windows↔Android 真系统授权、双端 actor/member/epoch/role/scope/physical private network、owner撤权/锁/重启、原绑定 renew/新配对、对照 exact native receipts/数据库/日历/趋势/普通导出；默认无候选 listener/权限，失权不显示，旧档恢复无自动提醒/发送。 |
| D14 | 真实设备丢失/alias失效/重装/OEM换机、明确用户恢复授权/新身份重新配对；原密文和独立备份不破坏，已合法事实只读保全；未授权域不能被普通备份间接发现或恢复。 |

每项必须锁定 frozen source tree、构件 hash/signer/version/feature、实际 database schema/marker/原 owner/新 ID 的**合成**证据、accepted/rejected/zero-write-count/receipt/watermark/digest、明确实际运行环境/日志/exit/skip。物理断电由独立受控真机/Windows测试，不把进程退出模拟作其替代。仅设计/合成状态结果与真实 native/跨端证据严格分栏，用户真实健康数据不得用来验证。

## 8. 本次新增实际验证（纯合成逻辑模型，不是数据库/权限/加密/传输）

目录 `docs/quality/dual-archive-bridge-fixture/` 的 `bridge_contract.py` + `test_bridge_contract.py`：只含虚构字段和 abstract old/new identity。没有真正 manifest、Vault/Room、SQLCipher、DB I/O、设备权限、crypto、HDMB、真正历史 ACK/业务协议；`ordinary-vNext` 是测试标签（不是新的产品规范名），模拟 allowlist 只含两类玩具 shape，不能代真实普通 copier/schema。新 identity proof 中 verified/confirmed/授权只是合成假定；CursorModel 原子替换是逻辑练习，不是真数据库或跨端事务。与 M8 的21条内存SQLite模型和 ed4adf0 的13条独立 SQLite 保持分离。

云端 Python 3.12.16，复跑：
```sh
cd docs/quality/dual-archive-bridge-fixture
python -m unittest -v test_bridge_contract.py
```
- 18条初始 stub 真实 RED（12 fail、1 error，其余拒绝空实现通过，exit1）；完成合成模型后18/18 exit0。
- 复查追加“一原批key、两个不同digest必须拒绝”及“排除字段不可访问”的合成哨兵：20条1 RED（exit1），修后 **20/20、exit0**。
- 覆盖：普通-only 语义/旧 Full、HealthOnly拒重解释、不同排除内容存在性在 toy projection 不影响输出、unknown 字段拒绝/真零原样、verified+confirmed/new owner mapping proof/重复映射/历史 receipt exact generation/digest 和 noncommitted unknown、接收端 old cursor/stale generation/snapshot/lost status、页事务逻辑0写/历史版本/冲突不 advance、终页禁止复入。新增 noninterference 测试不是实际加密 backup 私密排除证据；真实 D01–D14 仍未做。
- 最终 model SHA256 `9c5ad19caae1ab359adff4d810af5d6f2806eba584f96c1f7e5399dcc18313af`；tests `091b234373db73dc4dd8b9c3641152bf35d05297d00a80ac481d79d69f566027`；RED `b7e09b429e27c414840d4935c7e81452839aa9be22d203957052c4178e235e80`；复查 RED `610e4e635d13724e26cfd9cc44b1530b8ab467f5363f0079a682c56cf22b2014`；GREEN log `746d3b5ca87e75b4bedb3dab674fb0ac456e4266860d599ba84ae247f4b9633e`（耗时变动）。

**结论：** 方案现在将 Windows 普通-only P0 排除、Android T08 非空、历史 receipt/身份桥、六类 typed schema、后续双向冲突与游标形成共同施工/验收门。先 X1/X2 各自独立原生合成候选再 X3 真实恢复证明，再 X4/X5 当前授权下同步才可启用；真实全部未验，不把方案质量或合成测试当产品完成。严格保留旧 Full/HealthOnly/HDMB 空 fixture 和原历史、不触碰原真实档，不开私密、后台、网络或共用程序/库。
