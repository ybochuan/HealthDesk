# HealthDesk P5 · M8 进入门槛与只读预验收矩阵（2026-12-28 夜间）

## 决策

**可以进入 M8-预验收（限定所选范围、先合成离线包）；不具备宣布 M8 正式通过、全量功能开放或生产发行的条件。** 主规范第09节定义 M8 为「分批交付 ← 所选范围」：M2 可做合成离线内测，M4 为首个联网候选；08a–08e 要求 T01–T11 适用项实际证据、未开放清单、版本对照、撤回与恢复演练。今日可先做版本/签名/权限/ABI/合同和证据账本冻结；真实升级、非空恢复、实体设备、真实 LAN/HC/BLE 等未通过不得强行放行，也不要求为预验收开启真实数据。

依据：80098c9371e8cc95da138b5524d90f2cf74ca9e0 的 docs/P5-Android客户端与桌面同步技术规范.md §09–10（50任务，08a-e，T01–T11）；docs/P5-Android16原生底座深化与验收.md A16-G12 与原生16KB门禁；实际仓库源、冻结二进制和原专项记录。只读核对，不执行 Gradle/Cargo/正式构建、安装、ADB/AVD或真实手机；不改主线、日用和原证据。

## 一、最近验收可复用证据（按实际构件分开，不累计同一用例）

|阶段|已有真实/合成证据|不能外推的缺口|
|---|---|---|
| M0/M1/M2 | M0 原合同/授权矩阵；v11 M1/M2 联合旧产品 app SHA64dad40cb23558e5e851c83b630ff3d64de167f8444179ddf6186de5279460bc，4KB、16KB禁兼容完整21/21各一轮；体重记录、合成窗口编辑四类各20/20，15分钟实际空闲/双语/字号、A/B/A；M1 合成空HDMB和发布/断点恢复。这份旧APK实际签名/哈希仍匹配历史文档。 | 不代表80098c9原生/实体ARM64/硬件Keystore；M1/M2真实非空HDMB未支持、实体折展/TalkBack/低空间/断电/跨厂商恢复未验。 |
| M3 | Windows桌面接收/对账、来源授权、原子回执、成员及家庭换身份恢复、旧版本拒写的合成证据。 | Android非空备份、实际断电、生产接收与真机同步未过；须锁定新版Windows源码产物。 |
| M4 | 历史6beaa5d 的 API36 AVD+Windows loopback mTLS一笔体重/双槽真实本机实验；已提交200丢包恢复、同原绑定/代次/批号Renew→Lookup、重启回执不重发；旧普通APK 8d5a55…仍可核。 | 没有正式QR/真实两台独立Android16手机+Windows私网、实体折叠、WiFi/蜂窝实际切换/休眠、在途撤权及持续/正式身份的完整T03–T07；M4合成不等于生产联网候选已获准。 |
| M5 | cf7d6b1 组合的16KB原生19/19（SQLCipher5、Android JSON9、lease/fence5）；fa9a375 是原冻结 b7f4226 的独立4KB U1：正常公开UI授权、首次seed前writer位列1、initial+delta原mode=all 1/1，真实合成步数界面1234、双方公共UI撤权。80098c9 M5HC修复后新构件实际 D8/strict app+test 65/65/新版aapt/签名。 | U1不是新组合/80098 SDK实际复验；旧冷缺口2 RED留存；两日来源不完整仍review而非有效步数。新组合真实SDK16KB、另一全新冷机/真实厂商/实体设备/生产授权、R0送达和完整失权待验。 |
| M6 | 6fc317e旧候选、cf7d6b1 16KB原生17/17（前台RED保留）；6b5837d 是 b1eda4f app + 6219fac同签diagnostic test，443/443 compile-class条目相同；4KB新合成前台1/1、32/32阶段、4次明确保存、原原因/新增/延期/忽略恢复/历史、无直接完成入口。 | 新4KB证据不回填旧组合RED、不等于新16KB前台或全域M6完成；06c–06f其他领域、真实提醒/照片/OEM后台/实体锁屏仍独立验证，未交付域仅本机或关闭。 |
| M7 | fbbf9dd旧4KB/16KB原生4+UI5合成；cf7d6b1组合16KB实际4/4＋5/5，原APK精确签名回读。b1eda4f新撤销测试JVM7/7（4+3）与新M7 app/test构建/权限；detached API36 c09f31f有原类型编译和合成规则，未接APK。 | 真 GATT/BLE 实际配件、标准体脂秤型号/固件、Android16 OEM与授权、跨端重复和双桌面07b/F1/F2、07c体重双向、07d逐域同步待验。真实SDK36.0硬围栏 UNAVAILABLE_NO_ATTEMPT_BOUND_LINK_PROOF；禁止用设备广播或猜测代替本连接证据、不得开启真实BLE。 |

