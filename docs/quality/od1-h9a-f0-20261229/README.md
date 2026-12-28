# P5/H9-A F0 — OD1 普通交换逻辑键、组修订与确认状态：双语言纯合成候选

冻结依据：[总纲 V2 dbf92bee6eb8e7eea8519c3637f696a08f2797d6](https://github.com/ybochuan/HealthDesk/blob/dbf92bee6eb8e7eea8519c3637f696a08f2797d6/docs/P5-unified-delivery-blueprint-v2-20261229.md) §3.1–3.5、§6 D。桌面基线 3a028883af3fdcb542fd90e47a155d7b21e8b132；Android 合成源 b34ecaff306678acbdfecf8f33edacfe5873b059；统一来源 f86611719c006665aa76f2d3c4000604153ae2de；P1/P2 冻结候选 10150133290f2c69fe38ac3abed83a0539ee2b26。所有24个仓库输入的 refs/path/git blob 见 `source-map.tsv`，实际独立回读核验。主线、PR20、原R0/HDI/R3/R2、原P1/P2文件均不修改，不新增生产域/协议、IPC、DB、网络、权限和应用接线。

**这只是F0 test-only内存语义探索，绝非完整OD1规范、可接收codec、加密格式、原生事务或实际ACK。** "OD1"为总纲设计名称，所有 enum/token/fixture/模拟票据和结果名只为测试；不发布、不连接任何设备/真实用户/真实厂商，也不以模拟proof代表真签名或身份。纯代码均放在本 docs/quality 子目录，不进入任何宿主编译目标。没有为06f建立普通registry、来源、字段、归档、队列或私密存在性；私密语义不在此候选。

## 最小合同

| 对象 | 这次可执行约束 | 仍必须另行验证 |
|---|---|---|
| OriginKey | `subject + domain + tagged Source`；manual 原写者replica/native ID；provider 的 provider/region/issuer/instance/original ID；file 原字节证据标签+稳定 locator。转发通道不入key；不同主体/域/issuer/文件/locator不混。 | 原佐证来自真实授权本机源，不信任wire自报；HC裁剪、BLE、文件hash、原时间精度、收发端持久化身份映射和同源别名须H8实测。 |
| OperationKey | 可信opaque主体域+原作者replica+原op ID；没有digest；同一op绑定完整组成员集合、独立group版本/摘要、原fact revisions，跨批/跨代同op异组冲突。 | 每域真实schema版本/操作、组引用/父链在原生authority内核对。 |
| FactRevision | 稳定OriginKey+原rev ID；独立原raw及fact版本/证据标签、源native版本与原parent；组可同时含同一来源r1/r2及另一来源p1（三rev，两事实）。先按精确rev判重，再核最后head及parent；同ID异fact拒、同head不合法源版拒、缺父拒，不自动LWW。 | 现样例仅ADD/EDIT和可比较正整数源自然版本，真实ID-only tombstone、void/restore、同父分叉、人审、原始单位/时间、目标本机CAS与映射后续设计，不把原版本充当目标CAS。 |
| BatchIdentity | protocol+direction+经fixture验证目标/主体scope+binding/gen+source instance+batch id；不含digest、序列、schema/mapping或body。当前合成许可先于任何历史查询；已知key先比较冻结整对象，同key改digest/组/序列/摘要版本严格冲突。 | 被认证目标、本机MAC/签名/授权/加密、canonical JSON/CBOR与精确字节限制、receipt原字节、one/multi-group schema、scope lineage都未实现；没有任何真实发送。 |
| Raw/Fact/Group/BatchProof | 四种独立类型与版本，不能把不同层次的相同token当共享唯一键；raw/fact变化即使group/批标签未变，仍比较组成员完整对象。当前仅支持fixture版本1；原始payload/wire精确byte hash未计算。 | 正式规范按独立domain separator、精确header/payload字节、Unicode/整数/重复键/顺序、原始证据与受限projection分别计算摘要；摘要不是授权。 |
| 许可消费 | 合成Permit检查当前性、确切identity与完整已冻结batch，按目标/主体作用域+独立稳定partition保留/消费，binding/gen续代不能绕过。组中途失败不发布事实/头/回执/消费；新明确op+新许可可以继续。先授权才查旧键，错误权限不知道是否已有记录。 | 原真实scope、权限epoch、许可有效期、一次许可与同member库原子提交、撤权先后、账户库reservation与成员库相分离；此处只是内存模型，无持久性/并发/进程断电证明。 |
| 未知回执 | 已staged/模拟committed但源未核原凭据，旧op或旧rev即使换batch id/新op/新binding/gen，仍RECONCILE_ORIGINAL。仅合成当前读proof及原scope/binding/gen/精确batch证据可查原历史proof。历史回写不等于活许可或当前ACK；已确认旧op为重放不新建batch。 | 实际原frozen bytes、接收原子receipt、当前授权holder、original scope及restore lineage、已授权真实查询、回执防伪/丢失/恢复；严格保留UNKNOWN。 |
| 四水位边界 | 本测试仅目标stream（protocol/direction/scope/binding/gen/source）按序号：staged为已成功候选暂存连续水位；processed只连续明确终态(拒绝或提交)；committed精确成功序号集合，不把拒收算已应用。组未决、水位缺口保留。 | 源pull cursor独立于snapshot/delta/export watermark与目的端状态；HcLedger等原账本保持已有游标。F0没有源SDK、真实加密暂存/恢复或跨库commit。 |

当前fixture **每批恰一组**，组1–100事件，支持有限普通标签 OBSERVATION/SESSION（不是最终registry）。100/101完整组负控，101整体拒而非拆。固定方向上传（不是反向/双向）。实际2MiB字节门、payload schema与原时间证据、原授权窗口、projection、group size与原生容量取交集仍为H9-A后续正式合同。内存模型用copy-on-write模拟组发布，失败序号2验证零新增；不证明真实事务、传输、SQLCipher、恢复、原件或DDL。两个端在fixture内共享同样观测，源历史确认与受方本地状态分开；没有真实跨端通信。

## 与旧协议和已有仓储的承接

- Android `LeaseArbiter.kt`、`HcLedger.kt`、`ManualBatch.kt`、`WeightOutbox.kt` 已实读：原native授权/源账本/旧R0手录体重出站保留；不引入第二个正式outbox或从已确认摘要造完整body。
- Rust `ingest_contract/r0_shared.rs` / `ingest_ledger.rs` / `r3_delivery.rs` 实际存在旧schema=1、精确投影与原scope收据。原协议不会因新增样例名而接受OD1；实际冻原oracle五个文件原样回跑，另以其真正validator验证4类新结构负控。它不是对真实Rust原生接收入口的运行回归。
- P1、P2a、P2b Kotlin/Rust源与各Cargo.lock单独锁定，旧纯合同、复合证据与门限保留；未重新跑既有六类型全量套件，历史证据不重复计入本次分母。OD1只约束共同envelope及身份/组/确认；H8/A、B七域以后可引用共同概念及各自真实domain schema，不将本活动的fixture类型/伪摘要/伪票据作为正式domain DTO。

## TDD真实结果

| 阶段 | Kotlin2.0.21 | Rust1.101.0 | 同一向量 / stdout SHA256 |
|---|---:|---:|---|
| 初始空账本RED | 11/60；exit1 | 11/60；exit101 | a3bbded43f101474b383bdd15114fba0bf18dfcd53f168c6631ea0857b30685f |
| 首轮真实纯模型 | 60/60；exit0 | 60/60；exit0 | fa0243c65a66ff3e7f82732599b6900330a15b3271716e355b1e58b7423c89eb |
| 增补15条审查向量，保持首轮实现 | 70/75；exit1 | 70/75；exit101 | 4e0e025a7a8862d1402e42c27a00f21c50c99c1962e3d0558e9243afe7feac6e |
| 再增4条与校正两例（显式先核原历史才测后续新op冲突/重放） | 70/79；exit1 | 70/79；exit101 | 86c324f0f1d5be306e89bc2e2f068877438b5328294b6156bfa04c2ef25ff87d |
| 最终两语言源、同一79向量 | 79/79；exit0 | 79/79；exit0 | ae1b1776845755c9f6640869f672dbda6b3332bbe25e0a01caf65c7a4d014418 |

后轮9条真实RED原因：授权票未核批准的冻结内容（三条），待审/原commit未确认状态可被新op及不同binding续代重复包装旧rev（四条），已知批key先检查新摘要版本导致异内容回为UNSUPPORTED而非严格BATCH_CONFLICT（两条）。修正后所有旧向量及新增向量均通过；两语言执行结果逐字节cmp一致，最终两个stderr空，不把两种runner视为158种不同业务case。保留原始失败stderr、每轮共享stdout、最终检查脚本原样输出，见 evidence/。最终一键复跑退出0，原样输出 SHA256 `1b17a5c0b5fe6231591a2c882eb1f6b29a00c1ffe523eabbd018cf6192a933ee`。首次60向量 SHA a847231e77a09a1194ecd180d84b889768903a1993432e01d21f7c511759b6b0；75向量 SHA f2aefff3af80c105be9acce78b34c315a8c6dbf940e60dabc1c455d31d96a8b1；最终79向量 SHA e12ba3915d5acc3a5b513f4c6a372695978ed06287c3bdf28a64aeef039b9ec8。

冻结R0原样PASS：IANA2026f、schema、10同存投影、26非法批、18 JSON+5 wire、7序列30 attempts，原输出 de4a3ec815fcc2cd4502c5452dd8235eb1df31084eb65bcad5a72cd5888b6f1a。四个额外真正旧oracle拒绝SCHEMA：version2、新protocol字段、blood_pressure、tombstone动作字段，4/4输出7b4b2c3e2ca131849168e3cedae737990c90b27b286f6be8bf843ffbc7ceff70。

## 独立复跑（不访问网络）

准备 `source-map.tsv` 所列冻结 Git blob，保留到某独立目录 `<commit>/<path>`。只通过已授权仓库取其本来内容。Kotlin10个JAR借P1实际sha256锁，Rust标准库无第三方crate；官方Rust1.101.0三组件archive和官方stable manifest固定SHA见 `rust-toolchain.sha256`，编译器commit 4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25、实际binary f7e796f38a878f4be6f05a8cea03f77e5eee535c0a0746589d6f93d1a534526b、Linux x86_64。依赖已锁来源官方Maven Central/Rust release CDN；没有把真实下载物或私有项目源码副本放入本分支。校验实际安装rustc及std/driver提取内容。实跑 JDK21.0.13.1，Java target17；Python3.12.16、jsonschema4.26.0、tzdata2026.6/2026f。脚本不安装依赖、不触CI、不编译HealthDesk App或UI，不接触实际DB或设备。

```sh
export FROZEN_ROOT=/path/to/approved/frozen-source-exports
export KOTLIN_DEPS=/path/to/verified-jars
# official Rust packages + extracted trees + prefix
export RUST_TOOLS=/path/to/verified-rust-toolchain
bash docs/quality/od1-h9a-f0-20261229/check.sh
```

查验脚本必须通过24条blob、10个JAR、Rust manifest三个 archive/已装组件、预期RED非零和固定分母、最终逐字节一致、原R0及4新增拒绝。不得仅取到GREEN跑结果而省略RED。当前目录完全是测试件，故不改现有构建定义，无需为此触发正式项目CI。历史纯fixture可复用但不得把这79例替代H9真实B01–B21或将它们累计当作原生验收。

## 下一阶段否决门

1. H9-A 下一批须冻结真实共同canonical bytes与摘要/身份/原字段/业务schema/version/permit的约束，并审查 A、B 实际native域合同。对完整多组、2MiB、时间、未知键、顺序、受限projection、签名和真实旧Rust decoder制定负控，完成前维持无可发送状态。
2. H9-B/C 必须等 A/B 实际原authority、E非空 ordinary-only/T08、host/marker/旧EXE拒写等门，原事实、head、map、operation-group、实际一次许可和真实receipt只能同目的端member库原子提交。验证真实失权先于/后于提交、读回证据、断电/重启/恢复/原scope/新owner映射，不能把内存copy或历史测试proof改叫ACK。
3. 任何native、设备、真实数据、网络、双向编辑、跨端私密和发布另按用户批准及完整证据开启。源/目标/授权/非空安全或真回执不明时保持现有功能和历史资料，停止正式接线。
