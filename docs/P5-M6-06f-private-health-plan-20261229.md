# P5 Android 06f 性健康独立专题实施计划（2026-12-29）

> 仅设计候选，尚未实现或验收。面向后续执行者：使用逐任务 TDD/独立代码审查；每小阶段先 RED，再最小实现、GREEN、冻结证据。禁止以本计划、桌面功能或既有 M6/M7 合成通过代替手机功能的真实验收。

**目标**：在手机本地独立实现原规范 06f1–4 九项业务，严格隔离普通健康域、其他成员、桌面及第三方来源；先完成权限、密钥、恢复和不泄露证明，后实现业务。

**架构**：独立私密子域以当前原生普通成员租约为必要但不充分条件；第二道独立凭据、固定时限短授权、短事务仲裁、加密私密账本及私密原件均由原生层负责。现有 Android 通用数据层、统一来源、普通同步和桌面 B2 均不获得访问权；复用其已审的值语义、同版测试向量与会话机制，不共享实际记录、数据库、凭据或密钥。

**实际设计基线**：`04839a3816beec38eb2b6aa1155c7b641fc55c7a`（tree `c88029bc1ac15dc54f5ea905be8ab9190a1309c0`），只读审查，不生产写入。按 Kotlin/Compose、现有 JDK17/Gradle/Room/SQLCipher，min/target/compileSDK 36、两种页大小。独立候选不放宽现有依赖/ABI/签名门禁。

## 0. 实际代码、合同与差异

