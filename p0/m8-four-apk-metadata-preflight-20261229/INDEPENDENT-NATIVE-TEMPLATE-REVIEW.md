# M8-08a/T08-A native template 独立源码审查（未编译、未批准）

2026-12-29。仅独立文档。审查 ed00fc5b15b7d2cb6ab4a688404ec2ac9426fa1a（父 c828fb2ad0174e8ae9bfa579e6726da944fb806a），M8PositiveUpgradeFixtureTest.kt.in Git blob fb50ee39f7b7413511fceb593419f83aa736d2c9。模板尚未批准/冻结/编译；native方法0、真实四APK构建/签名/升级0。原 dry-run MISSING_NOT_FROZEN 与原验收规则保持不变。本次仅授权私库源码只读，对照实际冻结 old 2d732ca3e932f6676a501e0c8a59658ba9d59e62 和 new cae76e58754a0efd96514ecf2ce5a293b0126c17；未运行Kotlin、Gradle、签名、设备、CI，未访问用户库、密钥、真实凭据或档案。

## 1. 结论和接口审查

- 实际旧、新 app/build.gradle 都是 versionCode=3（Git blob 7bdabca678f08a72de658618bc20e55dbd690274 / e1d2fd5cf794fdad53813adb948369a6dc84e172），而模板 observeNew() gate(4L)。必须有另经审查、独立 staged new versionCode=4 变体、精确源/构件/签名证据；原冻结源直接构建无法满足版本门。不得用版本字段自报或测试改门。
- 对照两端 MemberStore.kt（888100777d6d69043a6d46ec9314e821e8df10d6 / 1c0ea3c39afc4936c39d74df6c9d27e81664540c）、同blob WeightRepository.kt e1ce405c87c337f0e5b9d3ca371433077e08b80f、HomeRepository.kt ca98ccc4a78a3037a38e842823270bfcf97be7b5、WeightOutbox.kt 7c69d0f0ca2a90e8c1d1f7f1ee6416d62bdfc152、DailyWeight.kt 与 HomeCards.kt 两端实际数据类及source分支；当前调用参数/DTO形状未见确定的直接Kotlin类型错误；旧默认卡weight、新opt-in测量默认仍weight且保留原layout，现有合成草稿/提交顺序按源码可对齐。不是编译成功，Gradle androidTest internal friend-path、SDK36 Java readNBytes、Kotlin/Room生成代码、SQLCipher helper与Context实际运行仍未验。
- 当前父17锁/track中的source subset不能覆盖全部真实依赖，建议未来抬升为独立审查的完整冻结：MemberDatabase.java b1a47cc490323cf831f3d0a0392a7e277c5a5aee；**补锁** WeightTables.java 9be84035674a28efc5df8301eb678bfe752f006d、HomeTables.java 37cf6ae9fe69571078d296fa7b72c1ea49577861（当前17不含二者）；OutboxTables.java f745d44e19f538e6985377bc90eb3495ee89243d，两端四份DAO/DB blob均相同，Room schema v6。锁定实际 Gradle sourceSets、生成Room schema/DAO、app/test manifest、依赖与真正原生构件/DEX方法来源，不能只校查模板字符串。
- 父静态40项是sentinel：文字可以存在于注释、不可达分支或不被调用的helper；forbidden regex可能漏替代名称或间接操作，顺序检查不等于控制流。仅能作回归护栏，必须独立source审查、真实编译、真实DEX/构件与方法验收，不能表示安全性、授权、安装升级真实性。

## 2. 合成根、全局Keystore与真实资格门（P0）

MemberStore.open 179–263 / attach 270–294（new行号）：root取context.noBackupFilesDir，legacy通过getDatabasePath校验，使用绝对attempt路径与canonical约束；Room.databaseBuilder传同一context，PreservingHelper以config.context/config.name打开SQLCipher；这与模板ContextWrapper覆盖 applicationContext/noBackupFilesDir/getDatabasePath的方向相容，但实际 Room/SQLCipher传递、路径别名及文件访问必须原生核实。ContextWrapper并非OS沙箱，其余策略/文件接口不天然隔离；不得创建/读取真实app根、共享首选项、真实DB，也不扫描全局别名。任何未知路径或额外布局拒绝。