分代编译：cf7d6b1（证据7d64fda）实际7正18负配置+125 JVM、四隔离debug；b1eda4f五路（ordinary/M4/M5 synthetic/M6/M7）实际strict app/test+权限；其M5HC D8 RED已保留。80098c9 只实际修复并复编M5HC，非全路新SHA重验。实际证据目录：
- M5组合原生 strict-evidence/m5-combo-native/m5-combo-native-evidence.json SHA256 72f2238c68f4d6c854a99425f61f85a89e0e3bccf3fe4372fc5d559080adcef3；
- U1 result SHA d71e01d76f3336853f93834bc51cc17f4813e77a70f14a2bff4fd492d1588983（fa9a375专项记录，原冻结b7f4226）；
- M6诊断 result SHA 91b11c7e886d11fa3016d3d4512c3a555fbff1e4766d6efe978b3083b7b5ba51（6b5837da，另分test-only源6219fac）；
- M7组合16KB sealed SHA f08d48493ee850fe5ba45e226dda5fa673dccd7f0e10e7eb78892045db005f32；
- 三源码汇总 SHA 97d3bc9f45c0950af58611d019596bc3526142dd77d6f5a2ce40308e3e0c8e9e。

## 二、08a–08e 逐项状态

|任务|本次已证|门槛缺口|今晚可以做（不启动设备）|
|---|---|---|---|
| 08a 安卓签名、升级、数据保留 | 本次实读现存9个app，apksigner + aapt SDK36/版本/权限全 exit0，历史及当前SHA均匹配且读取前后不变；全部仅Debug。官方zipalign -c -P16 4 全9/9，两ABI各3原生SO，共54/54 PT_LOAD≥16384且未压缩ZIP偏移16K对齐。allowBackup=false、cleartext=false、backup/dataExtractionRules引用均读回。 | 没有任何同包同签/合法签名继承、严格递增versionCode、冻结前后两件的有效升级对；80098c9普通APK尚无；无正式release/AAB/生产签名、arm64实体16KB。非空HDMB/升级恢复是硬门槛。 | 冻结候选范围/签名身份、版本升级对方案、合成A/B数据库哨兵清单、非破坏回退与丢密钥保全策略、原位升级负控方案。禁止用卸载重装/跨候选APK覆盖冒充升级。 |
| 08b Windows同一源码产物复测 | M3、M4历史真实桌面合成实验；D6/main现有更新与Windows实测为相应版本的独立证据。共享m3.json在80098/b1eda/main相同blob 1caa333675bee44106eca6df18c139752120af94。 | Android分支80098/b1eda p1 tree f63235934387131747ffb08f130eec8428677338，main f0fdf66 p1 tree d56bd47d27ea2434999a2f82e6b98cdddec0b577（18文件+1614/-764），同合同≠同Windows产物；未冻结双端当前候选构件，也未复验真实物理私网。 | 编制双端源码/构件/合同版本对照表；核对Windows旧版、默认/候选能力、Release证据、回退路径，待授权在新独立Windows组合候选进行构建与复测。 |
| 08c 隐私、可访问性、性能、回退演练 | 已有原生门控、模式互斥、实际APK最小权限、飞行模式、真实系统认证和隔离负控。M1/M2旧模拟折展及2.0字号等历史证据，Android系统备份静态禁用；真实M6/M7锁/切人等部分前台验收。 | 真实ARM64 Keystore与跨厂商、实体双折/IME/TalkBack人工听辨、物理锁屏/后台/休眠、日志/崩溃/系统自动迁移隐私、低空间/断电/非空数据保全；T09固定中档实体Release，万记录、至少30轮、P95冷启2s/保存300ms/趋势500ms及耗电均须实测。 | 拟隐私/受支持能力表、手工无障碍脚本与固定实体性能基准计划，明确合成与实机；建立恢复与撤权恢复矩阵。没有实测不评分。 |
| 08d 形成实测清单 | 已有分源码证据，今天实际 Python P5 plan50任务 + R0 oracle 10投影/26反例/18 raw+5wire/7序列30尝试 exit0；存在来源/签名/实测页/构件台账。 | 当前80098全模式及最新同源原生/真机与Windows双端并未全部复测。各阶段还有未交付域或真实授权硬围栏；不能把已通过合成断言加总为整个T01–T11或产品评分。 | 将每个行绑定精确source/tree/包、设备及签名/页、通过/未过/阻塞、复现实例和回退。把M2合成离线、M4联网候选、M5/M6/M7实验独立列出。 |
| 08e SBOM/第三方许可 | Gradle lock/verification metadata、源NOTICE/第三方清单及实际Native清点；已核Room2.6.1、SQLCipher4.9.0、AndroidX HC1.1.0等源版本；M1历史对JNA/lazysodium原生依赖许可作初审且仅debug。 | 最终同一发行构件的全量直接/传递SBOM、坐标/版本/摘要/原始许可NOTICE/原生链接方式、Windows Rust/web/Android/AAB实际清单与许可合规签核未完成，暂无同源正式release构件。 | 预先冻结成分/许可字段与目录映射、来源和限制；不能用仓库许可证代替第三方许可。正式SBOM在发行构件冻结后生成，真实签名/AAB/生产许可另行通过。 |