| 原项目证据（同一冻结树） | 已有能力/限制 | 手机承接决定 |
|---|---|---|
| `docs/P5-Android客户端与桌面同步技术规范.md` §2.2、§2.3、任务表 | 06f1 私密记录 1–3；06f2 4、6；06f3 5、9；06f4 7、8。单独门控，进入“我的→隐私→独立解锁”，普通经期属于06c1；不借用R3 | 九项逐一验收，导航仅固定中性入口；不得按存在/启用/数量改变普通页面 |
| `p1/web/src/b2-schema.json`、`b2-messages.ts` 与 `B2Candidate.vue` | 29个实际 details 字段（包括通用 time/links、采用 section 字符串和枚举数），29个自带来源组/单位的指标、双语标签、九个标签页 | 以实际 JSON 逐字段生成冻结访问表/版本与映射测试；不复制 UI 特例、自动加载或桌面资料 |
| `p1/core/src/private_space/sexual_health.rs` | 记录 section 1–6及9、默认旧 section=1；Answer 四态、TestState 六态；16KiB UTF-8 payload、严格日期及字段约束；AEAD AAD含记录+修订 | 独立手机新写必须显式 section/版本，拒未知或错域字段；原文十进制、时间和未知状态不推断。桌面旧值只作合成向量，绝不读取历史 |
| `p1/core/src/private_space/b2_grants.rs`、`safety_grants.rs`、`access.rs`、`p1/core/src/b2_private.rs` | 独立凭据重验；固定读300s、确认票120s；操作号+当前 book stamp+请求内容绑定；消费票据、加密回执及两次授权核验；撤销/停用独立；桌面 b2_status 明示 exists/enabled | 不直接移植状态接口。未独立授权仅中性入口/拒绝；私密状态仅在显式私密设置/凭据流程下局部处理，不进入普通设置、诊断 |
| `p1/core/src/private_space.rs`、`history.rs`、`files.rs` | 独立随机32B数据密钥/恢复密钥、Argon2id v0x13 (19456KiB,2,1,32B), AES-256-GCM；v15加密历史；筛查原件 PNG 限1MiB，总限16MiB、128对象；活动记录摘要按选中ID、1–100条、有效及不重复 | 仅参考语义和冻结互测值，手机独立容器和格式版本。不可直接复用桌面v15数据库或其密码、Keystore/系统凭据、旧B2导出/家庭恢复 |
| `p1/web/src/b2.ts`、`B2Stats.vue`、`p1/web/tests/b2.test.mjs` | 私密统计仅section1次数，已知时间及已知保护分母，检测按测试日优先，私密日历；空/0明确区分；7/30/90/365日 | 保留这些事实口径、同时显示样本数，纯函数仅接已授权有效记录，不产生普通指标、推断风险 |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/LeaseArbiter.kt`、`app/src/main/kotlin/org/healthdesk/preview/MemberGate.kt` | 进程级唯一普通租约，真实顶层、焦点、屏幕、系统 credential，15min inactivity；`scoped`工作前/回调前检查，`commit`线性化；实验生命周期 claim/revoke 已有 | 接入当前原生本机成员空间及前台失效链，不传UI自报slot/id，不把Slot.A当自然人证明。私密子授权不得延长普通或独立期限，不用现有实验普通授权冒充二次凭据 |
| `app/src/main/kotlin/org/healthdesk/preview/MemberStore.kt`、`app/src/main/java/org/healthdesk/preview/MemberDatabase.java` | 普通noBackupFilesDir、AndroidKeyStore设备凭据AES-GCM封装、manifest/intents/独占发布；普通 Room v6 仅成员、体重/草稿、主页、outbox等 | 可复用语义及真实故障注入，不能把私密表塞进普通MemberDatabase/MemberStore.inventory、opened member或普通schema；独立文件容器/密钥/生命周期 |
| `app/src/main/kotlin/org/healthdesk/preview/MainActivity.kt`、`ShellState.kt`、`AndroidManifest.xml`、`res/xml/{backup,extraction}.xml`、`app/build.gradle` | 普通4页，FLAG_SECURE及禁recent截图，Shell只保导航；实验互斥，Debug隔离；allowBackup=false且云/普通设备transfer排除全域；Android36.1跨平台路径尚需真实审定 | 新独立构建默认关闭，私密屏幕与Compose/IME等实际实测，不能仅信FLAG_SECURE或配置；不接入系统备份、分享、通知、文件扫描或外部依赖 |
| `p1/core/src/private_space/safety_grants_tests.rs::b2_independent_revision_and_locked_restore`、`private_tests.rs` | 桌面能在其独立凭据下恢复私密内容（该案例通过桌面backup路径恢复） | 此证明只属桌面；手机普通备份必须完全排除私密密文/存在性，另立私密恢复用途，不能无意照抄桌面家庭备份 |

另：桌面 `B2Candidate.vue::loadLinks` 可在显式请求后加载普通访视、药品、经期条目作链接候选；手机本阶段不实现该跨域能力，禁止自动查询，不保存可枚举的普通 ID/药箱 ID/名称、桌面文件、源链接。独立真实文献/医疗判断非本项目；只管理用户自主录入和经授权的本地资料。

上述“Android 已有代码”均为源码审读，不是新运行结果。全树路径搜索未见06f模块或私密账本；已冻结 ordinary v6 表声明未包含B2。新阶段不得损坏 M5/M6/M7 已验合成候选。

## 1. 安全模型与发布前置（06f1A，九项实现前）

### 身份/凭据/密钥

- App 内真正的自主管理私密域，即操作者在当前本机空间完成设备认证后，使用该空间独立性健康凭据。仅当前普通本机成员租约及稳定本地空间身份（不是显示名、Slot编号、桌面账号或家庭关系）可请求私密流程。代录/代理、家庭管理员、配对、HC/OEM、其他私人模块凭据均不能获得授权；凡当前空间身份模式不能可靠地区分本人/代录，默认拒绝，不因Slot.A强行放行。不得宣称设备身份等同自然人。
- 私密空间被独立显式创建，不从普通档案/旧桌面空间自动发现或初始化。独立随机数据密钥、独立恢复秘密及每个容器/用途不同 salt/AAD。KDF建议以桌面冻结参数为同版合成互测起点，API36真实性能及依赖许可、严格锁/验证和16KB ABI审定后才采用；不能把debug libsodium/JNA 或设备PIN、普通DB key、口令哈希、课题fixture作生产私密凭据。私密口令以桌面 `p1/core/src/lib.rs::valid_pass` 明确最小边界为审订起点：trim后至少10个Unicode字符、原UTF-8至多512字节、不含NUL，保留原口令字节，不归一化；若增设强度约束需单独评审，拒不达标口令及明文持久化；重试节流/限资源、凭据比较与密钥解封使用已审原语。
- 私密本地容器独立 AES-GCM 认证封装、SQLCipher加密（全部元数据、修订、原件、私密操作回执/草稿同域；不存在公开索引）。密钥绑定 containerId/真实成员空间id/域用途/布局版本；私密记录与对象进一步绑定稳定逻辑记录 id、revision、对象 id 与内容版本。独立密钥包装与设备绑定用于保护本地容器，恢复时不能偷偷跳过独立秘密；AndroidKeyStore非导出、设备凭据有效期绝不能代替业务私密授权。不能承诺设备密钥失效后不靠独立备份仍可恢复；采用何种local wrapper/recovery组合应由安全评审冻结并跑损坏恢复向量，不能边上线边决定。
- 随机无意义路径、独立private noBackup目录、不在普通DB增加表/列/标记、不在普通空间清单、索引或备份中添加私密存在/启用位。新布局版本、严格解码、遇到未知/旧版本只读拒写或需后续独立转换审议，保留源密文；禁止destructive migration。用与 `MemberStore.open` 相同的可恢复独占发布思想，但独立命名和意图。创建需向用户确认恢复秘钥保管，创建过程不发读grant，只有完整校验且合法原子publish才承认；同操作双击与不同空间并发无串档。普通层不能查询该目录或对象，即使普通备份不含内容也不得泄露计数或大小。
- 安全目标限定应用/授权内非可见性：同普通表数据下，私密空间不存在、空、有多记录、锁定、停用、删除失败的普通输出语义一致。Android OS整App磁盘占用、用户主动截图外拍、root/已攻破系统等无法声称完全无侧信道；报告只给实际证明的威胁边界。FLAG_SECURE不能代替生命周期/IME/可访问性、诊断或跨平台备份验证。

### 原生独立权限接口（名称为计划、未建文件）

`PrivateScopeRef`（native内部不可UI构造）：当前普通租约/owner实例/稳定本地空间ID、资格、普通epoch、私密容器ID、generation。
`PrivateGate`（进程唯一协调器）：`request(scope): Challenge`，`authorize(challenge, credential): ReadGrant`，`revoke(scope, reason)`；凭据byte/char数组仅内存、短寿命，所有取消清理；挑战唯一、绑定用途、超时、一次消费。创建/缺失提示限于用户显式进入的私密 setup 流程，不在普通接口返回真实存在性；错误反馈不让公共调用方区分“未建/已建但无权/别成员/停用”。
`ReadGrant` 内存固定300秒（单调时钟，now>=expires拒绝）；不得经触摸、读取、写入、摘要或恢复焦点续期，不存SavedState，不跨进程/Activity复活。系统认证返回前无旧内容。只允许一个活动私密域owner；离开私密路由、前后台、窗口失焦、topResumed撤销、fold/split/配置变化、屏幕关闭、切人、普通租约失效/设备被锁、关闭私密、进程死亡，立即遮罩、取消挑战/票、关闭密钥、清空私密图表/选中项/摘要/原件及无明文草稿。关闭密码、会话活动、撤销/重新授权均独立。
`prepareChange(scope, grant, operationId, stamp, change, privateProof): WriteTicket`：每次二次独立凭据，固定120s且截止不得晚于读grant；规范字节及digest/operation/用途/当前record revision/当前book stamp绑定；不允许以nonce/普通认证代替。票单次消费（含错误请求），不能更换目标、内容、scope、原件、回执或操作号。
`confirmChange(scope, ticket, sameChange): PrivateResult`：在统一原生串行仲裁内短事务重读真实版本、当前授权、用途及期限→提交；不持仲裁锁等I/O、密码KDF或网络。撤销先线性化零写入，合法事务先提交则保留事实、禁止旧结果交付；同操作同摘要回执是私密不可变证据（再次独立授权才核对），同号不同摘要冲突；提交未知禁止盲重发，不以“超时”宣称零写。删除/凭据换、恢复、停用及独立备份必须独立操作用途/票据及可追溯回执，不共享普通回执。
`read(scope, grant, query)`／`summary(scope, grant, stamp, ids, privateProof)`／`readOriginal(scope, grant, exactOwner, exactObject)`：每次执行前、交付前重新校验，异步结果必须检查同owner+generation；摘要1–100条不重复有效记录，仅日期与用户摘要原文，独立证明且stamp一致；原件须仍是该记录有效关联，脱钩/作废后不读。趋势只对已授权有效事实、明确范围作纯投影。

### 安全通道全禁（首批与最终发布门）

普通首页、所有普通专题、搜索、日历、家庭/药箱、普通报告/医生摘要、卡片/小组件、快捷操作、导入管理/来源队列、R0/R3/M4/M5/M7/统一来源与运动、第三方健康APP、通知/提醒/WorkManager、普通备份/恢复/导出、系统云/设备/跨平台迁移、统计日志/崩溃文件及普通存储诊断不读该域、不知道其存在、不返回id/计数/状态/大小或指示器。固定中性入口仅呈现候选能力而不反映成员是否建域。任何跨域新需求必须另行用户授权、合同与真实审计；默认不主动联动桌面、药箱或健康平台。禁止普通备份带私密密文或“存在性”，包括附件、对象名、密钥/包装器、专属恢复记录、私密操作digest。私密复查仅独立页内计划，不注册任何公开提醒/通知，不能成为普通事件或自动服药事实。所有对外分享/剪贴板/截图/打印/SAF导出默认关闭；独立私密加密恢复文件属于下文单独用途，不可由普通分享入口产生。

## 2. 四阶段实施拆分（按原 ID；候选源码建议）

**目录约定（未创建/仅未来实施）**：`mobile/android/app/src/m6PrivateLab/kotlin/org/healthdesk/preview/privatehealth/` 保存只在专属Debug生效的 host/容器/页面；`.../src/m6PrivateTest/kotlin/org/healthdesk/preview/privatehealth/` 为专属仪器测试；纯数据/权限合同可独立模块 `mobile/android/m6PrivateContract/`（需root决定模块是否确有独立依赖价值，复用现有单向依赖，默认app/contract不带私密实验）。`src/noM6Private/` 默认禁止入口与调用；仅未来审核后在 `app/build.gradle/settings.gradle` 添加互斥 candidate 构建和source sets，不新增生产权限，不与M5/M6/M7互开，不升级普通Room v6。所有文件名为建议的后续设计，不是当前实现。

### 06f1：独立底座 → 私密记录（九项1、2、3）

- [ ] **06f1A RED**：先纳入第3节 S01–S09 和 E01–E04 的适用项、S10整域删除的权限与恢复设计审查，构建入口默认不存在；合成 wrong member、普通PIN/其他模块秘密和stale回调不能产生grant，固定300/120s，A/B/A失权、恢复加密包、创建中断、密钥丢失、普通备份不泄露全部先证明。不新增真实数据入口。建 `PrivateGate.kt`、`PrivateKeyVault.kt`、`PrivateSpaceStore.kt`、`PrivateBackupPolicy.kt`，独立原生容器和锁定。复用 `MemberGate.kt` 的真实生命周期/仲裁挂接，先对普通 lease 的 `LeaseTest.kt`、恢复/存储/事务测试做回归；涉及普通gate仅最薄接口，不能给实验获取通用OpenMember写权限。冻结SDK36 x86_64两页签名、密钥/密文、无权限及默认关闭证据。
- [ ] **06f1B RED**：领域文件 `B2Event.kt`/ `B2FieldContract.kt` + `PrivateLedger.kt`，`PrivateEntryScreen.kt`；对原schema和message的所有section/field先锁冻结向量。Activity (1)、感受(2)、性功能(3)按各区允许字段，保留匿名标签/自主选择及未知，不要求披露不适、同意或敏感信息。日期、可选HH:mm、次数、时长、保护、同意、不适各自表达；原说明可编辑，禁止把缺失自动等于“否/0/阴性”。新写count仅section1需明确 1..65535；其他section采用合同既有内部count占位1但不参与次数统计，不能暗示用户填写不存在的次数。显式记录时间缺失与数值0保留；不编造UTC瞬时/时区。未知、越界、重复字段/枚举、控制字符、超限、错section/改section的修订均拒绝。
- [ ] **06f1B GREEN**：只允许显式创建、修订、作废/恢复四种合法业务动作；修订与原内容不可变，原因同私密域，删除语义见06f4。私密时间线与列表、详情、快速录入、展开的分栏、缩放/中英/深浅显示；隐藏不是删除。任何关闭时前台草稿清空；不可用普通持久化Saveable、剪贴板、IME日记或日志；若加私密草稿需另经加密 & 失权测试。记录真实原始数据版本与明确来源；不添加同步DTO。
- [ ] 完整跑相应 S/E/B 各组、历史普通合同与实际双页原生，冻结分支。不以“功能可点”替代密钥/恢复门。

### 06f2：检测与随访、用药与预防（九项4、6）

- [ ] `PrivateScreening.kt`、`PrivatePrevention.kt`、`PrivateAttachmentStore.kt`、`PrivateFollowUpPanel.kt` 及专属测试。先补 TestState `notTested/pending/unknown/negative/positive/inconclusive` 六态，均不转换为零/阴性；真实日期约束 `event<=tested<=nativeToday` 且 notTested 无 tested date；followUp>=event，可在未来、与真实用药/完成事实分开；选择不自动跳过用户二次凭据。普通药箱不扣库存、不标记服药，不复制普通药品记录。
- [ ] 原件先置“不可用”直到独立批准的本地选择实现（不访问全相册、不新增权限、网络或自动相机/OCR；云提供方/真实本地性不能证明则拒绝）；首批只考虑按桌面原义 section4 PNG≤1MiB，密文总限16MiB/128件，验证实际结构、像素/解压上限、截断及恶意格式（不信扩展名/MIME）。先选择后明确确认，明文只短时内存，不生成公共文件、缓存、缩略图、URI或原件名；加密写与记录关联单事务或经可恢复发布，脱钩/作废/撤权拒绝旧owner。section9的report字段是自主文本，不把它扩大成附件权限。若Android原生安全选择不能证明，则保留结构化记录，附件独立标未完成。
- [ ] 私密随访只在已授权专题内显示日程及过去事实，提醒权限/通知/普通日历无变化；状态待出、未知、作废与真实检测结果明确分离。无自动诊断、警报、建议模型或替医生判读。
- [ ] 通过 B04–B06、S/E回归及私密失权时回调/原件测试，单独冻结证据。不与活跃M6 ordinary care或M7桥合批。

### 06f3：避孕与生育、生殖档案（九项5、9）

- [ ] `PrivateFertility.kt`、`PrivateReproductiveProfile.kt`、`PrivateMetricProjection.kt`；冻结29项指标的组、原单位（cm/mm/mL/°）及可选自定义值、来源、时间、姿势、方法。采用精确原数值字符串，拒指数、负数、超24字符、部分小数、错单位/组，保留 `12.300` 而非浮点截断；schema中源为3（相应专业来源）才允许指定mL标准项，遵从实际字段枚举；profile!=1禁用metric/reading/custom/unit，profile=1按anatomy组与自定义规则。未明确值不可推断补全，不自动标准化为普通身材/体重/活动指标。
- [ ] 避孕/生育计划、方法、用户备注为事实或自主计划，不由性活动推断受孕、避孕成功、风险或周期。普通经期06c1保持独立，本模块不访问 `cycle.ts` 映射的任何实际数据，也不将私密信息进入经期预测/提醒；不访问桌面 private container/文件/旧B2历史；没有获准迁移格式。
- [ ] 私密字段的links仅保同域明确授权的 id/修订关系并核对；桌面通用字符串links既有语义仅供合成兼容审查，本次不读取任何外部普通id；未实施的链接不出现可用按钮。记录来源及修订版本明确，不导入第三方健康平台。
- [ ] 完成B07–B08及权限、普通周期、普通数据/通道回归，再冻结。

### 06f4：统计与权限（九项7、8），独立恢复/删除全面验收

- [ ] `PrivateStats.kt`、`PrivatePrivacyPanel.kt`、`PrivateArchive.kt`、`PrivateRestore.kt`、`PrivateDeletion.kt`。只用授权范围内有效记录：7/30/90/365本地自然日，明确样本数，只有section1计次数/日历；时间有记录才参与总和与均值、0保留；均值按该组次数（不是天数/全部记录）；未知保护从明确yes/no分母排除，分母零呈“—”；section2感受统计独立，检测按testedOn优先、回退event day并标明；无合成评分/趋势断言健康风险。显示单一独立模块内摘要的二次凭据、stamp、范围；不可导入主页/普通就医摘要。只允许本机安全阅读，屏蔽外发。
- [ ] 停用立即撤销grant与票据，保留密文；启用需要独立证明，仍不解锁。凭据更换、恢复秘钥轮换，双重确认，按原容器所有权/独立proof/ticket原子替换包装器并验证完整性，不重写事实；旧凭据/恢复秘密撤销语义仅针对活跃容器，已有外部独立备份可能仍需旧秘密，须告知。凭据不可找回时不降低认证、不清空重造、不返回明文；丢失两种秘密时不能恢复，保留密文。
- [ ] 独立恢复必须在新空目标且当前本人独立授权下显式操作，先严格文件magic/version/长度/数量/KDF参数/AEAD/稳定来源身份、对象图、修订/回执一致性，独立备份凭据与私密凭据双重用途审查；仅合成验证，真实备份输出仍默认关闭待隐私门。包必须是**新独立加密私密格式**，不能塞HDMB普通备份，也不复用桌面v15或暴露私密包存在于普通备份列表。可令用户明确选独立加密归档文件；写入只在独立导出目的下向用户选定的位置原子发布；本地存储缺密钥/evidence不足保留失败现场且不自动清理。跨平台包/异构文件/旧版本拒读，恢复过程按随机新本地身份绑定并保存经授权的不可变原来源（不恢复 grant、write tickets、会话、信任、令牌或普通空间关联），完成仍锁定；恢复密钥证明后才可单独重新授权。不能把恢复中解密当成重新解锁。恢复私密旧记录不得被普通恢复器自动发现。独立格式/体积/跨版本/真实私密归档须独立审批、native恢复验证先于开放真实记录。
- [ ] 单笔“作废/恢复”是历史修订，非物理删除；用户明确选择不可逆彻底删除时，先展示仅私密作用范围和已有独立归档不受影响，独立凭据+目的票+二次确认，撤销现有全部授权及私密衍生对象，原子标记/后续受控清理只针对已证明归属的本域。整域删除应验证独立密钥/包装器销毁或不可访问、所有本域原件/草稿/回执/暂存的清理及重启对账，不动普通/他人/其他私密域；失权/失败时清晰保留残件与重试，不能伪成功。存储介质擦除及已复制外部归档不可保证；不宣称绝对物理不可恢复。严审升级、旧版拒写、普通备份与新设备重新授权。
- [ ] 完整T02/T03/T06/T08加隐私回放，用户独立签核真实启用。否则全06f仅合成候选、真实入口关闭。

## 3. 可复跑验收矩阵（拟实施，每条皆未完成）

| 编号 | 拒绝/正控、必须核对副作用 | 归属 |
|---|---|---|
| S01 | 默认 APK/DEX/manifest 无候选代码/可达业务入口/新权限；独立候选构建互斥、包名/数据目录/签名分隔。普通4页及普通DB v6不变 | 1A、4 |
| S02 | 当前普通PIN/密码、另私密域密码、家庭/设备绑定、代录、其他槽和 UI伪造owner均拒；正确私密凭据的合成正控仅当前本机域。身份不明不得热启用 | 1A |
| S03 | 单调300s/120s临界前一毫秒与等于时刻，时钟回拨、touch和写入不延长，错误payload/ticket单次消费 | 1A |
| S04 | A→B→A、旧线程/Activity/新同名空间、分屏接管、旋转/折展、失焦、HOME/锁屏/后台、进程终止重启；旧grant与回调不得访问或渲染，实际图层/语义树不泄露 | 1A/各阶段 |
| S05 | 拒不同owner、scope、revision/stamp、payload、用途、operation id、过期token；同操作同摘要独立确认后唯一回执，异摘要冲突；已授权提交先于撤销只保事实不交付，撤销在先零写 | 1A |
| S06 | 错密钥、换容器/成员/记录/修订/对象AAD、随机篡改、重复nonce风险、未知schema、超限、旧版拒写；零覆盖原密文 | 1A |
| S07 | 意图、密钥包装、SQLCipher开库、校验、发布前后分别故障/kill/restart，双击、并发、低储存和损坏；只补已证明归属的完整发布，半成品不列出/不误删 | 1A |
| S08 | 私密独立合成恢复往返：错误恢复secret/归档密码、错误目标、对象损坏/缺失/替换/不完整、磁盘满/取消/撤权/发布中断；无grant、普通数据、成员覆盖或激活旧绑定；恢复后锁住，原权限不可复用 | 1A、4 |
| S09 | 私密口令/恢复秘密轮换，错误证明拒绝，原密文完整；停用/启用不清记录、不隐式授权，私密模块和普通成员锁各自独立 | 1A、4 |
| S10 | 作废/恢复增修订；逐笔撤权与整域显式删除/重启中断，清理只限已证明归属，原件/衍生视图/旧票再读均拒；删除中故障不伪成功；外部独立归档不自动处理 | 4 |
| E01 | 对同一普通合成数据比较私密域未建/空/有记录/停用/损坏/删除过程，普通首页、搜索、日历、设置、普通报告、存储统计、普通导出/备份/恢复清单和解档内容等价，含文件集合、字段、条数、大小和错误响应；不含哨兵、id、存在/启用位或链接 | 1A、4 |
| E02 | 合成系统cloud/device-transfer/extraction及非导出检查；Android36.1/QPR2新跨平台通道实际审定（不能测则真实数据禁用）；普通明文文件/PDF/CSV/ZIP、R0/R3 outbound、统一来源与HC/M7 adapter、普通回执皆零私密读取和序列化，拒伪私密域DTO且不转码 | 1A、各阶段 |
| E03 | 前台遮罩后 Compose树/TalkBack、recents/task screenshot、锁屏/通知、缩略图、IME/autofill/clipboard、普通log/crash/breadcrumb/诊断/缓存、DB/WAL/SHM/暂存文件均无合成私密哨兵；应用权限/组件/网络/后台不变；只输出脱敏计数/测试名 | 1A、各阶段 |
| E04 | 断言正常体重、M5、M6普通、M7候选、普通周期、备份和恢复冻结功能行为无变；默认业务入口仍不访问私密，真实权限/许可不足 remains unavailable | 1A、4 |
| B01 | 全schema字段与双语标签覆盖、29指标，拒未知字段/section/错枚举/重复key，16KiB精确边界与UTF-8/Unicode计数、空字符串/NUL/前后空白、严格日期/HH:mm（含2月29/跨日/DST/系统日期变更） | 1 |
| B02 | section1次数有界、时长缺失/显式0、四态，匿名标签长度、不同section字段不能串，敏感项均可保持未录；来源不伪造 | 1 |
| B03 | 真实本机私密事务create/edit/void/restore、revision不可变、错section、错owner、双提交、stale写，原历史与回执不改；锁定后重新显式授权 | 1 |
| B04 | 六种筛查状态、testedOn区间与不测逻辑、未来followUp允许；检测/随访/实际服药三对象独立，无普通提醒/药箱动作/诊断 | 2 |
| B05 | PNG限量与实际解码、非本地未知URI、错类型/超尺寸/解压、原件同记录绑定；撤权/丢焦/取消/迟到上传无新增记录或普通文件 | 2 |
| B06 | 原件脱钩/作废/换成员/错ID/stamp及旧引用拒；独立编辑确认和恢复完整；检测计划不上普通日历/WorkManager | 2 |
| B07 | schema29项精度/来源组/单位；标准/自定义、profile非测量分支；`12.300`及0保留、错指数/负值/组/来源/单位拒 | 3 |
| B08 | 普通经期/家庭/桌面/SDK/药品实际记录从未读取或链接；私密数据不会被推入06c1或普通趋势；只保明确同域关联 | 3 |
| B09 | 7/30/90/365日，活动count及0时长、缺失状态、未知保护分母、不同section不混算、检测日与发生日、作废排除、样本数和无样本“—”，算法不输出临床结论 | 4 |
| B10 | 选中摘要1–100有效id、重复/未知/作废/不同owner/stale stamp/无新独立证明拒；只返回日期+用户摘要，失权后截图/视图/内部缓存无内容；无普通摘要/分享 | 4 |

**实际门槛说明**：04839a3尚无Android普通归档/私密归档产品实现，只有HDMB合成fixture；E01/E02在06f1A应先证明未接通接口/无数据访问，随普通归档或私密归档落地后必须实际编解码与回读复证，不能把测试fixture代替产品归档。未验证的系统/消费端渠道继续关闭。

**测试方法**：优先冻结纯Kotlin合成向量→独立SDK36编译→实际候选 Debug instrumented app & test APK，记录源码树/app/test SHA256/签名/权限/组件/DEX与 native ABI，API36 x86_64 4KB、真实16KB（getconf=16384、禁兼容、ELF/ZIP对齐、实际读回APK）、合成隔离密钥/账号，全部正常系统凭据而非绕过；arm64 真机只在用户另授权后开展独立测试，真实健康记录与桌面资料不参与。没有真实设备证据不能标为生产完成。执行命令随实际新模块及测试路径冻结，不使用未创建的Gradle任务宣称通过；以后示例候选名 `-Pm6PrivateLab=true`，必须先明示互斥并核对真实构建属性和task，再执行strict lock/verification。无新CI安排，待单独批准的全量构建和发布窗口。

**可复用已存在测试名称**：
- `p1/core/src/private_space/sexual_health.rs::encrypted_round_trip_is_bound_to_record_and_revision`、`payload_boundary_and_unicode_fields`、`module_schema_and_original_precision`、`states_round_trip_without_inference`、`reject_invalid_dates_implicit_results_and_extra_identity`、`pending_test_with_future_follow_up_keeps_explicit_zero`，提取合成规则，不携带生产数据。
- `safety_grants_tests.rs::b2_independent_revision_and_locked_restore` 对独立凭据、替换请求、重放、撤销/停用；**改为独立私密备份而非桌面普通备份**。 `p1/web/tests/b2.test.mjs` 三组统计/日期/双语字段覆盖。与上述R0普通合成回归分开，不向普通契约添加B2条目。
- Android `LeaseTest.kt::{staleAndReplay,promptTimeoutAndClockRollback,activeLocalCommitOrdersAgainstRevocation,commitAndRevokeAreOrdered}`、原 `RecoveryTest.kt`、`TransactionTest.kt`、`StorageTest.kt`、`WindowTest.kt` 和 `HdmbTest.kt::exactFixtureAndDamage` 是故障/密文/锁定和恢复模式参考，HDMB普通fixture不携带私密记录。现有测试通过不证明新模块。

## 4. 开工顺序、结项判定和早报

| 阶段 | 前置 | 交接条件 |
|---|---|---|
| 06f1A | 原生owner身份、独立凭据/密钥/恢复容器、私密候选隔离设计复核 | S01–S09及E01–E04适用项实证；独立恢复/删除模型安全、真实入口关闭；不能在门前先写业务和开UI |
| 06f1B | 1A通过 | 私密记录1–3合成等价，S/E全回归 |
| 06f2 | 1B | 检测筛查/用药预防和私密随访4+6合成等价，附件单独能力可关闭不算完成 |
| 06f3 | 1A/1B权限与账本稳定 | 避孕生育、生殖档案5+9合成等价，普通经期和数据来源无交叉 |
| 06f4 | 1–3各域验收 | 趋势与隐私授权7+8、独立恢复/删除、安全通道排除回归。具体功能完成≠全量真实发布；独立候选门禁、真实设备/SDK/恢复和安全评审先行 |

06f 是移动 M6 专项独立支线，可与普通M6/M8的其他本机功能并行规划。底座权限、密钥、恢复证据未通过前不打开任何实际私密数据入口，业务没有已完成项。M8普通档案及常规同步/备份永久保持私密排除（任何未来改动都需用户独立明确授权、专项协议及安全复验）。不应把桌面支持或昨天M6合成结项当作九项手机功能完成。

**本次交付证据**：实际冻结树源码静态读取与范围规划，静态核对29个details字段、29个指标、九标签及其双语键齐备，确认普通Room v6和300/120s桌面常量，Android树路径未见06f模块；本计划覆盖10项安全、4项数据排除、10项业务测试组（均是待执行，不是运行结果）；未创建生产代码、DDL、IPC、真实数据、设备访问、APK、原生验机/远端CI，无main合并、Windows或Codex操作。所列验收是未来必要门禁，不是已跑通过。