- **关键：** 原生 Keystore alias 为 hd.m1.wrap.<slot>.<UUID>，由包/UID作用域持有，完全不由ContextWrapper或文件根进行隔离。创建会产生包级真实Keystore对象。因此仅许全新独占合成guest/合成app安装（从未普通使用、无历史账号、无真实本机资料），两条track复用这一条实验安装身份；旧/新真实同签名升级验证与普通数据隔离。不能用普通真机/日用app/常用已存成员作为fixture。不要枚举或删除全局alias、修改权限、用反射或导出密钥。
- 原MemberStore.newKey.setUserAuthenticationParameters(30,AUTH_DEVICE_CREDENTIAL) 和 GCM unwrap 真实执行，不更改30秒窗口。模板 secure = isDeviceSecure && !isDeviceLocked 只是合法设备锁状态，**不是近期认证、MemberGate或当前成员许可证明**。真实OS credential操作和窗口必须独立实测；seed的A/B及reopen各自unwrap会在30秒外失败，保持失败并按合成真实cred门重新安排阶段，不注入PIN、不keepalive、不伪造credential。
- MemberGate生产逻辑还具 owner/epoch/foreground/nativeForeground/authority.active、interactive和真正DEVICE_CREDENTIAL回调与提交许可等门。直接MemberStore及live={secure}只测store persistence，不证明真实该授权、撤销或用户权限；后续MemberGate另需真实受权路径测试，不能把测试人工合成grant变成发送许可。
- 模板fixture/root与marker的canonical及symlink约束有意义；但 createNewFile 后 FileOutputStream 是分开的操作，witnessFile检查和后续打开亦有TOCTOU。仅建议在审查的新合成测试里采用独占/no-follow的原子打开、descriptor身份核查、限制存在/长度、file及目录fsync、精确固定路径清单，确保从真实系统noBackup基底仅建立全新测试子根、拒绝链接和未知数据；不得在本机真实用户路径做验证。实际Room/helper可能有其他路径行为，需新隔离原生验，非静态保证。
- 模板本地检查app签名/版本、targetUID、guest名与三READ权限deny；不自动证明test APK签名、真实安装构件哈希、Health权限定义存在、guest从未真实使用、16K noncompat及无其他实例。后续现场须独立证明四真实同签APK/版本/package/source/DEX/signature、两页独占API36 r07 guest、实际平台权限与compat状态，记录独立前后host证据。此阶段没有真实构件或设备操作。

## 3. run id/host witness不提供认证

M8RunId由外部输入，32个hex非零仅形状约束；随机nonce、包UID/firstInstallTime/签名指纹、旧哈希保留和新端复核提高同实验完整性，但不证明真实升级路径/主机或合法用户身份，亦无法单凭相符排除snapshot restore/清除/重建或伪造同源日志。必须由独立获批host在old native实际执行后保留真实日志、唯一old witness hash、attempt和guest boot/serial、构件/安装记录，禁止回填模板期望值；实际同一app update而非卸载/重装/clear/snapshot/备份恢复。新端仅复核原host保存的hash、同slot/space、实际same-signed版本4结果；任一差异保留失败。仅记录合成hash，不记录真实PIN/key或全记录。

## 4. open(false)不是只读；恢复效果与原始保全独立

实际两端 attach 在SQLCipher/Room writableDatabase触发打开（PreservingHelper保全原文件但不承诺只读）；members.verify(id,false)，若非创建即 database.outbox().recover(id)，open还允许补写未完成的published marker。因此模板 observeSlot 252–255 即使无写业务调用也不是物理/语义纯read，不能把“observe”解释为严格无副作用。OutboxTables.Access.recover原SQL是：

    UPDATE weight_outbox SET state='UNKNOWN', task=''
    WHERE spaceId=:space AND (state='IN_FLIGHT' OR task!='')

这属于现有恢复行为，不应弱化。现有seed先 claim 后 finish(...null,503,"")，在关闭前已经是UNKNOWN，未真正覆盖IN_FLIGHT任务恢复；originalTransfers还将IN_FLIGHT/非空task投影为UNKNOWN，且最多101条头、隐藏原body/raw task/seq/retry等，无法证明原态及恢复执行成功。不得要求物理加密DB文件全SHA相等；区分不可变原业务字段与允许恢复差分。

建议在另受审实际native合成子门，用原生claim生成已持久IN_FLIGHT（独立固定fixture，不调用finish），关闭/重开前分别捕获raw in-flight row及marker，重开后仅该预期record state→UNKNOWN/task→empty；原record/revision、sequence、digest、body bytes长度/摘要、pending、成员、绑定、源身份及其它业务字段必须不变。原样本原COMMITTED仍成交且body=NULL，已UNKNOWN仍UNKNOWN且body有原值，不能重发或再确认；若需测试published修复单列，不混业务字段；不能调用真实授权或补写生产状态。保留recover前后原态数与合成期望的差分，明确scope与恢复门不同。

