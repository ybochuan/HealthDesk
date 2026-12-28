# B 路 F0 · 普通域时间 / CAS / 容量兼容合同（纯测试候选）

2026-12-29。承接总纲 dbf92bee6eb8e7eea8519c3637f696a08f2797d6 和同步深化方案 234b591b08c1f432fedb05e515007f8604f6b848；本目录仅独立合成测试和可复现证据，**不是 OD1 envelope（统一协议由D路负责）**，不是新业务账本/生产接口。无真实数据、设备、Windows、网络、CI、main变更。实际跨端仍关闭。

## 实测源与工具锁

- Desktop main 3a028883af3fdcb542fd90e47a155d7b21e8b132；M567 PR20冻结 b34ecaff306678acbdfecf8f33edacfe5873b059；本次相关源逐blob锁不需要等待PR合并或访问本机。既有B1 e8da02175d68f60ad0bfb0d294e84a9565656230 与C1 23c81c8cc1f55dd4ac6e2cc6a07d7ff1465f35c6 回归程序逐字节复制入本候选测试资料，原分支未动。完整32项来源/锁见 source-lock.tsv。
- Rust 官方发行清单 stable 2026-12-24 SHA校验，rustc 1.101.0/cargo1.101.0。官方 rustc/cargo/std xz SHA分别 e4b015cbd2cc8abd44ab79e97f813e9f6053069ef1cb3093829d2f25e1a6baed / 3e345d27736d3fd84da125f6d9023c493bceaa3a8a6d5007cb3988a28fbca20e / 6114df92459b012144a6cdefd7779549344a115cb145d55541a51cba7719b3b4；项目 Cargo.lock blob 91277cf601e0b3e3492157a310604b8ac5ce92fc；47 closure公开crate逐SHA、生成probe Cargo.lock中39个 registry identities/checksum都与真实project lock一致。使用项目相同 chrono 0.4.46（std,clock）/serde1.0.230 derive，离线 --locked 编译。
- extract.py 先核真实源blob（未修改），逐行保留 sleep.rs::Moment.minute、medication.rs::Medication.check及validate、episode.rs::Episode.check、alerts.rs::Alerts.validate、lifestyle.rs::Reading.validate 和这些真实结构、lib.rs实际 Result/is_id、实际 error_codes.rs；仅外层构造合成调用参数/导出布尔/错误码，无Vault、SQLite、外部权限、系统通知或DB调用。不是整个 Windows native Cargo workspace，更不是已验R3 ingress。
- JDK21.0.13 执行 Kotlin2.0.21目标JVM17；10个jar SHA全部来自并复核 b34e verification-metadata.xml blob 1411e81e…（kotlin-lock.tsv）；真实原CareTasks/CareJournal/CareReminders/FollowWorkspace/LeaseArbiter编译。Node24.24直接import原 medication.ts/lifestyle.ts；实际 PapaParse5.7.2与 npm package-lock SHA512匹配，不重写TS算法。

## 真实函数结果（不得外推为已支持同步）

| 真执行范围 | 结果 |
|---|---|
| Rust冻结纯源码 | **53/53**：15个绝对时间向量分别跑原Medication.check和Episode.check（30）；原Life Reading.validate17；原Medication.validate两个CAS；原Alerts.validate 四个100/101总定义含不同停用数量边界。原生输出 SHA256 c99bfef9cbab5833ad553e16c423c685aedbba416d90dacc6d5944be587f53b4 |
| Kotlin冻结模型 | **21/21**：实际MedicationFact.checked/CareMoment15时刻，CareJournal/CareBook两个版本预期，实际CareJournal+ReminderRules四组计划数/活跃行计数（101亦能保存）。完整 oracle（含下方新wall-local17结果）SHA256 ec1d47319f0cc17ae49eb4e099c03709dfdabe54aaf683efe18d193c34232006 |
| 真TS | 15/15原始用药投影（即使原生check拒的值也照样保持，**不是准入验收**）；真实 lifestyle.valid 17/17；真实 split/精确decimal+null trend 3/3（C4展示证据） |
| 兼容纯候选 | 真实 oracle 输出作为合成模拟的本机验证结果，Rust/Kotlin F0均 **79/79**（30方向、17 wall字段、17壁钟证据门、9 native CAS选择、6容量决策）；cmp逐字节一致，SHA256 6d5cd15827ebff2451ac40c9ee4d6087a68664ec5cec929053bc8d9a34bf7cd1 |
| 既有回归 | 真实Care旧JUnit20/20；B1 Kotlin17/17、TS9/9（共享输出原SHA cf1f8f0ebe461ebefccc7da881a3911e04fc513e8ff18a4e97428bf12f009ef7）；C1 Kotlin26/26、TS14/14（共享输出原SHA 2b65add69aa7ee1ee45613c304c927f8209f5582e3ca03f791a603cf69a67f48）。这些是原回归而非新增产品验收 |

### 新候选 RED→GREEN