### 08a 防止假升级：实际版本/签名核验表

|实际构件|package|versionCode / versionName|APK SHA256|证书 SHA256|
|---|---|---|---|---|
|M1/M2 joint历史|org.healthdesk.preview|3 / 0.3-m2|64dad40cb23558e5e851c83b630ff3d64de167f8444179ddf6186de5279460bc|ad5d4f1f3acf297880c0220452eae17bae95f2fb022b1ca4021263c66a685572|
|M4 6beaa5d历史普通|org.healthdesk.preview|3 / 0.3-m2|8d5a55d1d87c15953e69428228cbfced00825a8f8aacf916a855228265d289dd|16ea2d945cc4c19b84363270d7e2665f1b220549c25cd85d51016fe2a6427bd8|
|cf7d6b1普通|org.healthdesk.preview|3 / 0.3-m2|895c54f57338a3161dd13749db49b7766774458c5e006e33bdda4b3cedd7b220|3c3ce3400f30997fcc02668903d5ba987cb1da885208bf9a25213bbe38017290|
|b1eda4f普通|org.healthdesk.preview|3 / 0.3-m2|232f97232ce841eec43df16eb5c2c2454d3da16ebb1cdc95ced9099b58a50c6c|8f9d8842fee1675a1e8cc3e942e4c388350c657b89932e3887e1ba3aa2abee31|
|80098c9普通|源码仍org.healthdesk.preview|3 / 0.3-m2（源配置）|APK不存在|无|
|80098c9 M5HC|org.healthdesk.preview.m5hc|3 / 0.3-m2|d128501bff0147a80500376b527226eb6e982f065a957ef1c5c78e4720b467d2|a2a51d18862db655ce8b1013b81631d1ac0d30267871af5368c1b95589887ba9|

b1eda4f M4/M5 synthetic/M6/M7均不同 applicationId 后缀，代码3、版本名0.3-m2、共其独立debug signer。不具备已安装ordinary的合法覆盖升级关系。同名历史件也不能凭版本3/不同证书直接升版。M8后续先确认需要升级的精确发行轨道和合法签名身份，冻结按同package同证书或可验证合法签名沿袭、versionCode严格递增的旧/新构件；只在专用合成档案进行数据不丢/不串/不复活授权的升级、错签名/错schema负向与回退。不得以卸载、重新建空库、降级覆盖已迁移库或真实用户档案来补证据。Debug与发行签名/轨道分开，发布权限须另获明确许可。

