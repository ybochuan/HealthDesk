# P5 C路 · X2/F0 06f1A 独立私密安全与恢复准入的合成验收合同（2026-12-29）

**范围：test-only F0，原生安全尚未通过。** 从正式合并M567后的产品源 `cae76e58754a0efd96514ecf2ce5a293b0126c17`（tree `dc84803c742e7cc7e3190a4a9eeb5de410a1087a`）静态核对和复用真实纯JVM授权原语，增加明确的独立私密scope、目的、撤权、固定时限、一次性票、模板恢复准入及既有X1兼容反例。**没有**真实用户、设备身份、凭据、密码、密钥、加密存储、SQL、原生Android PrivateGate/MemberGate接线、私密/普通数据读取、真实备份/恢复、删除、传输或同步。未注册产品sourceSet/manifest/schema/IPC/feature；无Windows、CI、Codex、main写入。

依据 [V2总纲dbf92be](https://github.com/ybochuan/HealthDesk/blob/dbf92bee6eb8e7eea8519c3637f696a08f2797d6/docs/P5-unified-delivery-blueprint-v2-20261229.md) 与 [06f方案7456061](https://github.com/ybochuan/HealthDesk/blob/7456061ab2e31614e299505aa6e5d7d45688c9d0/docs/P5-M6-06f-private-health-alignment-v2-20261229.md)。本包不外推M567全绿到新私密许可，也不取代T08普通归档无存在性实际验收。

## 1. 当前真实代码承接与限制

| 当前冻结实际文件 | Git blob |
|---|---|
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/LeaseArbiter.kt` | `3a45f8d272556f737d41c7eefbf66bf31cae28f4` |
| `mobile/android/app/src/main/kotlin/org/healthdesk/preview/MemberGate.kt` | `9d0b71bd8bbb5b74486df4b4368c09cd5464a96f` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/LeaseTest.kt` | `39cc37b2deec1ce53700ceac8dab7326404fec73` |
| `mobile/android/app/src/main/kotlin/org/healthdesk/preview/ExperimentRevocations.kt` | `51a725ec829bec07744e11afeb8c763dfc8d634a` |
| `mobile/android/app/src/main/kotlin/org/healthdesk/preview/MemberStore.kt` | `1c0ea3c39afc4936c39d74df6c9d27e81664540c` |
| `p1/core/src/private_space/b2_grants.rs` | `53790ae100f295d94a0b60bf25e8234205523c3f` |
| `p1/core/src/private_space/safety_grants.rs` | `a63b80ec8b0e6ce879898751a9ad865ff8d3544c` |
| `p1/core/src/private_space/access.rs` | `08c72c854aaca0217cae8c40fab8e8a24addc588` |
| `p1/core/src/private_space.rs` | `eb2715f1d7997b49d927b696cebeb4d017c6dfe1` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/CredentialWindow.kt` | `f528098325034b0b16c107248809e18f5ce8165d` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/CredentialWindowTest.kt` | `937657fe88ccc012b1a7517cb4758c7f43023745` |
| `mobile/android/app/src/m7NativeTest/kotlin/org/healthdesk/preview/ExperimentRevocationsTest.kt` | `9803cf00abf4dd5fea8d6e977fb2137bcfb5a9b2` |
| `p1/web/src/b2-schema.json` | `8b2d113767e6c98299a446d2665e3dfb71c7cd54` |

所有上述13源文件由 [source.sha256](source.sha256) 校验真实正文，不复制这些源文件到本测试候选。其实际职责：

- 原 `MemberGate.kt`（L20–46、87–125、217–270、317–390）拥有进程级普通真实授权owner、前台/焦点/设备屏幕、当前ticket/slot/epoch、worker及before/after delivery guard；`authorizedWrite`使用真实`LeaseArbiter.commit`。`MemberGate.experiment`只能使用现有当前普通成员权限；普通设备PIN/系统认证不证明现代私密主体或私密独立凭据，实际Slot.A不等于自然人本人。
- 真实 `LeaseArbiter.kt` 的Request对象身份、90秒普通prompt、900秒普通idle、锁内commit与revoke排序；`CredentialWindow.kt` 四个必要前台信号（observed/actual focus、topResumed、RESUMED），均在本次纯JVM实际编译。原`ExperimentRevocations.kt` 独占claim单token/销毁、清理期间拒接新owner、失败关闭，其**原测试**同样执行；它不是新的私人凭据来源，也不得冒充实际PrivateGate接线。
- 原 `MemberStore.kt` 为普通空间 noBackupFilesDir、`hd.m1.wrap`普通 AndroidKeyStore包装与Room/SQLCipher。未来PrivateGate只能复用真实普通生命周期/当前owner必要条件与短事务仲裁原则，**绝不能共享普通DB、目录清单、PIN、密钥/封装器或把OpenMember的通用实验接口变成私密读取权限。** 未能独立证明本人/代理区分、独立认证、真实容器身份、应用构件门禁时须关闭。
- 真实桌面 `private_space/access.rs` L12–13 固定读300s、确认120s；`safety_grants.rs::b2_prepare_write` L107–142独立凭据重验、book stamp、请求的严格绑定；`b2_grants.rs` 独立proof、守卫确认及二次授权摘要/启停。这里仅借鉴这些独立目的与时限。实际桌面B2的加密密钥/恢复密码、旧备份形式和 `b2_status.exists` 不迁到手机，不因桌面确有独立功能就认为手机有此权限。实际B2 Rust底层门在本轮静态审阅，未编真实Vault。
- X1兼容锁：真正独立test-only [e5c9b84严格候选](https://github.com/ybochuan/HealthDesk/blob/e5c9b84cc67211f8c6c1e693815c4787e9170580/docs/quality/p5-06f-x1-contract/Candidate.kt) blob `151c003d37cb594e2251429ab1e4103215ffbca5`，源码SHA256 2b0dc887b25eacfdedbb7fb7f6bfa4845b4b8efa1ffe79306a24286c68acd22d。**实际运行其validate**：合法合成B2内容被接纳、数值负零仍拒；内容接受并不能变成私密独立身份/凭据。不得因此接入真实数据或自动导入/读取旧桌面。

## 2. 可执行合同（仅合成模型）

`SafetyContract.kt` 全部位于本目录，普通App/Gradle未引用。GateFixture的open/proof/role/device signals是测试编造的对象/布尔值；`PRIVATE_FIXTURE_VERIFIED` 只是固定测试标签，不是实际密码校验、密钥授权或可部署鉴权函数。Event内容本身不能产生授权；角色 `SELF_PROVEN_IN_FIXTURE` 不是从slot推断。OwnerRef必须**完全同一对象**且对应实际LeaseArbiter.Request，不由相同可序列化字段、slot、显示名或epoch猜测。

| 建模范围 | 规定、测试点、与真实产品的界线 |
|---|---|
| 独立挑战/read grant | 当前parent真实纯arbiter活跃、正确模块/合成本人角色/精确owner、窗口和设备信号。挑战绑定purpose、generation、owner及精确object；一次消费，错凭据/旧挑战/伪owner不接纳。测试候选90s挑战截止为合成安全预算（不是断言桌面B2异步挑战存在或Android真实系统prompt已实现）。独立读300000ms自fixture proof成功单调时间起，`now>=deadline`拒；普通touch只续普通lease，不续私密读取。重新读授权清之前票据和grant。 |
| 二次证明/用途票 | 先活跃读grant，再独立purpose challenge+新fixture proof；不能用原读proof、普通设备证据、别私密模块或合法X1 payload代替。PurposeTicket与精确owner/generation、readGrant、purpose、operation、原opaque digest、expected fixture version、可选完整恢复计划绑定；120000ms且不超原读grant deadline。真实部署需用原book stamp/CAS、共享规范摘要及native凭据重验。本模型操作/digest纯人工标签、version仅内存metadata数值，不是实际持久版本或密码。 |
| 一次性和撤销 | 新有效挑战退休旧票，不让旧/伪object释放新owner；只有精确现票可消费，错误内容或目的失败也消费；过期/时钟回拨无续期。A/B/A同槽不同本机空间、角色/模块、进程更换、七项前台/设备信号、路由/姿态、私密撤销均使旧grant/票/response不可用；普通仍活时私密仍需新明确独立proof。 |
| 短提交与交付 | 仅`WRITE`目的进入真实纯 `LeaseArbiter.commit`；GateFixture monitor→arbiter有统一合成排序，重新检查私密grant/期限/CAS/owner，失败之前无内存metadata，合法先写后撤则保留合成操作计数、拒旧response（old receipt不能绑新grant，伪同字段receipt不接受）。`checkpoint`只为重入/并发测试、没有真实I/O，绝不应当作生产回调。没有真实SQLCipher、数据写入、durable receipt/ACK或实际的Android多线程权限证明。SUMMARY只验证exact目的消费布尔值，不读任何健康内容；ARCHIVE/DELETE/DISABLE/CHANGE_CREDENTIAL等枚举为拒错用途，不具有实际操作实现。 |
| 恢复准入模型 | 独立已授权合成target scope与目的RESTORE、完整预览绑定、明确不同source/target身份、同当前target、合成verified manifest且与ticket摘要匹配、格式正确、无旧grant/密钥、实际合成ledger确为空（不信fixture称空）、未过期。返回只含人工来源→新target的lineage决定，清理读和票，**零实际恢复、零文件/对象/记录/密钥、无真实读取或delete，无持久化证明，不返回实际native UI成功**。真实未来恢复需要独立已审归档格式/crypto/归属/新空目标/原始版本和故障回滚；不能因此模型接受fixture而自动创建/迁移任何原档。 |
| 普通隐私排除 | 这里不实现普通输出、诊断或T08。fixtureOperations只为本目录测试反例观察合成metadata副作用，不是任何产品API（严禁普通查询私密是否存在/计数）。真正普通档案必须按T08 OrdinaryOnly新版正向投影/旧Full及HealthOnly保留原合同，实际解包/字段/大小/manifest/UI无存在性仍未验。 |

## 3. 实际测试证据

**工具锁**：以正式product cae76e的真实 `mobile/android/gradle/verification-metadata.xml`（blob `437527ed19fadd5661ad0f4e363d32507d924443`）核Kotlin compiler embeddable 2.0.21等8项、Jackson 2.18.6三项、JUnit4.13.2/Hamcrest1.3，全部13 jar SHA256匹配；无生产依赖锁变化。Node版本无用于业务运行，JVM实际 OpenJDK21.0.13.1、Kotlin `-jvm-target 17`（不声称实际SDK36/Gradle Android/JDK17构建）。见 [deps.tsv](deps.tsv) 和 [deps.sha256](deps.sha256)。

- **原真实纯JVM回归13/13**：实际主线 `LeaseTest` 4、`CredentialWindowTest` 2、`ExperimentRevocationsTest` 7全部经 JUnit 4.13.2 运行。最后者虽位于实际m7NativeTest source目录，此处作为纯JVM原测试运行，并非真实Android instrumentation。无修改其原代码/用例。
- **初始RED**：先写36条合成安全/恢复断言，在独立私密模型no-op且真实ordinary arbiter存在的支架运行。JVM实际编译，36执行/34断言失败（两拒绝项正好成立），exit1。先于实现。原日志SHA256 `123fe43504f7c329f28ae94a36abd4f1a682020ffb75b5c850ab898197fd094d`。最小填充模型后36/36 GREEN，日志 `88b548b09de803078cac3c155ac504ec71348fbda75b9d94cbaddb00dfc8c6d4`。
- **补充三项真实负控**：实际模型已存在三守卫（ledger空、manifest摘要、receipt对象身份），先补反例，再独立scratch删这三行/条件，不改严格模型。39项下恰好3条真实断言失败（`recoveryRequiresActualSyntheticLedgerEmptyEvenIfFixtureClaimsEmpty`、`recoveryManifestDigestMustMatchApprovedIntentEvenIfAllOtherFieldsAgree`、`forgedMetadataReceiptWithAllSameFieldsCannotBeDelivered`），exit1；其它36保持通过。日志SHA256 `2fb44c1d52039bab49d149f0e69ce2113c44ce0bcc31b4203e3fcaf7bdef0cf6`。恢复严格model无改动，**最终新合成39/39 GREEN**、exit0，日志 `aa35e008ba13bce1f2cc4d5d2071f684afcb40b1675cea98ba34e9e2139a46a1`。
- 锁定脚本全新临时目录复跑三轨：原基线13/13每轨；最终39项no-op支架37断言失败，RED控制正常（实际candidate exit1），日志 `bb204bd3d6f0a9c975339278b9f86966c4abf9b2defc4d056c625d9e4aeec0f4`；三守卫删减恰3失败，日志 `068d87c0629c263fdc473c211e35c3d23964c5a9a028f99c6713106ff47cdd03`；严格39/39及原13/13 GREEN日志 `3a92b8eb753bc87716c8de446383107136a4d0a8c2492c5d06ac6d3b95594908`。13实际源码、13已锁jar、e5c9严格候选文件SHA核验全过。
- 新39方法涵盖owner/role/module、真实父原语但人工身份、X1语法非授权、固定时钟、二次proof、scope/目的/operation/digest/ticket/version、并发撤权/后交付、恢复准入/新空目标/不复活旧权；多个device信号/坏归档子反例属于各自测试方法，不另计总数。旧13纯原语回归不算39新合成，不把本轮合成计为真实T/M/H通过。

## 4. 精确复跑

```bash
# 从相同冻结main源码及本目录的独立合成checkout，提供11个旧Kotlin/JSON +2 JUnit jar；
# X1候选路径必须为e5c9b84同文件SHA（不需要任何实际应用/健康数据）。
bash docs/quality/p5-06f-x2-safety-contract/check.sh /path/to/13-locked-jars /path/to/frozen-X1-Candidate.kt --no-op-red
bash docs/quality/p5-06f-x2-safety-contract/check.sh /path/to/13-locked-jars /path/to/frozen-X1-Candidate.kt --guard-red
bash docs/quality/p5-06f-x2-safety-contract/check.sh /path/to/13-locked-jars /path/to/frozen-X1-Candidate.kt
```

所有真实源、第三方jar、X1 test-only源码逐SHA固定；只编真实纯原语、已有测试、独立合成代码。Runner不下载、不启动Android/Windows/任何业务程序，用临时目录。RED先观察真正断言失败（不是编译错误）后runner返回0作为预期控制；GREEN要求原13和新39真实JUnit成功。guard-negative脚本只在临时副本精确删三处守卫，不改strict model源。源码/依赖/案例变化即重审，重复测试用时不要求原日志SHA相同。

## 5. 仍缺的真实X2 / 06f1A 安全门

独立真实本机本人证据（不得信UI角色/slot和fixture标签）、私密凭据与随机独立数据密钥/安全恢复包装、试错限额与密码学方案、KeyStore/SQLCipher私密目录/全metadata加密和真实创建/recovery intent/原子发布、异常/丢钥/真实非空恢复/旧件拒写、实际同时撤权和新owner/Activity、私密前台遮蔽/无障碍/IME/折展/进程死、真实record/版本/源/原件/回执、普通页面/备份/同步/日志/诊断对私密**存在性**的不干预，均未验。模型布尔`verifiedFixture`、`targetIsEmpty`及opaque digest绝不能在真实实现当作认证或文件检查结果。

先经用户明确的独立私密安全实现范围许可、冻结实际native宿主、T08实际普通非空保全和同签兼容评审，设计真实独立容器与验证阶段后逐项真实合成装机验收；产品私密及跨端能力继续默认关闭，用户自己的任何健康数据、原文件、设备和密钥不参与本轮。旧Full/HealthOnly、普通经期、普通R0/OD1、其他私密模块不得被本包改造或赋予私密访问。