## 5. 最小受审原生只读witness设计（新test-only app overlay需独立批准）

当前DTO witness仅覆盖按日筛选的rows/history、当前草稿、Home公开投影、原transfer header及receipt字段的确定性拼接。缺 raw operationId/digest/sourceInstance/schemaVersion、record.pending/currentRevision、原committed Home receipt、未决body、完整schema/space、隐藏/孤儿/其他记录与原transfer row的task/seq/retry。未提供原ReceiptKey独立原始字节的“完整编码”；仅比较合成序列化的可见字段。不得把同显示结果视为raw保全。

现有OpenMember私有MemberDatabase不可直接由test源访问，公开DTO不暴露内部字段；不能反射、导出key、复制/解密DB、直接写库或将generic SQL API暴露为生产接口。建议另建审查的**仅合成测试app编译overlay**，在原OpenMember已经真实认证并打开的私有DB句柄中提供局部fixed audit method；无路径/keys/任意查询参数，限定唯一合成root/已审批slot+space及fixture计数，普通app/release不包含该代码/方法，绝不改变产品授权。它只允许固定参数绑定的只读DAO/完整性查询，在同一个已打开的合成scope读事务中采集，不修改DB/调用outbox claim/query/finish或Weight/Home写入、授权、状态机；预后验访问边界。非空scope不依赖 verifyEmptyScope 拒绝规则。新app overlay将改变app源/DEX/构件，须独立批准、精确old/new source append清单与四个实物APK同签名/真实安装升级试验；禁止混为原生产release或已获拍板。若不批准，则保持隐藏字段未证，不能宣称T08-A/M8正式完成。

建议fixed native读取矩阵（现有DAO+必要bounded合成audit-only查询，非通用入口）：

|对象|限定字段/约束|
|---|---|
|Member/weight record|Members.read/count单一同space；全部合成记录精确总量，Record recordId/spaceId/currentRevision/pending；DAO原history按链校验、revision/operation原行、Draft全部存储字段|
|weight revision 原行|revisionId/recordId/spaceId/parentRevision/operationId/digest/schemaVersion/source/sourceInstance/savedAt/action/reason/value/unit/scale/day/time/zone/offsetMinutes/instantMinute；不从DTO重建缺失digest，不重算替换原值；固定合成rows数量/关系与已知ID|
|Home原行|committed/draft原Header layoutVersion/spaceId/revision/expectedRevision/draftId/operationId，全部Item lane/cardId/position/density/visible/pinned；原Receipt operationId/spaceId/digest/revision，用seed捕获的真实committed operation查唯一原回执；其他额外行拒绝|
|Outbox原行|全部同空间原Batch固定记录数，两种已知状态与另独立recover子门；batchId/slot/slotId/binding/generation/scopeStart/End/once/scopeDigest/anchor/recordId/revisionId/sequence/digest/state/task/paused/retryBoot/retryUntil；body为NULL或原始精确长度+内部SHA256，不返回bytes、不复制/重传payload；用固定原body形状与预期receipt标识断言，分离恢复允许差分|
|数据库/布局|真实SQLCipher cipher_version、cipher兼容的integrity check/foreign_key_check实际结果（仅原生合成权限范围内；先确认支持且结果确切），Room v6 schema/table/index allowlist与完整总量、无孤儿或其他space；未知/多余/不支持不宣称通过|

将每slot、每行/字段按固定域标签、类型、NULL明确区分、长度前缀与确定性排序规范生成non-secret合成摘要、计数及原态/许可恢复差分；私有原body仅本机计算hash，用后清理测试临时数组，不向host导出原数据或释放真实密钥。只读probe本身不能掩盖open的recover；测试必须分别验证正常重开、预期恢复、负控错space/不合成root/额外记录/未知schema、内容/receipt/body变化、撤权/锁门及错误日志；不实际向用户库或真实账户实施负控。原普通授权和私密隔离仍是独立必要门。

结论：保留当前draft及99/99 host旧+新静态证据，但 native0、未批准冻结/构件、真实系统credential、raw保全、实际四APK合法升级、MemberGate/授权和完整T08普通档案恢复皆未验。任何改动另行评审、仅合成、独立候选；原dry-run gate保持，不能以纯审查宣布完成。