**数据库保全硬条件：** 当前80098之Room v6、SQLCipher4.9.0；显式1→2→3→4→5→6 migration链、noBackupFilesDir。MemberStore.verifyEmptyScope() 对任何非空 weight/home/outbox或未知表 fail-closed restore.schemaUnsupported；HDMB.kt、LocalTransfer/Snapshot位于debug-only，明确空对象预览。系统backup=false、cloud/device-transfer rules 排除9域仅说明默认不自动备份，不是非空业务恢复能力。必须先形成受支持非空加密档案/业务域的保全和恢复路径，含合成A/B隔离、草稿/修订/睡眠/活动/来源/墓碑、原批未知送达、旧schema和错误密钥；其后独立演练升级中断、重开旧历史与当前身份绑定、restore不继承旧授权。真实数据启用前T08须实际通过；恢复仅新合法身份/精确原批规则，禁止恢复后自动重发或与旧账本重复。

## 三、T01–T11 母门禁简表

|T|当前证据|尚缺/裁决|
|---|---|---|
|T01 合同|80098 同树 Python oracle新跑通过，cf7d6b组合46共享contract等历史。|Rust、Kotlin同新冻结端对全vector读回一致，完整双端定向新SHA复验；部分。|
|T02 业务一致|M2体重、M4旧双端、M5旧合成、M6测量/睡眠/活动及照护专项。|逐阶段真实样本及跨端来源/重复、未交付域；不可整项标绿。|
|T03 身份权限|本人/代录、锁定、撤权、M7合成独占及token7 JVM；M5 U1真实公开合成权限流程。|真实设备丢失、换机、跨账户、重装及撤权/非空恢复；部分。|
|T04 传输|旧 M4 AVD×Windows回环TLS、错证/过期/旧窗等。|真实授权两手机私网/正式信任/在途撤权；未正式。|
|T05 原子性|旧M3/M4回执与200丢包原绑定、M5 SDK账本及M6事务合成。|完整当前新构件双端百次重放/断电、一次许可、真实未知送达；部分。|
|T06 生命周期|模拟真实系统凭据、后台/重锁/idle15，M6最新4KB诊断、M7旧组合16KB UI。|最新同源及物理锁屏/后台/休眠、跨端晚到结果；部分。|
|T07 屏幕|旧M2实际模拟普通、书本折叠、flip、resize各20轮；双语深浅、字号。|实体不同机型、物理外屏、完整实际确认/预测返回/IME及人工视审；部分。|
|T08 存储|Room迁移v6、加密原生和空HDMB、错密/截断拒绝历史证据；本次静态备份禁止。|非空HDMB/真实版本迁移、原签名升级对、跨厂商新机/低空间/断电/失钥/卸载恢复。**真实数据及正式发行的硬阻断。**|
|T09 性能|无本轮固定实体release正式实测。|T09全部；不能把模拟器/桌面耗时算达标。|
|T10 发布|分代debug严格构建、签名、权限；D6桌面实证独立。|双端同候选release, Android AAB/正式签名、Windows全域、两独立手机真实网与发布签核。|
|T11 首页配置|M2合成注册13、实际体重卡、空集合和恢复/配置旧验收。|其他已交付真实业务卡拖动、TalkBack/实际折展并发及最新版本。|

## 四、本次实跑的只读证据

- 源码身份：cf7d6b1/7d64fda、b1eda4f、80098c9独立工作树；fa9a375、6b5837d专项证据准确对象读取。
- 80098 原树 p0/verify_p5_plan.py exit0（50项）。
- 80098 原树 p0/verify_mobile_contract.py：默认Python缺jsonschema首轮失败，复用已存在 r0-m0-deps（不联网安装）后exit0：IANA2026f、10投影、26反例、18 raw+5 wire、7序列/30尝试。Python oracle通过不等于同新SHA双端Rust/Kotlin全量T01。
- 实际只读签名/版本/ABI/权限备份检查脚本 verify_m8_packages.py、apk-preflight.json SHA256 d1003f3026eef6edb292def7ded9aa7ce1123f91d212e6ed928941cd2464530e（9实际 app verified，54/54 native ELF+ZIP16；80098普通APK MISSING）。没有启动/安装任何APK，也没有真实健康资料读取。

建议下一步：把今晚状态记录为 M8-S0（预验收与选包），**不是 M8正式验收通过**。优先完成非空数据保全、合法升级对和双端同候选源码冻结；旧实验/物理/GATT未开放表保持关闭。待完整合成发行候选冻结后，再独立按 T08→08a→08b→08c→08e→08d 的实际证据适用关系进行评定（功能授权和真实设备另行批准）。 