先冻结 time.tsv15、wall.tsv17、map.tsv9、quota.tsv6，targetCAS/容量/admission全部固定DENIED与wallValid=false（red/*）。实际两端基线 oracle 不受stub影响（除明确新wall候选输出）。Rust/Kotlin F0固定stub各79断言37失败，预测的有效或待审被错误拒，未授权案例仍拒；Rust exit101、Kotlin exit1。原始RED日志在 evidence/，初次stderr SHA256为69e5dd7bafdc6a249bcfb34ecbfa3c3bfd142dafa380fd812823642119e3d080 / 13ae1b6f6b3344ae56c94ee65d2e959f05f9c5e497449f3aff1c6a0d4e645efe（Rust重跑panic PID可能不同，断言数/失败与合法错误不变）。然后实现最小纯函数compatibility.rs/Compatibility.kt，不改实际oracle及项目代码，双方79/79且字节相同。保留原绝对时间比较、wall字段raw、候选拒/待核/日期边界、选择目标CAS和容量状态；输出只含虚构测试文本。

## 关键真实差异和规则（F0 P0 gate）

1. 绝对时间：手机CareMoment zone=null的事实实际合法，桌面原Moment/minute明确拒；反过来桌面接受非IANA zone label、真实IANA错offset（与原UTC算术一致）、DST gap不存在局部时间，而手机拒。真实两端DST折回两个时点能保留各offset和UTC。wrongUtc/subminute/invalid date/hour24/超offset双方实际拒；'.000Z'原UTC文本保留。**源合法但目标不兼容→在已完整原生scope核查的前提下只留原raw待核；源非法或scope不可检查→DENIED不保留正文；双方实际验证且known zone才ELIGIBLE（纯候选而非入账）**。绝不填当前区/假zone/猜offset。未知zone但真正UTC+offset可校验范围时才可评估待审。本测试scope布尔仅固定合成已检查条件，未来需要native独立权威，不接收wire或UI的自报。
2. 06c4 C4壁钟：桌面Reading是原date,time,value,note并按墙钟cutoff审；不带offset/zone/UTC。新Kotlin纯wallValid与真实Rust/TS17样本吻合：ASCII日期/词法、未知/零、quantity 12整数+6小数、duration分钟≤1440、跨午夜结束与cutoff、先于截止、不合法日期；WALL_LOCAL只保留day/minute/value，**不构造UTC**。若授权范围只能绝对核验而壁钟不能证明范围，即使字段合法也拒。真实lifestyle.ts分片及原小数/null投影复核；**只完成C4字段规则候选**，没有template/store/修改/undo/权限/日历原生接入，更不是C4交付。原note等字段上限后续继续真实对照。
3. CAS实证：Desktop Medication.validate在同一用药创建后插另一记录、正确原记录version=1接受、journal=2拒；Android CareBook在相同两业务事件后per-record=1拒、全journal=2并该record parent正确接受。同一来源已批准revision与目标本地当前head需分开保留；targetCas合成函数基于目标native current seq/per-record revision+parent（并检已审状态/来源v）取CAS，不把sourceNativeVersion当expected；源版、目标head变化、缺/异parent或未知target等明确待审/拒，原sourceVersion仍是历史证据。此函数只输出决策提示，**不能让UI替原生构造CAS/授权**；尚无真实mapping ledger、并发/入账、OD1 schema。
4. 容量真实差异：Desktop Alerts.validate 限100总定义（含停用），100均合法、101即使只有一个活跃也拒；手机 CareJournal 接受四组100/101定义（真实ReminderRules行数按enabled），不以1024账本或16MiB替代共同限制。纯planCapacity以总定义数+显式新增不重复定义数计算，100可审、101待审（输出原count/目标count，无截断、禁用、删除或重排），已超限不偷偷收缩；负数或算术溢出拒。实际定义身份/去重、并发容量验证、原生保障、冲突审阅待后续。没有改老规则或调度、没有自动服药/药柜/通知。

## 复跑（无网络，精确源）

在三个只读来源工作树（Desktop main、Android冻结candidate、含本目录及原B1/C1回归复制的候选根）运行，路径绝对/相对均可。工具/依赖需预先提供并校验（prepare-locked-vendor.py 可在**单独空工具目录**按本目录 rust-locked-deps.tsv 准备官方crate vendor，用户许可才下载；check.sh本身完全离线）：

    M6_RUST_BIN=/path/to/verified-rust/bin \
    M6_KOTLIN_DEPS=/path/to/verified-jars \
    M6_RUST_VENDOR=/path/to/verified-vendor \
    M6_PAPA_TGZ=/path/to/verified-papaparse-5.7.2.tgz \
    bash docs/quality/m6-f0-contract/check.sh /path/to/desktop /path/to/android /path/to/candidate

最终用三个精确源副本完整 check.sh **实跑退出0**，全部32源锁、47/39 Rust依赖、10 JVM jar、1 npm通过；重复RED stderr本轮Rust hash f818e243494546e85350e18acd38191f954ee27ee0d8d331fcb4f91f86465631（PID区别，仍37预期失败）/Kotlin原hash一致，GREEN三组原输出hash和旧回归全部一致；最终整次stdout/stderr SHA256 bfd414cb347c1cd12c85107960fb6274fb04e45d1dc514225e35298aeddf7c15 / ab31fd5318ac65e76ba3df3bb0ebf0ac9fbab268a8f2d9c53e8379414eedcfb0（含临时运行位置，重跑不要求总日志字节一致，仅规范投影固定）。

check.sh只在独占临时目录生成Rust oracle、裁切明确纯函数并编译、验证真实源码32锁/依赖manifest签摘要、先实际stub RED后GREEN、重跑既有回归，测试后只删除自身临时目录。未改任何app source、Gradle或Cargo依赖、项目schema、默认路由、联网/发送/柜/通知。 
- 尚未验：实际 Rust SDK/Vault/SQLite/SQLCipher事务与nativeMemberGate、目标源身份证明/真实作用域、OD1版本协商/完整协议第三方D线、跨端同步/原子回执/双写、生产UI/备份和设备。本工作只收口F0兼容性风险与C4薄字段测试；所有实际业务OD1发送仍关闭。真实目标必须按总纲F1/F2及正式源码/真实原生权限门禁后另批接线。
