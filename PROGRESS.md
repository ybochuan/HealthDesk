# HealthDesk 项目进度

## 2026-12-29 04:06 · M5–M7 主线源码整合正式完成，八模式 hosted 静态门禁全绿（最终夜间快照）

**证据口径**：仅增加本时点真实主线/PR/Actions、独立构件回读结论。03:41及此前历史原文不改（PR21 run1 BOM红、PR20 run3夹具隔离红、D6/旧桌面CI与旧构件各自保留）。源合并与真实Debug静态化构件、历史真实AVD、全部手机功能/实体业务/发行分别记。没有操作用户已离线电脑/Windows/VM/手机、实际健康数据/厂商/真实BLE授权、生产数据收发或ACK、覆盖日用/构建正式发布。此次仅更新独立PROGRESS，不另启CI。

### PR20 最终真实主线、正式八模式及原门禁

- **[PR #20](https://github.com/ybochuan/HealthDesk/pull/20) 已 closed/merged=true**（2026-12-29 04:04:35 CST）。真实main、合并commit、该PR最终head均 `cae76e58754a0efd96514ecf2ce5a293b0126c17`，tree `dc84803c742e7cc7e3190a4a9eeb5de410a1087a`，base `2d732ca3e932f6676a501e0c8a59658ba9d59e62`（已合PR22可信策略），保留既有M1–M4/D6及PR21。此为用户授权的M5–M7现有源码切片合入；主线包含经审083906e的HC夹具隔离修与e30a4df/PR22可信策略，原历史/锁及四官方artifact校验不降。**不是所有M5/M6/M7手机功能已实现、实体实跑或正式发布。** 
- 真实 [run5 52369714173](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173) **11/11 全部 completed/success**：plan (161982452424，策略34/34)、contract (161982576360)、ordinary (161982576732)、M4 (161982576795)、M5 synthetic (161982576774)、M5 readiness arm64 (161982576831)、x86_64 (161982576851)、M5HC (161982576760)、M6 (161982576925)、M7 (161982577075)、aggregate (161992570776)。真实严格锁Gradle、API36 JDK17 Debug app/test APK/Lint、实际SDK(aapt/apksigner/zipalign)、对应static权限/DEX/ABI及可信聚合全过，结果 PASS_STATIC_BUILD_ONLY。原run3未通过原因、7/8旧结果、旧失败artifact仍见下方03:41，绝不回写旧run为绿/重跑冒充。旧桌面#32全绿及PR18真正Release红独立口径不变。
- contract真实manifest：shared JUnit46、M6Care20、M7lab59、M5时证5，以及detached M7 118+3（与旧部分有重叠，不加成统一成功总数），真实十八个互斥/非法配置拒绝、旧R0全套及其他当批配置/源检查按原manifest。不是所有原T01–T11或完整端间/真实SDK/权限已验。 

### 九个正式上传artifact身份与HC独立构件回读

GitHub实际9个artifact API metadata与原上传日志SHA匹配，以下为各ZIP, 缓存到期以后以精确SHA/原留证取回，不把ZIP/上传成功当实体运行：

|run5 artifact|ZIP SHA256|
|---|---|
|[ordinary 18080908745](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173/artifacts/18080908745)，37,100,409B|`e010d0e1fd28356ee8b1a1eeb8f3c87694d92e87ebb09820b0d2970f18789237`|
|[M4 18079924051](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173/artifacts/18079924051)，37,271,010B|`2d00f154673fca1fb4a2b4617cda07021879857b2b676e55038ec9988a0c9b52`|
|[M5 synthetic 18080637938](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173/artifacts/18080637938)，37,431,695B|`efa50a2e0ea862b965fb6100cf68abdbdf0f8f6391a75df6faa43200fd1a0a38`|
|[M5 readiness ARM64 18082307010](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173/artifacts/18082307010)，31,137,168B|`95c6539c487e6cd39b413ac6191c6391b4f414b61339b8d0e5089d3327476a65`|
|[M5 readiness x86_64 18082910859](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173/artifacts/18082910859)，31,744,560B|`0993a3fdfd5f076609a9076708dc2e24ac75b579fb867d72e214f81f1a34c161`|
|[M5HC 18082341843](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173/artifacts/18082341843)，42,661,823B|`989c26696e96ea5e77e95e5930720276b95fa4787a0b22c72fa6425b973f991e`|
|[M6 18082821766](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173/artifacts/18082821766)，37,931,332B|`4942a71563c7457d0bf2e7cbcc66a3ca1f91e9a218bc1c0d08902c26beaba13e`|
|[M7 18082841394](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173/artifacts/18082841394)，37,233,248B|`68f423a056b514d91a076c8a8f86ce0c2b21ed807fb178d0139be7431805b4a9`|
|[contract 18080688456](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173/artifacts/18080688456)，23,145B|`79ae14e9a06e7ee249c6efc1a24b6127a69ffed9b72bb3ce3e8d982922ebf1b5`|

独立验收负责人实际下载**HC与contract两ZIP**、逐原sha/CRC及40个命令日志SHA与manifest全匹配（其余7件以上为真实上传核对，非此独立下载核验）。实际同次HC app SHA `89bc28da4bdfdd02ebb2f652c7eb9e65e866fa417f27b8ec464a6f7977ae61e0`，test SHA `2aab13a0a37e3a7b845cfe087f15edae9fb2a93438f077c99b6ce1ba6dbf6463`，同一签名证书SHA `50a43c526eda34ef74334c04aa463cec8fee9745eca425f2161c4709a431f9e7`。独立真实DEX class_defs：app16,587类、fixture **0**；test2,633类、**14合成fixture+10原测试、共享类重复0**（class_defs非仅引用）。独立签名/内容digest、真实权限白名单、双ABI ELF 16KB及ZIP对齐都过，原HC隔离缺口在此精确新构件的静态证据闭环。独立结果JSON SHA `228df64858a245bf001b49fae8ac7520172ab8e8d1963699096a381aaaf9203e`，原log SHA `582e50c54d09b3fc36c1ac661d7677aafe266ca92fea38000ffe754453848820`；负责人独立留真实本次构件/检查证据，工具输出/静态独立回读不是官方工具替代、不是安装、4K/16K实际运行、实际Health Connect权限/数据访问/撤权或真实端间业务；其它模式不宣称已下载独立复验。

### 后续工作、晨报和硬门保持

- M1–M7现有冻结源码均已合入（M1–M4先PR19、现M5–M7 PR20），历史原M5双页冷SDK、M6/M7 16K合成实跑按其各自原冻结app/test/签名留存，**新 main 构件**尚须真正受影响4K/16K/真机、真实HC/MemberGate及SDK冷/撤权、原生SQLCipher账本、非空归档与恢复；真实M7 BLE attempt-bound证明未具备仍关闭。M4真实两独立手机/桌面LAN、07b–d业务、H8源权限及H9统一交换/真实回执/恢复、H10厂商、M6七普通域继续实际原生实施与验证；06f独立私密安全不进入普通。M8真正同包同签升级、T08新普通/非空保全与旧版拒写/恢复、T09/10等原门，独立Android更新/签名发行仍不冒作已完成。SD02 Windows/T01实际保全待验，PR18新桌面CI分离仍待真正Release验证；旧#32/Android hosted绿不替代。
- 六路F0最新证据见02:57、03:41及此前全量V2路线（dbf92bee/018bf65）与A(D3独立终复验423a164)、B D1a aaa089d/D0 5f62825、C e5c9b84、D ec10badc、E/F；仅合成源/规则/静态/纯模型，未批准真实F1/设备、无新增产品功能已开放；旧分母与各实际未验不重新累加。晨报须以当前源合并及其实际静态构件证据，明确已实现/已验/未实施/需用户配合。用户电脑离线，当前不启Windows/VM/手机、不构建或覆盖日用、不调用Codex、不发布，下一步按真实授权、真实宿主、非空及实体硬门顺序安排。

## 2026-12-29 03:41 · PR20真实隔离红灯、可信策略更新已合与新八模式门禁（增量快照）

**边界**：以下只记录此时点真实远端/main/PR/CI、已冻结源/类型与独立纯合同，02:57及全部此前历史保留（尤其初轮BOM红、M567 run3红）。不把源代码合并与合成、实体/正式产品验收混淆，桌面/采集/手机独立数据域及总纲V2不变。没有本次真实Windows/VM/手机/健康或私密数据、业务网络/厂商授权、生产同步/ACK、日用构建/发布。本次仅独立PROGRESS文档追加，不触发CI、不改main或PR。

### PR20 run3 实际七模式通过、HC DEX隔离红灯（原构件失败证据保全）

- [PR20 run3 52362588866](https://github.com/ybochuan/HealthDesk/actions/runs/52362588866) 固定旧head `2352bd011de9ce7bcd2713e4cd856ca9ee56db54`、base `f5d10138c05d48da6768c974a9eb23e71c717dda`、merge `ba2fc9f8d61d47d5219ab7b192baef59ff8b64f6`。本次独立读GitHub, 11个真实job已全部结论：plan 161958084208、contract 161958186991、ordinary 161958187254、M4 161958187211、M5 synthetic 161958187286、M5 readiness x86_64 161958187266、arm64 161958187324、M6 161958187217、M7 161958187253 success（7/8 modes）；M5HC 161958187314 failure，最终聚合 161968335497 正确failure，**整个旧run3仍为红，未合PR20**。7个静态构件成功不代表实体真机/Android 4K/16K运行或发布，也不能代替HC及真正八模式聚合。
- 真实M5HC build/lint曾过：锁定 `-Pm5Hc=true :app:assembleDebug :app:assembleDebugAndroidTest :app:lintDebug` 5m23s exit0（lint40警告、0 fatal/error），离线任务列表13s exit0（非第二次离线APK构建）；实际app DEX检查 `ValueError: unexpected candidate DEX marker: SyntheticHcProvider`，不是Gradle编译或测试APK失败。失败artifact [18078292870](https://github.com/ybochuan/HealthDesk/actions/runs/52362588866/artifacts/18078292870) 实际13,689B、CRC通过、SHA256 `767b80106f14082d94315e42266298883aa59d358a6fd1fbc73db9ad38b0a270`；保全原两Gradle日志/Lint XML/evidence.json（SHA `44a989dc89651b652e96af4d3bee1b8800370f063e5340f3147a26adadc2e401`），不含失败app/test APK或最终SHA/签名/DEX全清单；完整job日志SHA `a7af3bf16ecbaa6eb77e1b1192ef3bf4af3a5d206739491fc34193450314c7e2`，不拿新构件/旧AVD/七模式冒充该件。
- 静态真实根因：旧 `m5Lab/kotlin` 同时编入HC debug app，内含SyntheticHcProvider、具体合成authority/Feed/collector/Controller；历史b860/04839与run3七核心blob一致，旧APK verifier遗漏类边界，故是旧构件夹具源集隔离盲点。实际HC原UI/SDK管线仍经MemberGate/HcFactFence/真实sourceStore、合成Controller另有.m5/API36守卫、未找到HC UI调用链，**没有已观察真实越权、实际资料伪造或个人数据泄漏**。不得因合成夹具代码漏入而将正常数据读取或SDK整体判为恶意；也不能靠忽略DEX marker、删原测试、放宽权锁绕过红灯。

### 单独可信CI策略审查 PR22 已合（只政策，不是业务修复已验）

- [e30a4df 独立可信策略](https://github.com/ybochuan/HealthDesk/blob/e30a4df5c67b01c1dc663a7e7684810c718eee65/docs/quality/p5-android-ci-gates-20261229.md)：仅4个策略/构建/负控/文档路径，与M567产品分线。保持M14原14固定配置、M567其余18配置/依赖锁、四官方metadata checksum与原旧模式；M567只认精确新 Gradle fixture profile e1d2fd5…，拒旧漏夹具profile/未知。真正DEX标准class_defs核查，不把引用文字当定义；HC app禁止合成实现/authority/feed/collector/UI类、HC AndroidTest须定义14种fixture与10原业务/SDK测试类，允许对共享app模型引用而拒重复定义；其他模式原正负与权限门保持。静态策略先32/32、追加坏截断class table/跨DEX重复后真实34/34 exit0，日志SHA `8c24ff69b961591a7a60bbaebb5e9921bdf91adf8a4a9e887a47ba76f5c87951`。只合成结构/模拟工具输出，不冒称新实际Gradle或APK。
- [PR22](https://github.com/ybochuan/HealthDesk/pull/22) 正式head `2d732ca3e932f6676a501e0c8a59658ba9d59e62`、base f5d10138；真实closed/merged于2026-12-29 03:33:30 CST，当前main精确同2d732ca。独立 [run4 52368486007](https://github.com/ybochuan/HealthDesk/actions/runs/52368486007) actual **5/5**（plan161978227219、contract161978396287、ordinary161978396328、M4 161978396192、aggregate161981821622），真实新可信策略在旧M14两模式hosted严格Gradle/API36 SDK工具/Lint/APK静态/聚合通过。三实际上传artifact API ID/大小/digest与原上传证据一致如下；本轮不是已完成M567 HC新构件独立回读或运行，不把PR21 run2四件APK的读回结果重记到run4。

|run4实际上传artifact|SHA256|
|---|---|
|[ordinary18080792043](https://github.com/ybochuan/HealthDesk/actions/runs/52368486007/artifacts/18080792043)，37,031,885B|`22237626c860f43bda09f46774edf94a4f9b75def9eec6d44f000d64c00d2d04`|
|[M4 18080512356](https://github.com/ybochuan/HealthDesk/actions/runs/52368486007/artifacts/18080512356)，37,202,295B|`b4da8cedcd0aaf3cd45ed56e7ac539792e185fd539de9b585e53b2f9c43c89e3`|
|[contract18079468827](https://github.com/ybochuan/HealthDesk/actions/runs/52368486007/artifacts/18079468827)，4,597B|`b918d09d9e46812481b77269c46985d80e5aec2b4ff8f65daf4c1978f0aa4757`|

### M567 HC独立产品源隔离修，正式双父承接新八模式（未合main）

- [083906e 独立真实源修](https://github.com/ybochuan/HealthDesk/blob/083906ece376541d33401ea9cec38e2337ce4268/docs/quality/p5-m5hc-fixture-source-isolation-20261229.md)，父旧run3 head2352bd。5原m5Lab文件沿声明边界精确拆分，原文件可逐字重组；唯一共享新 `m5Fixture/kotlin` 由synthetic/readiness debug app和HC AndroidTest选取，不再进入真实HC app；Controller整文件原blob迁至m5Synthetic；Gradle只增两行source directory（原6672f82→新e1d2fd5cf794fdad53813adb948369a6dc84e172，反删两行原字节恢复）。保持共享事实DTO/状态、实际HC入口/SDK/原权限、HcLedger/Room/原测试、其他模式/互斥/Release围栏/ABI、全部Gradle版本和lock及四官方校验物。29相关真实M5源与历史head/merge逐blob检查、另38实际Kotlin扫引用；原23关键blob保持，五组拆迁与重组不修改合成事务body。产品 verifier保真aapt读取原5项只读权限和app/test明确身份、真实DEX class_defs隔离（合成clauses只进test，不删旧4合成/6 SDK tests，不许新增到普通/日用）。
- 实际已做：纯静态新来源4/4（旧源固定18失败subtest+1错误保留），mock APK verifier 7/7（原权限/包/真实绑定/类定义vs引用/缺测试等负控），新DEX parser还实际只读原PR21四既有APK class_defs 12499/2472与12599/2477（不是HC新APK）。15固定JVM/AndroidX公开类型、AOSP API36型件SHA匹配，实际Kotlin 19原JUnit+11旧合成authority/model =30/30，SQLite 5+12=17/17，真实shared+HC无夹具源对类型jar编译PASS；完整最终日志SHA `97e0a88aca18a4828910ea25ff42ac1aca7a0d871553b6c6d336c1beefd5e1f3`，保留旧shell缺measurementDecimal真RED及一次无结果断线。JVM/shell类型/纯内存SQLite非Android Room/SQLCipher/OS/SDK实体；A负责人独立交叉审查确认五原共享文件/夹具可逐字重构、真实HC/10原测试类/账本/权限未变，19项构建配置与新可信CI策略完全对应、app/test类定义围栏一致，静态源码未发现P0阻塞；这是负责人审查结论（仍无真新APK/真机证据），必须等hosted八模式，不能提前写作已过。
- **正式新PR20头已一次正常更新**：[cae76e5](https://github.com/ybochuan/HealthDesk/commit/cae76e58754a0efd96514ecf2ce5a293b0126c17) 双父保留083906e产品修以及可信策略2d，tree `dc84803c742e7cc7e3190a4a9eeb5de410a1087a`；整合负责人实际21相关文件回读、19项配置与锁核对，相对新可信base 213项产品变更完整保留、无额外变更；四核证官方artifact/原依赖锁、旧M567证据/全部原红灯原样承接。实际 [PR20](https://github.com/ybochuan/HealthDesk/pull/20) open/未合，head `cae76e58754a0efd96514ecf2ce5a293b0126c17`，base `2d732ca3e932f6676a501e0c8a59658ba9d59e62`，merge ref `70b004dd88d4910dd1a62caa2820b9616291bf88`。新 [run5 52369714173](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173) 元信息先queued，03:40实际jobs已plan161982452424、contract161982576360、ordinary161982576732、M5 synthetic161982576774、M4 161982576795 completed/success（3/8模式＋contract/plan）；HC161982576760、M5 readiness arm64 161982576831、x86_64 161982576851 in_progress；M6 161982576925、M7 161982577075 queued，聚合未出现。当前只是三模式和contract/plan已通过；新八模式/aggregate仍无最终全绿结论，run3红灯不能覆盖，当前未批准重复运行、减矩阵/跳过检查或提前合。
- 必须run5同一精确当前源八模式/真实contract/aggregate全绿并独立核artifact、模式、权限/签名/DEX真实定义/ABI后按用户批准决定M567源合并。真机/AVD新构件4K+16K运行、真实HC授权、3个真实SQLCipher ledger、跨端及T08非空、M7真实BLE、正式更新/发布另是既有门；保留已验历史构件，不重记新源。当前只有CI策略main变更，日用版不建。

### B普通七域F0病程与报告/原件增量（只纯合同，不虚报手机完成）

- **D1a病程/症状** [aaa089d](https://github.com/ybochuan/HealthDesk/blob/aaa089d9536dba0569074384da2a2eca330abb49/docs/quality/m6-d1a-contract/README.md)：16冻结真实源码blob（桌面f5相应源与3a相同、旧Android2352同b34五Care源/原锁核定）；真实Rust episode纯源切片92/92（56字段、20日历/ordinary导出阶段、15历史负例、1等瞬时排序观察），原TS31/31，Kotlin132/132（118新D1a候选+14原真实CareMoment重验；固定RED60失败），20共享投影same SHA `792fada92347dc9834b851661ed822c11a651c436e16f724ea1e7d61fedf4a69`。原父子各自版本/作废与恢复/父改范围和同成员关系、未知史隔离；source=visit是原自报标签，不等于真就诊/诊断。P0实际旧Rust可接零/负年份、zone=local/offset与IANA错位或DST gap、RFC3339空格与10位小数字符（如非零10位精度被chrono截到0）；手机真实CareMoment另拒，手机合法null zone不能直接投桌面。equal instant不同合法UTC字面在真实Rust排序3,2，TS瞬时+ID排序2,3；保原字节和不同事实，待真实域/授权窗口与排序明定，不造原UTC、不补IANA或临床结论。D1b真正就诊/报告/复查有效关系闭包只静态实读，未执行Vault/member交易、真实外链或原件。
- **D0报告/照片及原件锚点** [5f62825](https://github.com/ybochuan/HealthDesk/blob/5f62825f308294e601897238c7b5599d8932f79e/docs/quality/m6-d0-contract/README.md)：12冻结源blob，56官方crate闭包/47 Cargo实际lock registry。真实reports源切片173/173（122=61合成LabRow两入口、15元数据/结果阶段、29元数据含2旧native接受观察、7内存marker/digest/8MiB边界），实际TS29/29，Kotlin198/198（固定RED85失败），15共享原候选/决定/版本/趋势等阶段逐字节同SHA `f4bfd7629bc393595c3fab8b5d39975dc605ae1864ff775d672a1d941805c3c9`。未读/解析任何真实PDF/照片、未运行OCR/PDF.js或临床判定。实际Digest仅≤8MiB、PDF头和尾EOF再hash，合成marker接受**不证明完整PDF结构**；元数据不含原媒体类型/digest，真实原件须独立验证同成员原ID/hash/type/页数/页锚；照片不伪装PDF，转换另派生关系。真实原初次Decision非Revision、无operation字段（不能从index猜）；旧native初次非skip能改页/rect（候选保守拒，待真实证据），旧audit只验长度可含not-a-timestamp，需实际审计来源/顺序；旧候选日期0000可收但共同规范拒；skip/pending未确认且无native有效版本，UI数字不作真实rev。保原采样/指标/单位/数值/范围flag及原件/历史，不能改写或以今天补未知、自动诊断/创建假报告。真实手机媒体/同成员批准、原件绑定、Vault/SQLCipher、非空归档、初次决定原映射/回执与跨端全部待实施。

**当前并行收口与停止条件**：V2总纲、全部以往A–F独立F0源/合同证据及其分母保留，不为08/M8/H9或业务验收加总成百分比。A/D2/D3最终纯合同和观察原样、C X1真实Rust差分、B既有普通领域候选、E普通档案/F UI纯展示均停在F0/真实宿主与许可门前；当前优先真实run5和完整验收，D1b真实关系、T08非空/老格式拒写/SD02 Windows/T09真实构件/M8等各依原门槛。旧D6和PR18真正Release红及正式拆分待验保持，不借当前Android CI绿替代桌面。无新产品完成、私有数据、运行/日用/发布宣称。

## 2026-12-29 02:57 · Android独立CI首轮修复合主线、M567正式八模式门禁与 F0 第二/三批（增量快照）

**读取口径**：以下是本时点实际远端主线/Actions/独立纯候选证据。02:25及此前全部历史按原字节保留（历史排队、红灯不回填为绿）。用户已要求持续更新进度和晨报全量规划；桌面、手机、采集端独立程序/库，统一原事实、来源修订及受权同步契约不变。当前没有真实用户健康数据、设备/Windows/VM、业务网络、真实厂商授权/私密、生产schema/IPC/归档/同步/ACK、日用构建或发布；本条只更新独立PROGRESS分支、不改main/PR或触发CI。

### 主线、两轮 Android CI 与实际构件（已核精确身份）

- **PR #21 Android独立CI已合**：[PR21](https://github.com/ybochuan/HealthDesk/pull/21) 真实状态closed/merged（2026-12-29 02:52:51 CST），当前 main `f5d10138c05d48da6768c974a9eb23e71c717dda`；原main `3a02888` D6/M1–M4 已合事实不变。本次是独立Android GitHub Actions/锁核证工程，不是M5–M7业务或手机发布合入。桌面旧 [run #32 52343209279](https://github.com/ybochuan/HealthDesk/actions/runs/52343209279) 实查唯一 verify job 161891595859 全步骤 completed/success（旧Web/契约/浏览器、OCR/MSVC、编译隔离、默认Rust全回归与显式P4/Release check）；不挪作PR20 Android或PR18分层Release结果。旧[#30](https://github.com/ybochuan/HealthDesk/actions/runs/52310355969)真正Release红/独立1f2d874 oracle保持，仍须实际新Windows门。
- **PR21 第一轮失败独立保全**：[run 1 52358394651](https://github.com/ybochuan/HealthDesk/actions/runs/52358394651)，head e9aa4a1f2f1ed8055da0b842e6cc5e408bd75c2f/base 3a02888/merge f974bc60806e9c9006de378fd866c0087704353d。plan实际22/22成功，ordinary 161943822456、m4 161943822535、contract 161943822537 均在严格Gradle classpath依赖校验因同三件未登记BOM metadata失败，聚合161944283865正当failure，APK步骤未完成。原完整日志SHA及失败artifact按[核证v3 2da02e6](https://github.com/ybochuan/HealthDesk/blob/2da02e62edb4a41b78b4b4b723b82433cc55f0ae/docs/quality/p5-android-ci-gates-20261229.md)保留；不是编译/真机或AAPT2平台损坏，不能放宽依赖门。
- **精确依赖核证**：v2原Google同版 AAPT2 Linux classifier（AGP8.9.2/12782657，官方实物与sidecar SHA256 `ffb7b7d419c7341dd013f2f87bfb0148f8bff0a2a47c222f54935b3b8f233605`）不变；v3只增加实际请求的JUnit BOM 5.10.2.module `de23b114b3e4119a8fe6eb17bed5a3852816698bace67071579d6d927ebb080a`、5.9.2.module `ab137ba5a8e32c9b066bf9126a1c76dd5614b724ba5c0b02549772b5e9f4cf1f`、kotlinx-coroutines-bom1.6.4.pom `ab2614855fba66aa8a42514dbe3d5a884315ffe1ed63f5932e710a8006245ce1`，Maven Central官方原件/sidecar/坐标与原POM/约束逐项核实，无旧hash、版本或lock替换；M14原902→906 artifacts，M567原923→927，新v3静态审计23/23。仍严格依赖、可信base规则、未知不减模式，旧Windows-only/仅AAPT2-only metadata不能通过新profile；主线与M567合成树按精确策略进行。
- **PR21 第二轮实际全绿**：[run 2 52360423068](https://github.com/ybochuan/HealthDesk/actions/runs/52360423068)，真实5/5 jobs（plan 161950653791、contract 161950776091、ordinary 161950776542、M4 161950776286、aggregate 161953882111）completed/success；真正Linux hosted API36 JDK17 strict Gradle、锁定JVM/共享契约/配置、Debug app/test APK与lint、真实aapt/apksigner/zipalign及聚合独立门。此为 **M14两模式的PASS_STATIC_BUILD_ONLY**，不是实际Android设备运行、正式Release或M567八模式已通过。三个ZIP实际下载独立sha与GitHub artifact digest匹配、CRC通过：

|run2真实ZIP artifact及ID|GitHub SHA256|
|---|---|
|[ordinary 18077592268](https://github.com/ybochuan/HealthDesk/actions/runs/52360423068/artifacts/18077592268)，37,031,885B|`354bfd15e55ef45ed80d7754607f17c7e4843e999a8f347a873795551db5e3f4`|
|[contract 18077287283](https://github.com/ybochuan/HealthDesk/actions/runs/52360423068/artifacts/18077287283)，4,597B|`bb09a3a9e25b99f906ed7f2e318ad3232c0f5c43f69ac7e2484867f75eb36799`|
|[M4 18076723984](https://github.com/ybochuan/HealthDesk/actions/runs/52360423068/artifacts/18076723984)，37,202,295B|`0ce8d5493f8a8e3e5e17d86597bd3c3f24134edc63bbac837037c88e4d75cb42`|

|独立回核实际APK|精确SHA256|
|---|---|
|ordinary app|`edb8a010b60a7ebffcfdbc9f615108e1eed7631eca55f38004dc522a4656dafd`|
|ordinary test|`0a8c827a2e34e07af92c012decf6c981dca2e9bd96ffce50449cab5e4559711b`|
|M4 app|`a83806863a791365fc54f5ebc2a7f59aac35d5397fe7c6c1bdf6469df6f52115`|
|M4 test|`e440b5e094cbb10be054a9367a3e51820483377b0965471af9274e95029d52eb`|

独立验收人实际复核了四APK SHA、v2 RSA签名与内容digest、同mode app/test签名证书一致（ordinary 67b0c8ea…／M4 f6c935ec…各自独立）、manifest/权限、DEX、每个app双ABI共6 native ELF及16KB静态对齐；另真实CI工具aapt/apksigner/zipalign16K全过。独立解析不是替代官方工具或模拟器/实体实跑。结果JSON SHA `f2470b3fa991f0e7aa35979bb15e7e0641d764996e8746117658d1e6f8a1006f`，日志SHA `a9161c672581373a652511b321247051bc39a4f6d2e3a45b7506e813d149d306`，负责人留原证据，未另伪造私库证据报告、未安装运行、未Android/Windows真实升级、非空归档/签名发布。历史M5/M6/M7已冻结真AVD证据与现hosted debug artifact严格分别绑定，不互相代算。

### PR20 正式八模式 CI 已出现，正在实跑（非全绿、未合）

- [PR #20](https://github.com/ybochuan/HealthDesk/pull/20) 当前实际open/未merged；新精确head `2352bd011de9ce7bcd2713e4cd856ca9ee56db54`，base `f5d10138c05d48da6768c974a9eb23e71c717dda`，GitHub merge ref `ba2fc9f8d61d47d5219ab7b192baef59ff8b64f6`。候选仅承接PR21已核CI及四件缺失官方metadata、保M567业务和文档blob原样；原 b34 235/235纯证据仍属于原冻结验证，不称新hosted build已完成。
- 原路径过滤缺检查已由正式Android工作流解决；实际 [run 3 52362588866](https://github.com/ybochuan/HealthDesk/actions/runs/52362588866) 已出现且触发M567完整8模式。查询run列表此前仍queued，而最新真实jobs已有plan 161958084208 completed/success、contract 161958186991 in_progress、ordinary 161958187254/M4 161958187211/M5 synthetic 161958187286 in_progress；M6 161958187217、M7 161958187253、M5 readiness x86_64 161958187266、M5HC 161958187314、M5 readiness arm64 161958187324 queued，聚合尚未出现。此时仅plan已绿，其他无最终结论，不提前计10/11或8/8。每模式独立APK/Test/Lint真实静态门与失败证据；aggregate必须读实际全结果，PR20尚不能合、不手工绕过或复用run2。
- 下一步等唯一真实run3终态及精确当前base/head/merge一致，独立回核实际artifact/权限/签名/ABI/聚合后再决定是否按用户授权合并。强制真实M7/BLE硬关闭与M5/M6/普通Release围栏保留；新构件真实4K/16K页面/实体、非空T08、真实两端LAN/厂商及发布均独立门槛。

### D/A 统一事实/来源 F0 第二、三批（真实双语言纯测试，不提升H9生产状态）

- [D2 3cbcf9d](https://github.com/ybochuan/HealthDesk/blob/3cbcf9d85531f02920906bbeb8ad747687bfeaa4/docs/quality/od1-h9a-f0-20261229/canonical-f0/README.md)，固定27实际源码blob、10 Kotlin锁jar、SHA2实际10锁包/1可选archive。独立Python真实hashlib固定canonical字节，Kotlin/Rust先1/76→76/76、追加实际77/87 RED（10实败）→最终各87/87，完整实际UTF8字节+真实SHA-256输出cmp同 `cf966758287561d52fb62c7db6fff58933b67b00a3c17bd95656dd34b51f1497`，原始RED与原D1/R0回归保留。原native证据保留Long?及原client/原typed kind，超安全上限/无可靠版本留本机待核；稳定父链拓扑、组重排、原逻辑batch身份与独立digest、受限投影不见未许可原raw hash。只有限F0 framing/单组与合成证明，非实际wire/签名/原生事务/真实发送。
- [A独立D2交叉8e4e2dc](https://github.com/ybochuan/HealthDesk/blob/8e4e2dc3ae6e5170a58bddcfd06536f515122aec/docs/quality/p5-h8-od1-d2-review-20261229/README.md) 保原D2真实Kotlin87/87重编同字节，另9项“当前行为观察”实际stdout SHA `bd1a33edea798975c8ef199c7fbd79b8c7b99056b1e85f424741752b9f853b6e`，非验收通过分母：原raw不变但typed观察/单位/值变可能fact相同并组重放、旧合成proof跨space、空raw及非法P1 token、异常Unicode边界。真HC原metadata/SDK sidecar的lastModifiedTime/原offset/grams double bits与typed目前须真实原证据，不由A当前可见摘要造出；真实source owner/instance/region/epoch、源可比版本与H8权限/原原件仍后置。
- [D3 ec10badc](https://github.com/ybochuan/HealthDesk/blob/ec10badc3c3365364ad4903b13ca97304094f5a9/docs/quality/od1-h9a-f0-20261229/canonical-f0/hc-weight-f0/README.md) 已封存27实际锁blob及父D2原实际framing/SHA库；只合成HC/P1单一g体重明确完整raw/typed互证。真实未改D2 adapter RED各15/80→80/80，再加审查86/94 RED（8实败）→最终Kotlin/Rust各94/94，共同输出精确 `3c316fe05200d16114a7ee83e3018b4f815826775f3d4d59ea24a71cb8c9e85f`、stderr空，一键exit0（日志 `c1719cdd16b94de3b9f1089653612dcf891f63c1632fc762807b7498864b846d`）。明确已批准的合成owner/space/epoch、原typed tuple/原instance（不猜region）、完整rawDigest＋原g/precision/rawBits/UTC/offset/源保存时间及半开窗；空/非法/超精度、原raw与typed不同均不出候选hash；同源同rev完整新内容组冲突、不重放，投影仅获准DTO不泄原hash。D1原79/79、D2原87/87及旧R0标准全套+4/4附加拒新实际原样再跑全绿，既有分母不累加。[A D3最终独立交叉复验423a164](https://github.com/ybochuan/HealthDesk/blob/423a1648517cf81f2d03a0ad29367082d3d87a87/docs/quality/p5-h8-od1-d3-final-review-20261229/README.md) 8冻结blob/12锁JAR、实际Kotlin原94/94重编exit0同输出SHA3c316fe0…，原Rust只核原证据、不重复运行且不累计原94；另3当前行为观察3/3 exit0只确认已声明的F1实际域缺口（旧SourceMomentV1拒绝原UTC边界offset后本地年份0/10000而D3有限合成可入，以及合成61000.00与实际SDK BigDecimal.valueOf的61000.0词法），观察日志SHA `a15f3764dbb113fcc40f0e329d69b8bdec2bc2b0d9b80577a5d21d8ab14df67b`；不计3项新产品通过或开展D4。本D3是合成原raw帧、非真SDK decoder、真实Android权限/alias/源authority/原native事务/真实ACK/发送，D路停F0，不造新的普通协议或注册H8/H9生产接口。

### B/C普通域及私密纯合同继续补齐（独立证据，不改变既有进度分母）

- **B C2口腔** [f90315f](https://github.com/ybochuan/HealthDesk/blob/f90315f0f67c82a8ac425bc1dc3097300a9be8a0/docs/quality/m6-c2-contract/README.md)：11冻结源码blob，实际Rust源切片105/105（77字段+15日历+13历史/版本负例），原TS20/20，Kotlin143/143（固定RED 71失败），15阶段投影cmp同SHA `adcb27e4973f449413254fc613a60859f0b53c442da12a9825e649768f62f2a6`。实证负年旧Rust可接受但共同规范拒，待原值隔离及窗口判定；null时长与明确0严格分开；护理开始/停止只合成单调时间草稿，不自动写记录、通知、柜或历史。非空lot/visit/plan外链必须真实owner权威证明，暂不读写；F0模型非现有Android口腔原生、授权/实际账本、恢复或跨端。
- **B C3餐次/C4水独立** [425d61e](https://github.com/ybochuan/HealthDesk/blob/425d61e001b9b7c838791ff9a72d041f4d0f16e5/docs/quality/m6-c3-contract/README.md)：13冻结源码/父型blob，真实Rust C3切片115/115（83字段、16历史/日历、15历史负例、1复制草稿正例）、真实LifeBook C4水纯13/13；实际TS51/51、Kotlin150/150（固定RED 72失败）；21共享投影阶段相同SHA `d4b1e007f7e1591b8131ed564fb2adc92b1d73625a921800a03e2fe098bf2005`。C3饮品项数不等于饮水mL，不按文本/同单位/同值造C4读数或第二账本；真实C4尚无全局保留water ID，需当前已授权明确模板ID及C4唯一权威先接；unknown/null不变0，餐次模板复制为独立版本草稿不修改既有餐次，owner day与原start/end保留不拆餐。实际TS与Rust日期、标签、origin校验差异按原记录待审，未证跨域外链拒，不自动归一。原普通七域F0/B1/C1/C2/C4既有分母不累加；C3/C4真手机业务、原交易/授权/UI、非空档案、真实同步未实施。B后续D1病程/实际关系契约正在独立纯候选推进，无新封存不补绿。
- **C私密06f X1真实Rust解码补证** [e5c9b84](https://github.com/ybochuan/HealthDesk/blob/e5c9b84cc67211f8c6c1e693815c4787e9170580/docs/quality/p5-06f-x1-contract/rust-oracle/README.md)：真实Freeze源纯切片/43项依赖严格编译，原469输入Rust可比467（121接受346拒绝）、新增Kotlin65/65/Rust可比64（27接受37拒绝），共531可比=523同判+8明确旧Rust更宽松（2历史缺section、4重复key、2旧时间词法），0未解释差异/0指定投影错；3条wrapper-only不计Rust通过。新RED 9差异及负零错误保留；候选仅拒numeric -0（保明确0和文本“-0”）、旧宽边缘不自动转换。原469/469+TS统计7/7回归保持、不计新增。真实Rust Event纯decoder不代表真实私密授权/独立凭据/KeyStore/Vault/SQLCipher、普通无存在性、非空保全、真实交换或设备；06f全部生产围栏仍关闭，不挪作普通OD1或开启X2。
- 全量V2总纲dbf92bee与路线图018bf65、E/F原独立F0档案/展示、T08/08a、SD02 Windows未验、旧P4/CI#18红灯均按此前原文/范围继续。源代码合并不等于功能发行；每日版仍暂停，真实实体授权/签名/发布另行安排。下一份晨报以实际PR20完成状态、六路新封存证据及剩余H/T原始门槛为准，不重触发CI、不提前升F1。

## 2026-12-29 02:25 · 全量总纲 V2 与六路 F0 合成候选首轮收口（增量）

**口径**：保留全部历史及原有分母；下文为实际当前提交/源片段/合成合同证据，不替代 H0–H10、M0–M8、07a–d、SD 和 T01–T11 的原生/实体/正式产品门槛。桌面、手机、采集端是各自独立程序及加密数据域，统一事实、来源、修订和受权交换，不复制数据库、不并作一个程序。本轮没有真实健康/私密数据、设备、Windows/VM、厂商SDK接入或业务网络，没有日用构建、生产 schema/IPC/权限/药柜/同步、真实ACK。只补独立进度文档，不改main/PR或触发CI。

### 主线与 CI 审查（实时）

- main 实际仍 `3a028883af3fdcb542fd90e47a155d7b21e8b132`（D6/M1–M4原合并证据不变）。[PR #20](https://github.com/ybochuan/HealthDesk/pull/20) 仍 open、未合，head `b34ecaff306678acbdfecf8f33edacfe5873b059`，base 3a02888、merge ref `a961cff5169cbae1b9e84ca9ae741fda57838f35`；按此head实际查 pull_request 与 push 的 Actions 均0，不能视作通过。已查旧路径过滤206个变更路径（132个 mobile/android/）命中0，直接原因是旧桌面workflow whitelist未覆盖Android；不是已证实取消/已跑/显示异常。
- [main run #32](https://github.com/ybochuan/HealthDesk/actions/runs/52343209279) 本次按精确main实际查为 in_progress，唯一旧 verify job `161891595859` 正执行 Explicit combined P4 candidate and Release check；截至核查未结论，不计全绿，更不是PR20结果。历史[#31](https://github.com/ybochuan/HealthDesk/actions/runs/52327168539) completed/success不变，PR18/#30真正Release红及1f2d874纯oracle保留原记载。
- **Android独立CI**：[v1候选67b00a0](https://github.com/ybochuan/HealthDesk/blob/67b00a0cf8411a79b56d7ad0ff37b44fdcdfe1e2/docs/quality/p5-android-ci-gates-20261229.md) 六个独立新增文件、真实临时Git/策略/APK静态负控19/19，分M14二模式及M567八模式、端点权限/签名/ABI/真正aapt/聚合门禁；独立复审发现AGP所需AAPT2 Linux classifier未被原锁覆盖，官方SHA与实物已由负责人核验。七路径v2锁修候选正在准备、尚未封存/正式CI。v1静态绿不等于新Android hosted Gradle、APK/Lint/设备通过，不先merge #20、不借桌面run、空commit/dispatch或关保护冒充Android门禁。须先正式审查独立CI，再合法触发一次真实PR门禁，保持Windows/日用关闭。

### 全量总纲 V2 与五份原件锁定

- [唯一实施规范入口 dbf92bee](https://github.com/ybochuan/HealthDesk/blob/dbf92bee6eb8e7eea8519c3637f696a08f2797d6/docs/P5-unified-delivery-blueprint-v2-20261229.md) 已归档，五份附件精确锁定：[普通七域同步深化234b591](https://github.com/ybochuan/HealthDesk/blob/234b591b08c1f432fedb05e515007f8604f6b848/docs/P5-M6-ordinary-domain-sync-alignment-20261229.md)、[06f私密7456061](https://github.com/ybochuan/HealthDesk/blob/7456061ab2e31614e299505aa6e5d7d45688c9d0/docs/P5-M6-06f-private-health-alignment-v2-20261229.md)、[H8/H9三端2975410](https://github.com/ybochuan/HealthDesk/blob/2975410a567a1bddf72da8b1d9c6fe88f2a7ddcf/docs/quality/p5-h8-h9-three-end/README.md)、[T08双端普通非空档案与恢复d94706f](https://github.com/ybochuan/HealthDesk/blob/d94706f9d4ceee6ed2e47294d1fbcb4d671d14dc/docs/P5-dual-ordinary-archive-sync-recovery-20261229.md)、[UI V2 c1b04f4](https://github.com/ybochuan/HealthDesk/blob/c1b04f415fe50bd01dfe939a05426b82803af951/docs/quality/p5-m6-ui-sync-delivery-acceptance-v2-20261229.md)。六路是并行实施拆分而非六个新里程碑；OD1是唯一未来普通交换合同，06f不进入普通来源/协议/队列/普通归档或存在性，旧R0/R3/HDI及M4旧手录体重不变。当前仅F0，真实F1/H8/H9/T08等依赖和各实际许可不提前开。

### 六路首批 F0 独立证据（全部保持原冻结、未接生产）

|路/精确证据|本轮新增实测|边界与下一步|
|---|---|---|
| A H8 原生来源权威 → [712ebd3](https://github.com/ybochuan/HealthDesk/blob/712ebd356abed5b968693f20bc564396c4a729f1/mobile/health-source/native-f0/README.md) | Kotlin真实编译13/13，原实际HC SELECT合成SQL→decoder→mapper共23 witness（是测试数据行非额外23项）；真实冻源/fence往返守卫与原g文字/原身份/offset/可比Long/null保留。原37 JUnit、12 SQLite、f866/P1/P2/R0回归按各旧范围 | 只有当前原生合法只读摘要候选，睡眠不伪造阶段、步数不完整/缺测不出有效值、NotCurrent不猜删除，不是原Room/MemberGate/实际SDK/全raw、源注册/生产发送；真H8接线待实际authority |
| B 普通七域 P0 → [4b06f9c](https://github.com/ybochuan/HealthDesk/blob/4b06f9c0326f430f4538bd5d772259464d58dffd/docs/quality/m6-f0-contract/README.md) | 真实Rust原纯函数切片53/53（用药/症状30、生活17、原生CAS2、计划总容量4），真实Kotlin Care21/21；TS原投影15+字段17+跨日/decimal/null 3；共同F0 Rust/Kotlin各79/79（同79业务向量，不计双倍），规范输出cmp同SHA256 `6d5cd15827ebff2451ac40c9ee4d6087a68664ec5cec929053bc8d9a34bf7cd1`。固定RED两语言各37失败保留，原B1/C1/Care20回归均原口径 | 手机null zone合法桌面拒，桌面非IANA/offset/DST gap旧合法手机拒；源原时间不猜，无法验范围拒且不保正文，兼容不足仅待核；手机journal-wide CAS vs桌面per-record，容量100/101含停用需待审不截断。C4仅壁钟字段候选，非原生Vault/Room、账本/UI/备份/原子/真实同步，OD1由D |
| C 06f X1 → [44dc7c8](https://github.com/ybochuan/HealthDesk/blob/44dc7c8713926ce83b8b5d4ee2b8e5739348a170/docs/quality/p5-06f-x1-contract/README.md) | 新Kotlin validation469/469覆盖29键，冻结真实TS stats7/7与Kotlin同JSON，RED126失败完整保留；原TS回归另列 | 独立合成字段/统计规则，不是实际Rust原decoder、Android原生独立私密凭据/密钥/恢复、真实私密数据或跨端。C路正在继续实际Rust纯切片对照，未封存不标绿；06f继续完全独立硬门 |
| D H9-A OD1 → [5fd4340](https://github.com/ybochuan/HealthDesk/blob/5fd43403fd7dd4ecc08fc8332cc8879a632b5b4f/docs/quality/od1-h9a-f0-20261229/README.md) | Kotlin/Rust各79/79，同向量cmp SHA256 `ae1b1776845755c9f6640869f672dbda6b3332bbe25e0a01caf65c7a4d014418`，原R0真实oracle与4额外SCHEMA拒绝；真实多轮RED保留 | 唯一共同逻辑key、组修订/原batch/异digest冲突/许可检查/UNKNOWN回原批；F0内存模型和模拟proof、当前恰一组、非完整codec/真实canonical/密码学、持久化原子receipt或真实跨端 |
| E T08普通档案/历史对账 → [b1916dd](https://github.com/ybochuan/HealthDesk/blob/b1916dd606d380f36c49695cf682f9337e1171ae/docs/quality/route-e-f0-ordinary-archive/README.md) | 新21/21 Python真实SQLite合成契约，另1坏mutation确实失败；从实际旧DDL/SELECT切片、ordinary仅允许查询及排除域变体输出相同、original history receipt定位 | 未运行完整Rust/Vault/SQLCipher/真实old EXE/非空升级及实际普通档案，旧Full/HealthOnly/HDMB保持，历史只读proof非当前ACK/授权/发送，普通排除域需真实原生存在性否定验证。原 d94706f 20/T08模型21均不重复计入 |
| F UI-F0 → [b1e2d2c](https://github.com/ybochuan/HealthDesk/blob/b1e2d2cfe5b984df38d294d0e3c779424d4695a6/docs/quality/ui-f0-presentation-20261229/README.md) | Node真实32/32，固定stub及许可/未知能力/freeze畸形负控红灯保留 | 仅体重合成fixture F事实/Q质量/A能力/S传输四轴纯展示与动作提示；不改Vue/Compose或真实DTO，不能认证、发批/取消或证明普通私密存在性。真实UI、原生权限、非空、双端用户流程待验 |

### 第二批 P0 交叉复核与当前推进

- [A/D实码交叉7f5f0df](https://github.com/ybochuan/HealthDesk/blob/7f5f0df10ba8f709a17a77a65719b83144a8a9aa/docs/quality/p5-h8-od1-f0-crosscheck-20261229/README.md) 已归档：实际7个Git blob与12JAR、D原Kotlin79/79保持；新8个合成“当前行为观察”exit0，并提出12组后续golden待验。**观察非通过门**：真实 HC typed source namespace、issuer/record/可空client与真实store证据不能由transport、locale、原生槽/对端/绑定猜；原可比Long超2^53−1、未知null、超旧ID限额不得用Int/double/剪字符串/补0/1，也不能自动升版本。A受限摘要没有完整 raw/stages/source父链或墓碑证明，不冒完整body。D首次逆父链组和重排/reconcile/replay行为需要统一 canonical 父链/无环/成员全集顺序及原冻结包，不能以同集合忽略原始wire或偷换组回执。该轮不是Rust原生或真实HC实跑。
- D2正在基于上述复核完善共同canonical/typed identity/Long-null及分层摘要/组排序；负责人实时报告已固定独立Python hashlib/UTF8 76 golden，双语言初始1/76、75项行为缺失RED（Kotlin exit1/Rust exit101）；依赖官方SHA校验后正在GREEN实跑，**尚未封存、不得计为通过**。A真实来源权威继续只读证据，不另建协议/生产账本；C冻结真实Rust纯切片正在做补证，最终实际语义/授权/独立私密仍需真门。B/F的上述共享/展示纯候选不得被当成真实产品或触发新生产联调。
- 下一步：A/B/C/D/E/F的既有纯证据分项保留、不合计成新增M/T/H验收；CI专线先封存v2、独立评审与合法PR真实CI；PR20仍不能先合。普通七域本机/T08真实保全、H8实际来源权威→OD1原生事务和回执、SD02 Windows门槛与桌面运动、06f独立私密安全、真实手机/厂商/BLE/双向LAN、M8升级/真实发布都按总纲顺序另验，日用继续停建。本条只增记新推进与已知阻断，不删历史红灯。

## 2026-12-29 01:13 · SD02 T01 Linux最终取证与 M6 06b1 新纯合同（增量）

- **SD02 T01 Linux真实Rust core 正向19/19最终证据已归档**：[4d7eaad](https://github.com/ybochuan/HealthDesk/blob/4d7eaad4369222d6c4a2e14de9b716d54c0d5cec/docs/sport/sd02-t01-linux-core-closeout.md)，精确产品候选 `2518352212ec5e0c0941e72a15eb86c5c0161a16`；T01真Accounts/MemberAuthority/Vault事务1/1、RB01–08 8/8、既定旧定向10/10，各exit0/0忽略；独立默认无feature构件 RB/T01 两组查询均0匹配、681 filtered/exit0（关闭负控，不计正向19）。217个真实模块/附件输入blob核对、287/287保留锁项、4件模型真实SHA、Rust1.100.1 Linux bundled SQLCipher，scratch仅去Tauri壳/OCR动态装载；原源码及锁前后字节不变。首轮漏5个同源文件的编译RED与旧十项wrapper解析HMAC负控跨行的外层RED均原样保留，原10/10实际日志独立复查，不重跑冒绿。原始35件归档SHA256 `a985b8fc06c566f7e3beffd7d1a64a0a80f02b95f219c241e70215094474319e`；独立私有脱敏检查点26件89,414字节SHA256 `37df322ceb889a0f8a3d454f2b0bf34f82cf5d54d54c95acae154bc17add39ef` 已保存并回读ZIP完整，两种证据各自不同字节。本条更新01:06初验报告为完整Linux证据，**绝不等于Windows/Tauri完整manifest与实体环境通过**，真实Windows T01/RB/10/默认OFF尚未执行；原T02正式native实现仍需其Windows门槛，c21942e纯负控及SD03纯模型不提升生产写入/marker/IPC或UI状态。
- **M6 06b1 用药与反应首批纯合同**：[e8da021](https://github.com/ybochuan/HealthDesk/blob/e8da02175d68f60ad0bfb0d294e84a9565656230/docs/quality/m6-b1-contract/README.md)，精确4实际桌面TS与Android Care/lease等12冻结输入、10锁定JAR核对；真实TS事实投影9/9，Kotlin9同投影+8边界/诊断=17/17，原有Care三类20/20，最终check.sh exit0，双方9个投影字节cmp一致（SHA256 `cf1f8f0ebe461ebefccc7da881a3911e04fc513e8ff18a4e97428bf12f009ef7`）。实际故意误用桌面per-record expected为手机journal-wide CAS的RED `record.revisionConflict` 保留。两项P0未齐：①桌面按单record原revision、手机跨账本event counter+parent，提醒generation/receipt expected及lease epoch亦不同；需各自保留/冻结映射和原生交易独立验证，不能直转 expected。②手机纯Care可接受101 active DosePlan并投影101行，而桌面>100规则拒、另28日窗口；需共享容量/历史停用契约及100/101真实负控，不能静默截断、逐出或推断服药。DST不存在时刻Android null deadline与桌面无调度保持不猜；跨域EPISODE/SYMPTOM/ENCOUNTER等链接目前缺真实native对象权威仍关闭。本轮只test-only合同材料，不新建第二账本、不改产品、提醒/库存/权限/同步、不代表真实MemberGate/Room/SQLCipher/API36 UI/备份通过；06b1正式宿主实施待M567合并后独立审查与许可。
- **PR状态只读刷新**：当前main仍 `3a028883af3fdcb542fd90e47a155d7b21e8b132`、[#20](https://github.com/ybochuan/HealthDesk/pull/20) head `b34ecaff306678acbdfecf8f33edacfe5873b059` 保持，截至本次按精确head读取PR Actions 暂无run，仍不是成功、未合；[#19/#31](https://github.com/ybochuan/HealthDesk/actions/runs/52327168539) 已合全绿历史不变。继续等正式单次门禁，不重触发CI，不改主线或PR，不恢复Windows/VM或调用Codex。目前仅补独立文档。

## 2026-12-29 01:06 · 主线第一批已合、第二批正式 PR 与后续全量路线（最新夜间快照）

**更新口径：先原样保留此前23:23/23:54及其他历史，再增加这一时点真实新状态。源代码合并与合成切片结项、实体设备/正式发行分别记录。用户已要求明早07:00同一份汇报包含全量功能规划与开发安排；晨报发送前复核实时PR/CI，未验证不补绿。本次只更新独立进度文档分支，不改main/PR#20、不启动CI、不操作已关闭的Windows/VM或手机、不构建日用或调用Codex。**

### 主线合并与验收（精确远端状态）

- **M1–M4 已合入 main**：[PR #19](https://github.com/ybochuan/HealthDesk/pull/19) 已 closed/merged（2026-12-29 01:03:27 CST），精确 main `3a028883af3fdcb542fd90e47a155d7b21e8b132`，tree `a61adbe3ae08aba4ae6f2f497c1c6d46a2d5fc80`，D6先前 f0fdf66 与冻结M4 61d85c9 双父。实际 [run #31](https://github.com/ybochuan/HealthDesk/actions/runs/52327168539) completed/success，唯一旧版 Windows verify job 及 Web/契约/浏览器/隔离、固定OCR/MSVC准备、编译隔离、默认Rust全回归与构建、显式P4及Release check均 success；不是 #18 新五路真正Release门禁已过。[纯合同9bd3952](https://github.com/ybochuan/HealthDesk/blob/9bd3952e07e913da2de11ba51020b0a106c1a12d/docs/quality/p5-m1-m4-pure-contract-evidence-20261228.md) 原证据独立保留。合入本地/远端源码不意味着新同源APK、真两手机LAN、非空HDMB、硬件密钥/实体折叠或发布已验，默认Android实验网络仍关。
- **M5–M7 正式待合**：[PR #20](https://github.com/ybochuan/HealthDesk/pull/20) open，普通无skip精确 head `b34ecaff306678acbdfecf8f33edacfe5873b059`、tree `96bf7abe9f8bdf95315717c7a091c38a4be79f3d`，由双父 `a5e5df7c5fa2a2dc0cf866a10722c80744fa2e09`（第一父3a02888、第二父最终合成04839a3）只追加一证据文档。真实远端 branch `integration/p5-m567-main-20261229` 精确读回；main→head ahead73/behind0，206路径、无p1或.github差异；冻结源侧203/203及D6/第一批独有36/36 Git blob完全一致，两份历史文档全保留。实际 [新合并候选纯合同235/235](https://github.com/ybochuan/HealthDesk/blob/b34ecaff306678acbdfecf8f33edacfe5873b059/docs/quality/p5-m567-ordered-integration-pure-evidence-20261229.md) Kotlin共享46、M6Care20、M7 118（含撤权7不重复）、M5时证5，内存SQLite17、Python29，另R0全oracle与默认关闭/实验互斥/Release禁用静态边界通过；100/100实取输入blob、13/13锁定JAR SHA。此次远端查 PR 触发的 workflow runs 仍为0（尚未出现，非跳过/成功），等待正式实际门禁。只有本批CI真实全绿、精确当前main与候选无变更，方可按用户批准合入；不纳 CI#18、SD02、私有源/真实设备、日用。下方M5双页冷SDK、M6/M7真实16KB合成主证据仍分别绑定旧实际冻结App/Test/Writer，不转记为新整合APK已过；M6/M7最新4KB补页、原未实现功能、真实蓝牙/厂商/生产同步保持待验。
- **D6 / CI加速**：main仍保留已合D6源（R2真实0.1.2→0.1.3来宾热更新与篡改拒绝，老档升级前后逐项保全/回滚/清理仍待）。[#18/#30](https://github.com/ybochuan/HealthDesk/actions/runs/52310355969) 仍是独立未合红灯，真正Release 672通过/3失败/4忽略，verify正确失败；[1f2d874](https://github.com/ybochuan/HealthDesk/blob/1f2d874590b91bb3e28c2418a8c5f5b692f262d8/docs/quality/main-ci-release-commercial-fixture-profile-20261228.md) 修复Debug夹具profile/Release拒绝，纯oracle27/27仍不是实际新Release；先让#20完成真实门禁，再核最新main接续五路并行CI，不能借#31旧Release check替代。

### 全量规划及专项新证据（均独立文档/合成候选，未引入本批PR）

- [全量功能与开发顺序路线018bf65](https://github.com/ybochuan/HealthDesk/blob/018bf651b05a582822e0aff07db585b01ac2311f/docs/quality/healthdesk-full-function-roadmap-20261229.md) 已归档：保留桌面/采集/手机为各自独立程序，统一数据语义、原始来源、权限、版本与交换/回执；P5原50任务、T01–T11、H0–H10、30功能组、66项设置和GAP/SD/M8编号不重算。优先序为源稳定合并→T08真实非空保全与合法独立升级/CI安全门禁→并行M6普通域、统一H8与桌面SD02顺序接线→H9/M4实际两手机与07b双桌面/07c/d逐域同步→对应外部来源许可与设备实证→按已验能力分别签名发布；私有源码保持私有，未来独立公开签名发行仓库须用户另授权，仅发布批准制品和资料。无虚构工期，无日用/发布动作。
- [普通七域计划f1a02e0](https://github.com/ybochuan/HealthDesk/blob/f1a02e07ed7f03df4c75d2a7de92e962798a970a/docs/P5-M6-ordinary-domain-delivery-plan-20261229.md) 19份真实源blob静态核对，06b1用药与反应沿已有Care复用、06c1经期P0可独立推进；06c2口腔、06c4生活指标→06c3饮食饮水（饮水复用唯一来源，不双写）；06d相机/人工核对和06d1病程契约并行，实际同成员就诊、复查、关联和摘要须真实authority；所有新域尚未取得原生本机/真媒体/备份/跨端验收，前台提醒和复查缺口仍在。**首批06c1纯合成证据** [23c81c8](https://github.com/ybochuan/HealthDesk/blob/23c81c8cc1f55dd4ac6e2cc6a07d7ff1465f35c6/docs/quality/m6-cycle-contract/README.md)：真实原桌面TypeScript导入14/14，Kotlin2.0.21实际编译并跑26/26（14投影完全cmp相同+12内存生命周期断言，八依赖SHA命中；固定RED 0/26保留），`check.sh` exit0。不是Rust record mutation、Android MemberGate/Room/SQLCipher、UI、非空备份或跨端，**06c1仍待真实实现**，不造时间/预测，不接私密/通知。
- [私密06f专项5410c8c](https://github.com/ybochuan/HealthDesk/blob/5410c8c9471fd6b9c6fbbd60c8869ca2c0fc149e/docs/P5-M6-06f-private-health-plan-20261229.md)：九项四阶段24组待实测，29字段/29指标/双语键静态核对；先06f1A独立凭据/密钥/权限/恢复，后06f1B记录、06f2检测随访、06f3生殖、06f4统计与隐私，普通经期/搜索/通知/同步/备份及公开摘要零泄漏的独立门槛。仅计划，无生产代码/源权限，九项手机业务未实现或验收。
- **M8 08a/T08**：[4eeb5d2](https://github.com/ybochuan/HealthDesk/blob/4eeb5d2312efd753303dcd3015b2d94e68f0766d/docs/P5-M8-08a-synthetic-upgrade-pair-20261229.md) 纯只读工具30/30；历史9件真实APK 72个有向配对均不符合严格递增版本及配对要求（无真实可用升级对），未实际Android CLI成功路径。须冻结合法同包同签v3→v4及实际正常原位升级，不能卸载/重装/清库冒充数据保留。[8853053](https://github.com/ybochuan/HealthDesk/blob/885305350bf3c95423d284ba494e0963106150fe/docs/P5-M8-T08-nonempty-archive-preservation-plan-20261229.md) 核对23个同产品源blob、独立内存SQLite设计模型保留RED并21/21通过；T08-A封存/原位升级与owner/schema→B受支持首批非空逻辑档案→C原outbox未知回执和终态保全→D M5/M6逐域→E真实Android/SQLCipher/Keystore和双页/换机恢复，18个实际门禁全待验；现HDMB empty-only。M8静态9 APK 54/54 ELF/ZIP16保留，未等于真实运行/升级/恢复/T09。08a/T08继续BLOCKED，未构建或安装新件；Android产品独立更新只作计划，不借D6 Windows更新冒充已开发；真实数据内测及正式发布硬门槛。
- **桌面运动SD02/SD03**：SD02-A [4a264f7](https://github.com/ybochuan/HealthDesk/blob/4a264f70f78c092baa9a9509d1561e4ea4c953e5/docs/sport/sd02a-win.md) 旧Windows test-only守卫候选11/11、共享contract3/3与默认OFF0按原范围证据，未证真实Accounts/Vault完整接线；[T01 2518352](https://github.com/ybochuan/HealthDesk/blob/2518352212ec5e0c0941e72a15eb86c5c0161a16/docs/sport/sd02-t01-tx-helper-evidence.md) 已归档原Linux真实领域事务/SQLCipher RED/GREEN、旧manual/TCX语义无变化；本次**负责人新初验报告**为该精确源Linux独立真实core Cargo T01 1/1、RB8/8、旧定向10/10（原始日志/命令及SHA证据整理中，待最终复核归档），不直接计为新的Windows/正式T01过门，Windows真实Accounts/Vault/旧回归门禁仍待。T02 [c21942e](https://github.com/ybochuan/HealthDesk/blob/c21942e779a333d341032f2a6148e64e985a3b92/docs/sport/sd02-t02-preview-plan.md) 15/15纯文件夹具，T03–05 [6af3202](https://github.com/ybochuan/HealthDesk/blob/6af32021d76f46bc5598f75ef2a41d7187f846e8/docs/sport/sd02-t03-t05-readiness-review.md) 5/5声明性缺口负控加旧schema4/4，SD03 [94b8c0b](https://github.com/ybochuan/HealthDesk/blob/94b8c0b4ea5cce63b4f382286cb2f5045591ad1b/docs/sport/sd03-ui-readiness-execution-plan.md) 19/19纯展示状态模型均各自归档。未批准的marker+3200、新真实ActivityEvent/原生持久事务、独立receipt、旧EXE拒写、完整成员/家庭恢复、原生UI/实际跨端仍未放行；待T01真Windows门槛后依T02→T03/04/05 scratch→T07批准及实际迁移/旧EXE/恢复→T04/05持久→T06消费者→T08/UI做实，不提前启真实写/源同步。
- **统一接入、设备与研究**：1015013、f866117、882d548、ed4adf0的独立合成证据不变，仍需H8实际合法owner/source/time/quality→原生加密事实与游标，H9新版协议/原子回执/恢复、H10厂商和实体逐型号。三端各自程序/库；国行Find N6、荣耀体脂秤（保持既有华为配对）、官方App/文件、行者/iGPSPORT按许可及实际型号；M7真实GATT attempt-bound保护证明缺失保持硬关闭；离线OCR专项保持比对待办，不替换既有引擎。真实手机/第二设备、正式授权、签名/发行许可和用户本机窗口均另行安排，不因合成或工程源合并宣称生产可用。

### 到早上07:00的下一步

先核#20实际run出现与各门禁/精确候选；若仍排队如实报告，不重触发或绕过。CI#18独立修复须完整Windows验证。云端继续T08/普通M6合成与真实契约、统一H8/H9、运动只读/证据整理等独立计划；本机已关闭，不依赖Windows/手机。晨报按本最新快照、原始历史及实际后续证据更新，非当前快照的新增结果须有精确SHA/范围/未验清单，必要时仅请求实际设备/权限/签名一次配合。保留所有红灯及未实施项目，不把路线图当完成清单，不构建、覆盖日用或授权发行。

## 2026-12-28 23:54 · M5/M6/M7 合成主验收收口与剩余门禁（最终晚间快照）

- **阶段口径：本轮已选、保持功能围栏的合成主验收三路均有实际通过证据，可以冻结和交接这些已验切片。** 不是原规范 M5/M6/M7 全功能结项，更不是实体设备、生产采集/发送、完整新一轮4KB全覆盖或发行通过。下方23:23/23:25快照仍是原时点真实记录；以下只增记新结果。Android产品保持 80098c9 的代码、b860c3e 构建；不同页的实际 App/Test/Writer 和签名按各自准确清单，不将 test-only 候选/文档SHA冒称重编产品。未构建日用版、未调用Codex、不合main、未启动新CI。

### M5 05e（H4）：最终合成双页实际冷 SDK

1. [最终双页历史归档 e899bd2](https://github.com/ybochuan/HealthDesk/blob/e899bd2b5137f04bbc6180f764d75b27036e93ff/docs/P5-M5-final-SDK-dual-cold-evidence-20261228.md) 记载同一 b860 App `615b07d02764ac61e08b069580b7be5a7777d1d1b78e53b50bf61039d2ae261f` 与73f Test `a24dc071552f7a7f483d8b3bf9504cc7593ce1a48f961dd3495658b5b75c7e72` 的实际新4KB官方API36冷合成 1/1 GREEN（4.966s、status1/0、OK(1 test)、instrumentation=-1、exit0，initial/delta真实各一次）；原合成writer3aba1318不变。公开正常UI源注册/实际授权，原aggregate gap0、两日source-incomplete REVIEW保持，不能直接发布步数。
2. 同批原73f16KB非兼容出现真实 teardown RED：业务status0且initial/delta均成功，但 AndroidJUnitRunner.finish 的 UiAutomation 清理异常、Process crashed、instrumentation=0且没有OK(1)。**仍保留该错误，不回填成功、不视为原SDK或页对齐故障已证实**；两台均公开撤权及停机（详原归档）。4KB严格SDK已绿，但事后总量额外截图曾被新增系统锁屏提示挡住，保留原UI日志、不为截图重新授权。更早2次pm-grant冷RED和 U1 fa9a375 旧冻结正常UI通过亦保留。
3. 最终16KB修复仅为测试准入夹具，以本机未推送 `04839a3816beec38eb2b6aa1155c7b641fc55c7a`（tree `c88029bc1ac15dc54f5ea905be8ab9190a1309c0`）精确绑定；远端推送该测试候选曾被拒绝，未绕过，源与匿名完整日志仍本机独立保留。本处只登记负责人核实的状态/摘要，不上传该源、APK、原始证据或任何凭据，不称它已经远端归档。两个守卫使用正常应用UID的固定只读平台前置检查，真实普通UID guard-reader 1/1、guard-writer guard-ok且当时无HC权限，避免并发UIAutomation注册/断开；既有App、业务测试断言及合成SDK读写逻辑不变（App编译426/426条目相同、App完整SHA不变）。

|最终16KB实际构件|SHA256|
|---|---|
|b860 已冻结 reader App|`615b07d02764ac61e08b069580b7be5a7777d1d1b78e53b50bf61039d2ae261f`|
|04839a3 新 reader Test|`b295465de26cc9bda3bc0e779a75716afc16bd3e74cafbd72ddd1a26485b90d2`|
|04839a3 新合成 writer|`f8ce3b4a9d672416ad8bf22e0235eee20eb69b81e0d348675ac3e0d6df09de9b`|

Reader App/Test同独立合成签名证书 `383e6028f52b970ba0308c3377861bf816a30cc01b96a093f510a7a2fc6b02f4`；writer独立合成签名 `e4754fb4c50f509089268b47d7e7dacf17514f49809b8c19be16abbf2f9d4690`。最终新专用合成 Android16/API36 实际 PAGE_SIZE=16384、compat关闭；同一boot通过公共系统UI writer三项WRITE／reader三项READ正常授权，seed前公开Activity sources证实writer。唯一一次冷SDK原mode=all实际 **1/1**，5.228秒、终态-1、exit0；不重复seed、不补零。实际事后观察公开合成步数总计与原条目1234一致，原规则的 source-incomplete 两日仍为review（未自动成为有效日值）。负责人确认双方各三项合成权限已由正常公开UI撤销（reader、writer撤权截图SHA256分别 `080f6bf92df6ca53b9df1c2c75351e4da69435fa7a1b2c5b571f9f2cfd8c0b05` 与 `0a7addd4708b16d32c04638854ef32ee5fb05ea54f28a2d9163363a25011cdbc`），仅最终独立合成 emulator-5592停机、ADB读回为空且无原 qemu/emulator；资源已释放。结果 JSON SHA256 `19e71955be7f870f58fe3d2d4fbc3613b1a5fae52f3015805c402cfa5802dbb4`、普通UID双前置 receipt SHA256 `6e912f645193d53583db9434517e5fabdbd1e8c2b055a66563efea382089d83d`、原SDK日志 SHA256 `00f667bee037309494c208e20f9dd76a0f2b79a9d2bf4f29c032f66f00fd240b`，皆只由本机证据负责人确认，不冒充远端CI。4KB和16KB分别绑定其实际不同Test/Writer，历史 native事实19/19仍属此前候选，未宣称最终19项全部新重跑。未授真实用户 HC 权限、未接实体手机/厂商来源或真实数据/生产发送。

### M6（H5）：最终 b860 合成16KB主验

[8500bf5c31fa6f425ed3ea74ff8c2928c5993139 实际验收归档](https://github.com/ybochuan/HealthDesk/blob/8500bf5c31fa6f425ed3ea74ff8c2928c5993139/docs/P5-M6-最终组合16KB原生前台锁屏验收.md) 精确绑定 b860 App `8dd607a8708cb38f54fd139f151cf9d530b73142f9e31f88b1918d1dc90e7447` / Test `50d8d6be6f58b424485f83e6e68d563c7f7bc51629919782f9878d479448136a`（同签、装后真实guest和拉回base.apk复查一致）。新合成 API36 实际16384、禁compat，真实正常OS PIN与成员授权：原生17/17（Care3、Measure6、Motion6、Sleep2）、复查前台 **1/1 JUnit +32/32阶段**（四次原Save各一次；不是32条独立测试）、真实重启A/B/A 3/3、业务详情活界面真实显示熄灭/锁屏/PIN/原member会话失效/B空与A明确重授权保留原记录八项8/8，同一实际计划及历史不被误标服药或完成；无额外保存或绕过。实际专用AVD正常停止 exit0。native.log SHA `9a0e1f78d779d288e3d04c4d684b0a7b2ce8b5bbe77b85d5f84700eefdf1365e`，result SHA `6f8aa16668e1ca3673f4ac928e5487621765f976341ac8830b16cc534a8db067`。旧cf7 UI RED 和此前b1eda产品+6219fac4KB1/1及32阶段仍各自独立；**最终 b860 4KB未重新运行**，双语/分屏新构件尚按受影响范围补证，不宣称所有机型。06e四项、06a手录与06b局部复查合成主验范围可结项；06b其余作息/提醒、明确复测凭证选择、06b1用药反应、06c1–4、06d/d1、06f1–4等仍未全面实施/验收，不勾销原M6全范围。

### M7（H2/H6）：最终 b860 合成16KB主验，真实激活继续关闭

[aa120c9380e7b4fbcafbffa6455239611c7e29a6 验收归档](https://github.com/ybochuan/HealthDesk/blob/aa120c9380e7b4fbcafbffa6455239611c7e29a6/docs/P5-M7-final-16KB-synthetic-acceptance-20261228.md) 实际 b860 App `b254b708f5f2b3dfbae4c2b51692096045718957b618aa67b61f0221683d9146` / Test `3f9f89565aeeecda91177d3a1ec53f75db88861e01c4886efd5ff55c873b0eb7`，原签名、aapt/DEX、zipalign16及实际安装回读一致；独立新API36 AVD 16384禁compat，真实7个 `ExperimentRevocationsTest` 确切方法 start/success + OK7/instrumentation -1/exit0，合成前台A运行/退出、导航撤销、锁及新A不复活旧状态、B无M7、失焦锁定无泄露 **5/5**，整体 exit0；唯一原专用AVD5590停止exit0。result SHA `cbd69d53b5ece9d8e8d48a165abf64bd888ce38480f634bd7a14c7cf64e8e965`。本次没有新M7 4KB实跑，不复用旧4+5或伪称双页全过。API36真实attempt-bound GATT原加密证明仍不可用、c09f31f真实BLE硬围栏保持；原07a实体F5、07b双桌面、07c体重跨端业务、07d逐域入库同步均未完成。M7只能在真实BLE关闭的**合成主验范围**收口。

### M1–M4、统一数据、CI 和 M8 的独立下一步

- 用户授权先整合M1–M4；[PR #19](https://github.com/ybochuan/HealthDesk/pull/19) 独立候选 `3a028883af3fdcb542fd90e47a155d7b21e8b132` 由D6 main及冻结M4组成，仅合成候选/合同、Android独立工程和相关桌面测试，不含M5–M7。单次 [run #31](https://github.com/ybochuan/HealthDesk/actions/runs/52327168539) 在本次快照核查仍 in_progress，未合main。[纯合同9bd3952](https://github.com/ybochuan/HealthDesk/blob/9bd3952e07e913da2de11ba51020b0a106c1a12d/docs/quality/p5-m1-m4-pure-contract-evidence-20261228.md) 实测旧R0全部、PKI3/3、认证XML4/4、HDMB空域2/2、Kotlin30/30；首轮cwd错误导致29/30保留。同一 Android 新冻结源码还需本机真实 ordinary/M4 strict APK/test、签名/权限、原生/联调门禁，正在安排；旧冻结成功不是新合并APK已过，真实双机LAN、非空HDMB及发行未过。
- 上方23:23进度中的 [六类型合同1015013](https://github.com/ybochuan/HealthDesk/blob/10150133290f2c69fe38ac3abed83a0539ee2b26/contracts/health-exchange-p2/COMBINED.md)、f866117独立来源质量、桌面882d548实际冻结旧R0拒绝新类型与只读对账17、ed4adf0内存SQLite13，均保持原证据；三程序独立，H8真实来源/本地加密库及H9新协议/原子回执/恢复待完成，H10实体厂商授权/证明待完。不得把采集回调/接收时钟当可信测量事件，不扩旧R0、不能以统一合成合同代替新真实跨端或生产ACK。D6 main仍f0fdf66且CI#29已绿，CI拆分 #30 Release红与1f2d874独立profile oracle27/27不等于正式Release修复复验；未另触发CI。
- M8静态报告仍只限定9件APK、54/54 ELF+ZIP16静态，当前合法同pkg同签名递增的升级对、非空备份/HDMB保全及恢复、实体ARM64/硬件密钥/断电/双设备等落地门禁独立未验；日用版仍不构建或覆盖。M8按已实现-已验范围分批，保留H0–H10原编号和完整计划，不把06未实施、07未接通作为M8已经实现。SD02-A与T01真实Windows/旧EXE/完整schema/备份的待验保持，不本轮扩大。下一次只基于 PR #19 实际完成结果、新冻结普通/M4/M6/M7补页、M8独立验收或获授权的真实跨端证据更新，不自动合入 main 或触发额外CI。**本次仅进度文档追加，原历史、红灯、代码、构件、M1–M4 PR 与未推本机夹具保持原样。**


## 2026-12-28 23:23 · D6、P5 M5/M6/M7 与统一接入结项交接（最新快照，23:25 补记构建）

- **范围和状态：** 以独立 Android 最终候选源码 `73f7559f20fea5a2fbc9ec20189d11f1312f6fd0` 为本记录父提交；桌面 main、统一来源、跨端合同、运动桌面 SD02、Android App 各是独立验证线。桌面端、采集端和手机端各自独立程序/数据库，统一指标、原始来源、授权及交换契约，不强迫依赖手机或共享库。下方所有历史段保持原文；历史的“暂停／未合并／失败”是对应当时证据。当前可以收口**已冻结合成开发范围**，不宣称原 M5/M6/M7 全量功能、最终构件运行、真实健康设备、生产同步或正式发布已通过。用户已明确日用版先不构建；不启动新的远端 CI，不调用 Codex，不改 main。

- **D6 桌面更新：** main `f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88` 已合并，真实 [main CI #29](https://github.com/ybochuan/HealthDesk/actions/runs/52300873219) success。D6 原冻结 `4f93ae7571f1ae2f76b684a51c7b81011d5f9366` 的 [Hyper-V 来宾 R2 实测](https://github.com/ybochuan/HealthDesk/blob/f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88/docs/quality/d6-guest-r2-actual-20261228.md)：实际 0.1.2→0.1.3 正确签名包下载、确认、安装、自动重启和再查已最新版通过，篡改下载完整拒绝；合并前默认Rust lib 675通过/4既定忽略、Web420/420、浏览器46/46通过。来宾更新主流程已验完，可保留独立更新候选与隔离检查点；真实合成档案升级前后逐项对账、回滚、退出时测试证书/hosts/key清理逐项补证与原 C01–C14 其余项仍待，不把热更新主链通过等同正式发布。

- **CI 加速与 Release：** 独立 `1b9a9371e78053f53569437070b75efff8af13e7` 五路 [PR #18 / run #30](https://github.com/ybochuan/HealthDesk/actions/runs/52310355969) 快检、web-contract、rust-default、candidate-isolated、candidate-p4 均 success；release-verify 的真正 zero-feature Release lib 672通过/3失败/4忽略，聚合 verify 正确 failed，链接/OCR/provenance/隔离烟测未执行。新 [test-only 修正 1f2d874](https://github.com/ybochuan/HealthDesk/blob/1f2d874590b91bb3e28c2418a8c5f5b692f262d8/docs/quality/main-ci-release-commercial-fixture-profile-20261228.md) 保持商业天气 Release 禁用，原Debug正向夹具正文/门禁保留并补Release拒绝，独立 profile oracle 8组27/27；**尚未重跑真实 Windows Release 或新五路聚合**，不以 #29 或本机oracle替代；暂不触发 CI，待负责人批准新准确冻结SHA一次完整复验。

- **Android M5/M6/M7 最终冻结：** 历史组合 cf7d6b 构建及原生证据绑定其原签名；`80098c9371e8cc95da138b5524d90f2cf74ca9e0` 修复M5HC Compose D8，`87c34938389abf10dc8d9d846d75722a2c343a1b` 与 M6 test-only `6219fac51f50d61d4f562aa110eee43cbe1b0722` 双父组成，`b860c3ea875f04a6625ca531ddfe22666f43a3bf` 加M5官方冷机双页守卫，`73f7559f20fea5a2fbc9ec20189d11f1312f6fd0` 仅2个测试守卫与说明3文件变更（两并发测试采用公开只读 UiAutomation 不注册 Accessibility 服务；未改变产品代码、真实权限、SDK业务读写或原测试断言）。见 [合成整合](docs/P5-M567-final-synthetic-acceptance-composition-20261228.md) · [最终 M5 SDK 专用守卫](docs/P5-M567-final-M5-SDK-cold-guard-20261228.md)。H0–H10 独立 [结项矩阵与状态快照84b16e9](https://github.com/ybochuan/HealthDesk/blob/84b16e9d6135f105f6b4357893c897e6e4323d69/docs/quality/p5-m5-m6-m7-unified-handoff-matrix-20261228.md) 为稍早源冻结记录；此处增记73f及构建实际进展，不把候选自身测试修改当成新产品功能。

  - b860 责任人已确认严格离线六件真实 APK 构建、官方aapt、同签及ZIP对齐通过；原 `final-frozen-apks.json` SHA256 `15af02b6cc9eaaf5758e71e3f887c42cd5477ab208fbd34149d8d7614ce7b50b`。23:23 时73f只重编M5 AndroidTest/合成writer进行中；**23:25补记**：实际47/47构建任务执行 exit0，b860原App的 compile-classes.jar 对比426/426条目逐摘要完全一致且App SHA不变，替换的是测试件；新16KB writer独立合成签名且只有三项WRITE。最新本机冻结的 `final-ready-pairs.json` SHA256 `dc9a30a434532da8bca1114ac069a2c988b36cd678e131ac872a410cff4b7ef3`。以下是责任人报告实际构件SHA256（构建成功、未等于全套安装运行通过），签名/权限/安装回读按该清单验收：

|隔离模式|App SHA256|当前 AndroidTest SHA256|
|---|---|---|
|M5HC（App b860；Test 73f）|`615b07d02764ac61e08b069580b7be5a7777d1d1b78e53b50bf61039d2ae261f`|`a24dc071552f7a7f483d8b3bf9504cc7593ce1a48f961dd3495658b5b75c7e72`|
|M6（b860同一冻结）|`8dd607a8708cb38f54fd139f151cf9d530b73142f9e31f88b1918d1dc90e7447`|`50d8d6be6f58b424485f83e6e68d563c7f7bc51629919782f9878d479448136a`|
|M7（b860同一冻结）|`b254b708f5f2b3dfbae4c2b51692096045718957b618aa67b61f0221683d9146`|`3f9f89565aeeecda91177d3a1ec53f75db88861e01c4886efd5ff55c873b0eb7`|

  - 六件共同签名证书SHA256 `383e6028f52b970ba0308c3377861bf816a30cc01b96a093f510a7a2fc6b02f4`；M5旧b860 Test `e7be137cd1a2b0bc22eff3870e98c7904de8fc23fd0bd5c1d6815b439aad3332` 明确保留历史不参与最新验机。73f新16KB writer SHA `0420b1014a760d724d498ff377e82b3a0d3579e7b1ccf9b248bf93283839a997`；4KB仍用原冻结writer `3aba131860c46cc6692f8fdf969e79ed03a6a37c8a3812050fecdb37d2346561`，不得混用或访问真实用户签名。最终三lane新对应APK还在专用验机排队/运行，最新真实Android本机通过结果须另补。

- **M5（HC，H4）：** [U1旧冻源正常UI授权](https://github.com/ybochuan/HealthDesk/blob/fa9a3758ddeb101a30a49ec6a5fd0c4037d793af/docs/P5-M5-05e-HC-U1-cold-evidence-20261228.md) `b7f4226` 的4KB官方冷合成SDK mode=all 1/1真实通过，writer优先级在seed前公开可见、105→104+墓碑、step gap0，原0/1234仍两个 source-incomplete REVIEW，不发布有效步数；之前两次pm grant冷RED保留，不推断每次旧根因已证。旧组合cf7d6b/caf9db2 的16KB实际SQLCipher事实19/19是另一冻结合成证据，不是最新SDK通过。今73f测试构建已绿，**新4/16KB冷SDK及受影响原生组运行尚未取得结论**；按 `p0/hc05e/hc_final_ui_grant_probe.py` 绑定 source/tree、APK/test/writer、签名和官方API36专用AVD，用公开UI正常合成授权/见证优先级，保留一次initial/delta、真实撤权、缺测/零/待核对，不补值/不重试seed。

- **M6（日常任务，H5）：** 旧6fc317e双页与06e四项手录、06a睡眠/运动身体尺寸的独立合成成果保留；cf7旧组合16KB实际native 17/17，前台RED（不回填）。新 [同签4KB复查诊断6b5837d](https://github.com/ybochuan/HealthDesk/blob/6b5837da65363652493db274e12bc443945328d5/docs/P5-M6-诊断前台4KB同签名实跑.md) 原b1eda4f App+6219fac Test，443/443编译条目相同；真实系统解锁/成员认证，实际JUnit 1/1及32/32诊断阶段（不是32个测试），四次明确Save各一次。当前 b860 App/test 已构建，最终两页实际原生17、前台及A/B/A/业务界面熄屏后重新授权/适用分屏双语证据仍待；保留原逻辑、原超时和禁止重复保存。06b作息/提醒其余、06b1、06c1–4、06d/d1、06f1–4未全面开发/验收，不宣称原M6全结项。

- **M7（BLE与同步，H2/H6）：** 旧cf7组合16KB原撤权4/4+前台5/5已归档（本机责任人报告，绑定原构件）；新版7撤权 JVM 通过，独立 test-only [6f41b29](https://github.com/ybochuan/HealthDesk/blob/6f41b292ce846b64938a1e43e0f95cc62663f7dd/docs/P5-M7-scope-closeout-20261228.md) 最终验机guard纯Python5/5，最新真实4KB/16KB各7撤权+5前台仍待 `p0/verify_m7_final_fixture.py`。真实 M7 平台 `c09f31fdcba16e0a6f4e9c61a1c0d2a5cfb80812` API36 缺 attempt-bound 原GATT加密证明，禁止启真实BLE，不能用bond/广播、合成帧或接收时刻冒充可信设备身份/测量时间。真实07a/F5仪器、07b双桌面、07c原手录体重以外业务联动、07d逐域同步仍未完成。

- **统一接入三端承接（H1/H8/H9/H10）：** 独立 [六类型1015013](https://github.com/ybochuan/HealthDesk/blob/10150133290f2c69fe38ac3abed83a0539ee2b26/contracts/health-exchange-p2/COMBINED.md) Kotlin/Rust 血压/血氧/体脂各107、体温/心率/血糖各126、P1各92及P1b17+5/R0全绿；[f866117](https://github.com/ybochuan/HealthDesk/blob/f86611719c006665aa76f2d3c4000604153ae2de/mobile/health-source/CombinedQualityReview.md) 新来源/HRS/时间组合独立JVM37、冻结SQL12、M7承接8和旧Kotlin/R0过；34组输出不冒充测试数，Rust非本轮重跑。[桌面882d548](https://github.com/ybochuan/HealthDesk/blob/882d548e14ddd4b3031a0cf38870a38db00dc416/contracts/health-exchange-p2/desktop-handoff/README.md) 实际旧R0解析/投影+合成只读对账17 Rust，[ed4adf0](https://github.com/ybochuan/HealthDesk/blob/ed4adf0199c2ce5ae9242f03644d8a9e0f3437cc/contracts/health-exchange-p2/desktop-handoff/atomic-review/README.md) 两个内存SQLite真实原子13/13、故障/撤权/恢复隔离。后两者不是实际新typed SQLCipher入库、native事务或跨端ACK；R2目标预留不是回执、不与成员库跨库原子，新的设备/APP/运动来源/样本/Session不可混入旧R0 v1，真实生产发送关闭。华为/国行OPPO/荣耀/行者/iGPSPORT等仍按真实型号、地区、官方接口许可与实际验证逐项开放。

- **M8 与 SD02 后续：** M8 负责人本地独立文档 `484cd1a76ae3a538e5176040c5e7fe0d07e8090a`（尚待远端归档）静态9件旧/当前Debug Apk、实际54/54 ELF/ZIP 16KiB 对齐；不是安装或真实运行结果，80098普通构件缺失，同包versionCode3不同签名没有可用升级对，非空HDMB/保全及真实同包同签递增升级待验。M8按所选已完成能力逐批08a–08e签名、升级、数据保留、Windows同源复验、隐私/可访问性/性能、T01–T11和SBOM/许可，不替代06/07未实施功能。SD02保持独立：[SD02-A 4a264f7](https://github.com/ybochuan/HealthDesk/blob/4a264f70f78c092baa9a9509d1561e4ea4c953e5/docs/sport/sd02a-win.md) Windows合成守卫11/11+contract3/3；[T01 2518352](https://github.com/ybochuan/HealthDesk/blob/2518352212ec5e0c0941e72a15eb86c5c0161a16/docs/sport/sd02-t01-tx-helper-evidence.md) 云端旧Activity/TCX事务片段SQLite/SQLCipher探针及故障RED→GREEN，完整真实Windows member测试尚未跑。候选接线、旧EXE拒写/兼容marker审批（+3200未批准）、真实 sport事件域/备份恢复与全应用仍待；不宣称FIT已接或合入main。

- **下一次更新（仅实际证据）：** 先由现有验机代理继续73f最终M5/M6/M7专用合成4/16KB链路，严格提交SHA/tree、两安装件SHA、实际 signer、设备页/非兼容状态、真实用例与退出码；失败记录RED并保持该功能关闭，不为收尾放行错构件或跳过测试。随后补写一条最新验收结果，未通过独立生产门禁不勾销原完整M5/M6/M7；待授权择期做桌面 Release 真实复验、SD02真实Windows T01及M8同源签名升级/非空保全。**本次仅 PROGRESS.md 记录，旧历史完整保留，无产品修改或运行操作。**


## 2026-12-28 · P5 M5/M6/M7 independent source composition

Historical sections below remain source-specific evidence. This candidate supersedes none of their frozen APKs. Only ordinary all-off or one isolated application experiment at a time is permitted; no real health/BLE/phone/session authorization, distribution, daily install, or main merge. M7 API36 activation remains detached and disabled. See docs/P5-M567-composition-candidate-20261228.md.

## 2026-12-28 · P5 M5-05e 接续夜间暂停（WIP）

Codex基线1f0d3c9；接手保留11项有效变更，build5真实77任务通过、旧round4即时Aggregate失败仍留、seeded4旧构件通过；本机独立合成AVD实际复验52/52（49已有＋3新增ledger）+系统拒权1/1；新增 SDK 未知删除早于旧值迟到的真实 RED expected0/actual1，尚未产品修复。以[接续清单](docs/P5-M5-05e-接续记录.md)为明日恢复点（墓碑/跨日不造无记录/SDK版本身份/权限围栏，之后实际合成平台及完整隔离回归）；用户要求今晚暂停。只保留独立开发WIP，不宣称05e关闭，不触及个人设备真实数据或main。

## 2026-12-27 · P5 M5 真机准备独立验收（非真实HC）

从05d冻结29f98dd独立 feat/p5-m5-device-readiness 产品 d788fc4148c01a5f9e844ee68b1984c4ee40aef0；新独立 .m5readiness Debug唯一准备入口、无真实健康权限/网络/账户/传感器读、同签名无冲突首次安装，不覆盖原包。API36 x86_64 4KB AVD实际54/54（13.043s）及UI合成6/6，公共manager存在/U ext17/step feature缺失→原生步数前提ABSENT。用户PLP120 API37 ARM64 4KB实机54/54（9.3s）及UI6/6，真实启动338ms、manager存在/U ext22/step feature存在→仅前提PRESENT；无真实HC调用/授权/健康数据，准备包已停止且独立保留。45/45 Kotlin、两准备包（x86/ARM64）严格离线构建+lint0/7+实际APK权限/ABI/签名/唯一launcher；旧普通/M4/M5三包负控、非法组合/release禁用、R0/P5均过。证据见 [独立真机准备验收](docs/P5-M5-真机准备隔离验收.md)。此为公开平台可用前提与真机合成原生底座，**非API36物理真机/16KB/真实HC或正式采集验收**。真实AndroidX SDK/适配与真实授权待另行批准；未改原M5、M6、main或日用，未推/合/M7。

## 2026-12-27 · P5 M5-05d · 合成整日步数（本地合成收口）

独立 feat/p5-m5-05d 产品源码最终 b9e30a684f5941bfa27aea26fbf2da52d1adf0c7，基线0f22a7f。纯规则45/45（3组桌面R0日步数golden）；真实API36 x86_64 4KB SQLCipher 15步数+9睡眠24/24，完整Native按真实系统凭据51+19+9=79/79。独立审查真实RED→GREEN修复今日错误标记/未知区及伪日期脱敏、待核高版本对旧/同版普通值或删除围栏、步数及睡眠扩窗同原头双计、来源不完整/不可证独立核对。中英文实际05d、英文05c、中文05b均过，普通/M4/M5严格离线构建、lint各0 errors/7 warnings、三包aapt/DEX、互斥开关/实验Release禁用、P5/R0静态均过；仅同签名合成M5保留数据安装、AVD设置已还原。早期13264d5的77/77及全部四组UI证据与原失败日志保留，最终验收详见 [05d实施与验收](docs/P5-M5-05d-v1.5本地验收.md)。M5-05a–05d本地合成阶段闭环，真实HC/真机/ARM64/16KB/正式来源及发行独立留待；原05c/M6/main/日用未改、未合并/推送、未启M7。

## 2026-12-27 · P5 M5-05c · 合成系统睡眠（独立候选）

独立 feat/p5-m5-05c 产品源码冻结 2f1592aa7aa0b43c19906b9f5fbf392e0b700fe9，共享契约 ae63767（醒来当地日、半开区间、分期、跨度/已知/净睡眠，06a可独立消费）。合成来源分页与变化、复扫、SQLCipher原始身份/修订、重叠待核对、成员/逐类权限及原租约围栏、双语 Compose 已验。JVM 38/38、SQLCipher新增05c 8/8，完整原生首次30秒Keystore窗导致2条拒绝（保留失败），重新实 auth 两组54+9=63/63；实际API36 4KB x86_64 中英文睡眠与05b四组UI回归通过，三包严格离线构建/lint 0 error/7 warning、权限/DEX/双开关/M5 release隔离与R0/P5静态通过。详情和封包哈希见 [05c 实施与验收](docs/P5-M5-05c-v1.5本地验收.md)。05c仅本地合成通过，真实HC/16KB物理设备/ARM64/正式传输及发行独立留待；main、原05b/M6、日用未改；05d/M7未启动。

## 2026-12-28 · P5 M6-06a 睡眠、运动与身体尺寸合成整合

本地独立 feat/p5-m6-06a，从睡眠冻结 ae4386b 接续；产品 f072b15d6473974428fd8b9a69ebe034c26f7c30，运动/尺寸新增本地手录、原始时段/跨午夜、日历趋势、密钥域内修订及可选首页。最终同一安装 APK 原生44/44、运动真实前台1/1、Dot 补验睡眠及06e真实前台各1/1；真实分屏 A/B/A、中文深色窄窗通过且设置恢复；lint 0错误/7警告、R0/P5通过，普通/M6实际包隔离通过，M4/M5冻结构件复验（非重编）。[详细证据](docs/P5-M6-06a-运动身体尺寸验收.md)。仅合成候选，不表示全 M6、人体图触控标注、实体/ARM64/16KB、非空备份或实际跨端/发行完成；仅按用户最终授权提交并推送独立候选，不合、不启动后续。

## 2026-12-27 · P5 M6-06a 手录睡眠独立候选

从 06e 冻结 2610e69 分支开发夜间/小睡手录，复用共享 03f0aad。已完成成员加密修订、醒来日与 7/30/90 天视图、首页可选和双语界面。产品 f480232：合成 AVD 原生全套 38/38、真实前台 1/1、A/B/A 系统分屏、中文 332dp 深色、四包隔离与离线契约 37/37 通过；其他证据与未验边界以[专项证据](docs/P5-M6-06a-手录睡眠验收.md)为准。不等于整个 06a 或 M6 完成。

## 2026-12-27 · P5 M6-06e 四项手录，独立合成验收通过

`feat/p5-m6` 基于 05b 分屏修复 `47ec203`，产品冻结 `c1972bdb3444155e5c38a78dc15182167e09fef4`。血压双值、脉搏、血糖、体温的手录、修订、作废/恢复、日历/趋势、首页可选卡及快捷录入完成合成闭环。Android 36/36＋实际前台交互 1/1、契约 32/32、P5 50 项及 R0 通过；默认/M4/M5/M6 四包严格离线构建、Lint 零错误及实际 manifest/DEX 隔离通过。Dot 接力真实上下分屏 A/B/A，B 空记录、A 重开历史原读数一致；中文 332dp 深色记录/日历/快捷入口通过，恢复模拟器设置。两处失败定位于验收脚本滚动方向和裁剪按钮命中，未修改产品认证。详见 [06e 本地验收](docs/P5-M6-06e-v1.5本地验收.md)。不推送、不合 main、不启动真实 HC/网络/M7，实体与发行独立验收。

## P5 M7 · 云端合成设备适配候选

- 从冻结 `fc9ba99` 独立开发，代码与测试 `31b64ea`。显式 `-Pm7Lab=true` 下验证设备就绪与成员代次、配对及加密、失密后的手动重配和单次连接关闭，锁外清理期间撤权可阻止原帧与预览交付。JDK 17 严格离线 Gradle 实跑 M7 47/47（原 30 + 新 17）、contract 45/45。默认项目列表与负控通过，云端缺 Android SDK，未验 APK、真机及原矩阵 07a–07d。见 [合成适配复核、限制与回退](docs/P5-M7-合成设备适配云端复核.md)。

## 2026-12-28 · M7 云端合成所有者仲裁

- 基于独立已推送 `c4f063f`，仅在 `-Pm7Lab=true` JVM 模块新增进程级合成 owner、四方前台和连续事件/epoch 围栏、单设备授权与旧回调隔离。云端实际 Kotlin/JUnit 30/30（原21＋新增9），独立复跑亦30/30；锁定依赖哈希及单调时钟回退 RED/GREEN 保留。见 [云端候选验收](docs/P5-M7-合成所有者仲裁云端复核.md)。不改变原共享契约/默认 APK；未重新构建 Gradle/Android SDK 或验证真实 BLE、真实全局装配/权限、设备/传输及发行。独立云端候选，不合 main。

## 2026-12-28 · P5 M7 标准 BLE 合成候选

- 独立 feat/p5-m7，从 05d `29f98dd` 至 `11e3c8e`。实现合成外设与本人单次授权、四类 SIG 帧解析、重放与失权隔离。复审修正撤权后原帧读取和超时重新发现。严格离线 JVM M7 21/21、共享契约 45/45，默认 Debug 构建、权限与六个 DEX 隔离及 P5 计划检查通过。见 [完整 SHA、构件、命令与未验项](docs/P5-M7-BLE合成验收.md)。未接 Android 蓝牙或真实设备，原 07b–07d 双桌面与业务同步未验，待统一审核整合。

## 2026-12-27 · P5 M5-05b 分屏重新认证修复（独立合成验收通过）

用户明确授权仅修 05b 分屏认证；独立 `fix/p5-split-auth-20261227`，源 `9263c45cbd4cd21d59ff7c9b4f972b366c5fffea`，与 `d679784` 原 M5 隔离。实际 Android16 活跃 05b→上下分屏锁定，未获原生信号禁用并双语解释；用户切邻窗返回后真实系统凭据两侧 A-B-A 共六次、取消2次、错误拒绝1次、真实失焦撤销/成员和授权隔离全过。普通全屏 M1凭据/M2记录导航/05b三页合成来源与B拒绝通过。Kotlin 32/32，实际新鲜凭据前置后的 Android native 55/55（原无认证时8条 Keystore 拒绝保留），默认/M4/M5 严格离线构建+Lint 0 error、实际权限/DEX隔离通过、R0/P5静态通过。未推/合并/日用/冻结修改/继续06e，准确证据及系统信号未齐的手动切窗恢复说明见 [专项验收](docs/P5-M5-05b-split-auth-fix-20261227.md)。真机/真实HC/实际厂商分屏/ARM64/16KB本次专项仍独立验收。

## 2026-12-27 · P5 M5-05b 合成体重来源，分屏内认证待验

本地 feat/p5-m5，05a 交接 4506240 → 产品 `2c3219b7afb28d99f25526418279a05e24f2cecd`。仅本人逐类前台模拟，先 token、窗口分页、补变化；成员 Room/SQLCipher 独立来源事件、待核对、删除与检查点同页提交。三轮独立复核发现的问题均有 RED 与回归。API36 instrumentation **40/40**，Gradle :contract:test **30/30**，三套严格离线 assembleDebug / assembleDebugAndroidTest / lintDebug 以及逐包 aapt、DEX 通过，python -B p0/verify_p5_plan.py 50 项、verify_mobile_contract.py 通过。

真实模拟器 Compose 英文 A/B/A 与重启、中文宽屏深色和小屏浅色通过。已授权页面转分屏返回锁定页，**分屏内重新解锁未观察到系统凭据框**，未绕过，仍需专项。完整命令、产品哈希、失败复验及证据见 [05b 本地验收](docs/P5-M5-05b-v1.5本地验收.md)。无真实 HC、后台、传输、生产来源、远端 CI 或日用变更。按指令先汇报，待授权后从冻结共同基线另开 M6 工作树做 06e。

## 2026-12-27 · P5 M5-05a 合成能力/授权冻结，后续暂停

独立 feat/p5-m5 基于 M4 61d85c9；产品源码冻结 `6a56fa1dd47fc748b3f3a3395356630d19e5b94b`。05a仅模拟 Health Connect 能力/逐类显式权限、本人A/代录B零供方调用、原生 lease+供方原子快照/代次CAS及撤权拒旧、30天首次批准历史边界；无真实HC SDK/权限/数据、联网/上传/后台/回写/生产来源。API36 x86_64 4KB 实际 instrumentation 26/26（HC11+Outbox9+Weight4+Home2），最终实际Compose A/B/A及重启全轮 exit0，独立审查三个竞态真实RED→GREEN且无阻断。共享契约30/30、P5静态50、R0向量通过；默认、M4、M5三套严格离线构建/Lint均成功并实测权限/DEX隔离、双开关互斥、实验release禁用。默认/M4未安装。按用户最新指令至此暂停，05b–d、M6未启动，未推送/合主线/更新日用。详见 [05a本地验收与Codex接力](docs/P5-M5-05a-v1.5本地验收与交接.md)；真实M4/HC/真机/正式发行门禁继续独立保留。

## 2026-12-27 · P5 M4 原配对丢包与稳定原绑定跨窗候选

本地 feat/p5-m4 源 `2b12c31`、`6beaa5d`：实际 native Complete 200 已提交后包装层丢包、Android 明确原配对一次恢复前零上传；稳定加密 Room v6 锚点将短窗口与原授权/原批身份分离，原同窗和新窗才允许精确原批查询，不自动重配/上传/跟随代次；旧 v4/v5 不追认授权。最新 Android API36 instrumentation 17/17、Rust 默认与显式 R3 各 6/6、严格离线构建及 lint 0错误/8警告。两次前台复验定位错误合成播种日期并修复实际输入核对（业务约束不变）；最终实际 A/B Compose 全轮 exit 0：A 真200丢包、原窗口关闭、新端口、B 拒绝同定位/A 仅原 Renew+Lookup，B 合法202 Pending 后同窗原批核对；原生精确回执与重新登录成员隔离、实际 AVD 默认网络变化/过期/撤权均通过，权限及网络恢复。普通 APK manifest/DEX 无实验网络入口。仍保留正式信任、真实LAN/双机、物理折叠/分屏、在途撤权、持续许可/正式发行等独立门禁。见 [M4 本地验收](docs/P5-M4-v1.5本地验收.md)。仅本机隔离分支，未合主线、未推送、未更新日用、未启动 M5。

## 2026-12-27 · P5 M4 前台双槽合成候选验收

冻结 `eb8d441cb0ba9301ca10aa58ece16d6a897b211d`（feat/p5-m4 本机）。独立 M4 合成 APK 实际 M1 系统口令、M2 体重、权限弹窗拒/允许、预览及取消零 socket、逻辑窗口缩放及正常锁切 A-B-A、B 同配对号手动继续 202 Pending、两槽一次发送、真实进程重启后只查原批、两端回执一致与成员隔离均已通过；实际 AVD 默认网络链路变化使旧预览作废且零 socket；过期邀请拒绝，撤权后离线本机状态入口可达，模拟网络及权限均恢复。Room v5 原范围摘要与离线原批核对，旧记录不继承新授权。Kotlin 28/28、API36 定向 13/13、默认 APK manifest+DEX 隔离、lint 0错误/8警告；原生默认/显式各4/4。仍缺真实双机/私网、相机二维码、真实桌面批准、物理折叠/分屏/在途撤权及旧长期绑定超窗查回，未宣布 M4 全闭或开始 M5。准确 SHA、命令及失败日志说明见 [M4 本地验收](docs/P5-M4-v1.5本地验收.md)。未推送/合主线，未替换日用版。


## 2026-12-27 · P5 M4 04d 双槽实验交接

仅在 feat/p5-m4 本机验证。Windows Rust 接收器 × Android 16 单 AVD：A 本人/B 代录各自使用不可导出密钥提交手录体重，丢 202 后只查原批，重登后不串成员。API36 系统局域网兼容开关完成拒绝、允许、撤回，已恢复。前端 420/420、Kotlin 26/26、发件箱 5/5；M4 尚未完成前台确认、折展或真实双机验收。未合主线、未启动 M5。分批提交、二进制哈希、精准命令与逐项剩余见 [M4 本地验收](docs/P5-M4-v1.5本地验收.md)。

## 2026-12-27 · P5 M3 03a–03e 本地候选验收

- feat/p5-desktop-m3 基线 16c6bdf，产品冻结 da7d3c2。手录体重按 R3 授权待审，原值与回执同事务写来源账本，旧版拒写，新身份恢复不复活信任。当前成员本地只读核对支持全未变和撤权后核对。默认无新增核对 IPC，无真实配对或监听。
- npm test 420/420、build、浏览器 46/46、cargo test --locked --manifest-path p1/core/Cargo.toml --lib --bins 默认与 mobile-r3-candidate 各 675+54 通过、各 4 忽略。WebView2 双构建 M3、V2、R2 与家庭备份通过。旧版独立 SQLCipher 拒写 2/2。[命令、SHA、失败复验和门槛](docs/P5-M3-v1.5本地验收.md)。
- 待用户确认推送与合并。未更新日用版，未改 Android，未启动 M4。保留真实设备、物理 OS、非空 HDMB、远端 CI 及发行门槛。

## 2026-12-27 · P5 M3 03e 按当前成员原分区核对冻结批次

- 独立候选，合成验证与剩余门槛见 [M3 本地验收](docs/P5-M3-v1.5本地验收.md)。未开放真实传输。


## 2026-12-27 · P5 M3 03d 为账户与成员历史加兼容标记并验证恢复

- 独立候选，合成验证与剩余门槛见 [M3 本地验收](docs/P5-M3-v1.5本地验收.md)。未开放真实传输。


## 2026-12-27 · P5 M3 03c 完善家庭范围与成员待审状态

- 独立候选，合成验证与剩余门槛见 [M3 本地验收](docs/P5-M3-v1.5本地验收.md)。未开放真实传输。


## 2026-12-27 · P5 M3 03b 复用 R3 成员确认与原子回执

- 独立候选，合成验证与剩余门槛见 [M3 本地验收](docs/P5-M3-v1.5本地验收.md)。未开放真实传输。


## 2026-12-27 · P5 M3 03a 登记 Android 手录体重并隔离离线策略

- 独立候选，合成验证与剩余门槛见 [M3 本地验收](docs/P5-M3-v1.5本地验收.md)。未开放真实传输。


## 2026-12-27 · G2 前两批修补已合并（main 50fa6d0）

- PR #12（GAP-02 私密 preview/测试 hook 编译隔离 + R3 编译隔离）已 squash 合并，main `8cd8c7b`，PR CI run 52034117560 全绿。handler 总数仍 235，无属性 204→172、cfg 门控 31→63；运行时拒绝矩阵、release profile 与物理验收仍未验证，不宣称 GAP-02/GAP-07 整体关闭。
- PR #13（GAP-03/18 CI 补门禁 + GAP-16）已 squash 合并，main `50fa6d0`，PR CI run 52046479602 全绿（57m43s）：46 套浏览器脚本动态发现全量、0 豁免，Q 映射与 V2 检查入 CI，actions 升级消 Node20 warning，private/R3/sexual-health 单 feature 编译检查通过，设置中心 candidateExtensions.p4 对齐断言生效。
- 下一步候选：GAP-01 Release 封包（先设计 Release 可用隔离数据根/smoke 方式）。全部修补合入后仍须对最终冻结 SHA 触发完整主线 CI 并绑定 headSha/tree（GAP-04）；物理 Windows、签名、供应商许可、P5 与正式发行门槛不变。
- 以下两条为合并前候选记录，保留原文，状态以本条为准。

## 2026-12-27 · G2 第二批修补候选（GAP-03/18 CI 补门禁 + GAP-16，未合并）

- 在独立分支 `audit/gap03-ci-gates` 实施：main CI 浏览器脚本改为动态发现全量 46 套（显式豁免表为空，含发现/豁免/实跑不变量与 46 下限守卫，新增脚本默认入 CI）；Q 映射检查与 V2 检查入 CI，paths 补 `docs/quality/q1-q8-evidence-map.*`、检查脚本与 `design/v2/**`；checkout/setup-node 升至 v7.0.1/v7.2.0（SHA 固定）消 Node20 warning；候选编译检查前移并追加 private/R3/sexual-health 单 feature 检查；设置中心补 candidateExtensions.p4 对齐断言（变异 RED 已验证）；browser-test-inventory 刷新至 46 套。
- 本条为候选记录：尚未合并 main，待 PR CI 与复核；新增 13 套脚本首次入 CI 的 Windows 环境假设待实测，不宣称 GAP-03/16/18 已关闭。

## 2026-12-27 · G2 第一批修补候选（GAP-02 + R3 编译隔离，未合并）

- 按 docs/37 §4.2 方案 R-B 与 G0/G1 审查修正，在独立分支 `audit/gap02-r3-isolation` 实施：新增非默认 feature `private-space-candidate`，B/C 组 18 个私密业务命令加 feature 编译隔离，D 组 4 个 `private15_test_*` 叠加 `debug_assertions`；A 组 `preview_enabled`/`preview_v15_enabled` 保留常驻但默认包恒 false。R3 的 10 个业务命令加 `#[cfg(feature="mobile-r3-candidate")]`，`device_candidate_enabled` 探测保留常驻。`p1/smoke.cjs` 的 private-space 模式启动前校验 `preview_enabled`，默认包明确 fail 并提示候选编译方式。
- handler 静态计数：总数仍 235；无属性 204 → 172，cfg 门控 31 → 63。同步修正 docs/37 的 IPC 分母（235=204+31）与 §4.7 R3 门控描述。
- 本条为候选记录：尚未合并 main，待 PR CI 与复核；不宣称 GAP-02/GAP-07 已关闭，运行时拒绝矩阵与物理验收仍待验证。

## 2026-12-27 01:40 · 当前主线完整 CI 全绿（手动触发）

- 经用户批准，对 main 提交 efa5d44 手动触发一次完整主线 CI：[51984018762](https://github.com/ybochuan/HealthDesk/actions/runs/51984018762) 已成功完成，总耗时 55m 13s；唯一 job verify 全部 step 成功，包括 Web/合同/浏览器/隔离回归、OCR 模型与 MSVC 准备、默认原生全量回归与构建（含 OCR）、P4 组合候选与 Release check。
- 本次运行未再出现 Windows 凭据环回 storage.failed 导致失败；原完整 CI 51934571794 的失败记录与定向 CI 51944617526 的未复现结论保留不变，根因仍未确定，不宣称已修复。当前 HEAD 无完整主线 CI 全绿记录的缺口已关闭；后续若有代码或 CI 修补合入，仍须对新的冻结 SHA 重新跑完整 CI。
- 唯一注解为 Node.js 20 弃用 warning：actions/checkout 与 actions/setup-node 被强制在 Node.js 24 上运行，非错误，列入后续依赖更新。
- 本条仅更新文档证据，不改变物理 Windows/干净 VM、签名、真实供应商许可、P5 与正式发行等独立门槛。

## 2026-12-27 13:56 · P5 M1/M2 联合巩固（暂停M3）

- 新增3个跨阶段SQLCipher/Keystore合成仪器测试：M1旧空HDMB对M2新域拒绝且旧包字节不变、A恢复拒绝/B新身份隔离；撤权发生在真实事务写入后仍完整回滚、同操作幂等重试；v2非空体重与草稿显式迁移v3原样保留。16KB禁兼容完整21/21，4KB完整21/21，实际系统凭据，严格离线构建成功、生产APK摘要未变。详见 [联合巩固验收](docs/P5-M1-M2-v1.5联合巩固验收.md)。
- 无生产代码改动，无main合并/远端CI/发行。非空HDMB仍明确拒绝，真机、人工与物理门禁待验；按用户决定先暂停M3。

## 2026-12-27 13:43 · P5 M2 本地合成开发候选入库

- 02a–02e 产品与可复用测试本地提交 `ee761d8`；严格离线复构建124 tasks、同源APK摘要及桌面对照再次核实。四类实际编辑器共80轮260次窗口/姿态变化；15分钟空闲锁3/3、双语深色200%字体2/2、真实输入法3/3、真实卡片五尺寸7/7、真实待确认退后台未提交3/3。详见 [M2本地验收](docs/P5-M2-v1.5本地验收.md)；开发候选仅合成数据，未推送、未合main、未发布。
- 独立余项：非空HDMB完整恢复尚不支持（明确拒绝）；真实硬件、物理故障、人工可访问性、未交付多卡真实排序、完整预测返回及真实同步门禁仍待验。不标T01–T11全通过，不开放真实档案。后续M3仅桌面合成契约研发，M4真实配对传输仍需独立审批与验收。

## 2026-12-27 12:19 · P5 M2 接手与首轮真实模拟器验证（未冻结）

- 12:21 补验：16KB 关闭兼容模式读回确认，完整回归 18/18；实测更正/作废/恢复 3/3。窗口专项首次测试入口未出现且回到锁页，继续复现，不计通过。
- 12:25 实际窗口变更：紧凑尺寸保留草稿，大尺寸变化后安全重锁、真实凭据重新打开恢复同一草稿、统计仍只有原1条；20轮完整窗口与折叠专项未通过/待补。
- 12:31 书本折叠通用控件20/20、真实 M2 编辑器20/20（60次姿态，无重锁）；保存实际窗口测试驱动并单轮复验。翻折与完整 resize 继续。
- 12:39 翻折通用/真实20/20，真实60次姿态零重锁；实际卡片置顶/精简、默认预览取消、进程重启草稿、舍弃提交隔离4/4。可调整窗口补验进行中。
- 12:44 16KB重启系统锁屏造成首次 Activity 解析失败，系统真实认证后解决；通用可调整窗口20/20（五种尺寸100次），实际草稿20轮继续。
- 13:38 实际首页卡片五尺寸未提交草稿恢复、保存入口可达、明确放弃后原已提交配置不变7/7；未开放未交付业务卡。
- 13:35 普通手机原始尺寸横竖屏20/20、40次实际旋转、41次含启动授权的重锁恢复均通过；四种窗口形态实际编辑器各20轮，合计80轮260次变化。单个实际卡片配置窗口草稿专项进行中。
- 13:25 中英双语深色200%字号实际草稿与保存控件2/2，实际数字输入法显示/Back收起/草稿保存入口3/3；配置已还原。普通手机横竖屏20轮继续后台。
- 13:21 真实15分钟空闲锁3/3：14m30仍保持草稿，15m15锁定无草稿泄露，重新授权恢复原草稿（exit 0）；未修改时限。
- 13:04 实际可调整窗口20/20轮、五尺寸100次切换、60次安全重锁均恢复同一加密草稿，退出码0；未放宽权限，未宣称T03/T06/T07/T08/T11全部通过，待剩余专项验证。
- 12:48 实际宽矮窗口控件在滚动区下方，修正测试驱动后五种尺寸一轮（3次安全重锁后真实恢复）通过；最终实际20轮在后台执行，独立结果待收。

- M0/M1 基线已本地提交 `b67f28f`，续接未提交 M2 02a–02e；最新严格离线构建 124 项，JVM 16/16、Lint 0 错误/33 警告、共享 104 码/902 摘要/50 项规划、APK ELF/ZIP 通过。桌面合成同源数据对照通过。
- API36 4KB/16KB 完整仪器回归各 18/18（真实系统凭据后）；4KB M2专项 6/6。16KB 飞行模式实际录入、趋势、日历、卡片双入口、隐藏全部、A/B/A 隔离通过；非空 HDMB 空对象路径拒绝，完整非空备份恢复仍待验。见 [M2 本地验收](docs/P5-M2-v1.5本地验收.md)。禁兼容属性、修订 UI、折叠/翻折、竞态及卡片专项等继续验收；未提交 M2，未触动 main 或真实数据。


## 2026-12-27 11:27 · P5 M1 R4 开发候选冻结（用户确认）

- 用户确认先使用现有 Android 16 模拟器，暂不具备真机条件；独立实体门禁不阻断 M2 合成开发。M1 R4 开发候选冻结，保留全部未验证项，禁止宣称正式发布或真实资料开放通过。
- 60 个 Android 源文件与 R4 构建树逐字节一致，两个 APK SHA-256 不变。[开发候选冻结与独立门禁](docs/P5-M1-v1.5本地验收.md) 已登记：实体 ARM64、硬件密钥、真实低空间、物理断电、跨厂商恢复及人工 TalkBack 听辨继续待验；模拟器能补的后续补齐。安全缺陷及合成回归仍为硬阻断。未提交推送、未启动 M2 实现。


## 2026-12-27 11:22 · P5 M1 认证回焦专项修复与回归

- 复现窗口焦点不代表系统 PIN 输入控件已就绪：旧式门控 3/5 成功、2/5 停留在认证窗口且无成功 token 事件。修正合成验收 driver，等待真实启用/聚焦的系统凭据输入框及指定成员可见；复用至中断、分屏、跨机恢复入口。新增单测 4/4。
- 未修改 R4 APK/原生权限或任何认证时限；同一 APK 16KB/4KB AVD 各 10/10（各 5 轮正常与负载），真实分屏 A/B/A 3/3，BACK/HOME 中断锁页及再次授权各 2/2，16KB 容量不足注入 1/1。详见 [M1 验收记录](docs/P5-M1-v1.5本地验收.md)；该复现模式已闭环，不代表所有历史失败已证实同源。
- 规划 50 项、统一码 104 项仍通过。TalkBack 人工听辨、实体 ARM64、硬件密钥、真实低存储、物理断电、跨厂商恢复仍待；不关闭全部 M1 门禁，不进入 M2。本轮仅本地独立合成 AVD，未提交推送或执行远端 CI。


## 2026-12-27 10:28 · P5 M1 卸载与系统凭据失效

- R4 原 APK 在禁兼容 16KB AVD 上卸载重装。私有空间未被系统恢复，系统下载目录的原 HDMB 密文逐字节一致。经应用内凭据和系统文件选择器，错口令、重建重开、防重复确认整链通过。
- 在应用内核对返回键及 Home 中断。移除系统 PIN 后解锁禁用，重新设置 PIN 仍拒绝开启旧空间并提示恢复，原加密库和发布清单 SHA-256 不变。TalkBack 观察到中英系统语音合成与应用标题，逐项人工听辨仍待。
- 规划 50 项、统一错误码 104 项、脚本语法及 APK 摘要复核通过。当前分支保留待验项，未提交推送或进入 M2。详见 [M1 验收记录](docs/P5-M1-v1.5本地验收.md)。

## 2026-12-27 10:12 · P5 M1 续验与修复

- [分批结果与复现方式](docs/P5-M1-v1.5本地验收.md)。补齐隔离模拟器历史记录，包括两种页大小各 9/9、10 点杀进程、超过 15 分钟自动重锁、系统打断认证及上下半折 60 次锁页检查。
- 增加系统凭据返回的单调时钟截止校验、方向键离散选择、主卷加密发布和只读选取恢复的 Debug 空空间原型。真实分屏 A/B/A 3 次返回均锁定，书本姿态 20 轮 60 次、五种窗口 20 轮 100 次输入及选择连续。4KB→16KB 合成密文换机首轮通过，16KB 共享发布 7 点杀进程对账通过，离线系统备份拒绝该包。
- 复跑规划 50 项、R0、HDMB 2/2、统一码表 104 码和 JVM 15/15。未接真实业务或桌面接口。实体设备、物理断电、低空间实测、人工朗读和跨厂商隐私另验，未进入 M2。
- 最终同源 R4 全新目录离线严格构建 93/93，Lint 0 错误 5 警告，902 个制品、ZIP 及两 ABI 的六个 ELF 通过。Debug ea69b1d1，仪器 88d089c5。应用内凭据验证后 4KB 12/12（29.273 秒）、禁兼容 16KB 12/12（105.885 秒）。4KB→16KB 空空间系统选择恢复复跑 1/1（5.402 秒）。之前分组直接验证临时 PIN 的证据以及系统 ANR、授权超时单列。当前不提交推送或启动 M2。

## 2026-12-27 01:27 · P5 v1.5 M1 Android 16 本地合成候选，未关闭全部门禁

- [M1 验收与待验项](docs/P5-M1-v1.5本地验收.md)。feat/p5-android-m0-m1 保留现有工程。三 SDK=36，严格锁、902 个摘要、统一 104 码 Kotlin 生成、Material 3 Adaptive、凭据单租约、Room/SQLCipher 可恢复发布、私有空空间 HDMB 样本和只读能力状态。未改桌面业务。
- 全新目录离线严格 Gradle 93/93 任务执行，Debug 与仪器 APK、Release 源码编译，Lint 0 错误 4 警告，JVM 15/15。Python 规划 50、R0、HDMB 2/2、桌面码表及 Android 静态检查通过。x86_64 和 arm64-v8a ELF / ZIP 对齐通过。
- 同一 Debug 包 d17164a0，API36.0 扩展17 x86_64 4KB 及关闭兼容的 16KB 各 6/6，折叠 AVD 20 轮 60 次锁页核对。16KB 首轮 2 项认证过期，重新验证后优先执行事务并整套通过，未放宽期限。
- G04 交叉姿态和辅助功能、G05 实际多窗口/认证中断、G06 发布点杀进程/低空间和换机等仍待。arm64 实体、36.1 隐私、签名发行单列。未提交推送、未合并或进入 M2，不启用真实数据、敏感权限或网络。

## 2026-12-27 00:36 · Android 16 WHPX 加速验证通过

- 00:18 本机 Hyper-V 已运行，HypervisorPlatform 未启用。经用户 UAC 确认，DISM 启用 WHPX 返回 3010/需重启；用户自行重启，00:30:44 Windows 启动后 Win32_OptionalFeature 两者 InstallState=1，正常本机执行环境 accel-check=0，WHPX 10.0.26300 installed and usable。受限执行环境可能仍报6，需使用正常本机执行上下文核验。
- 保留既有 SDK，复用独立 Command-line Tools 12.0（版本目录，XML 新版本警告未阻断，后续可更新官方工具）。创建 P5 独立 HealthDesk_API36_Pixel7 AVD，ANDROID_AVD_HOME=.p0/android-avds；强制 -accel on、GPU auto、4核3072MiB、无快照，日志 Windows Hypervisor Platform accelerator is operational，冷启动 48.3s，ADB getprop API36/Android16/x86_64、getconf PAGE_SIZE=4096。验证后关闭，未安装健康应用、未接真实数据；真实16KB、arm64、折叠屏和 G02 新 APK 构建仍待。

## 2026-12-27 00:06 · P5 v1.5 冻结 / M0 G01 重定基线

- 用户明确冻结 v1.5；[M0 冻结和验收记录](docs/P5-M0-v1.5冻结与验收.md)包含冻结文件 SHA、00a–00d 实证、权限/错误码映射。R0 共享合成 Python、HDMB 2/2、Kotlin JUnit 7/7、规划和桌面104码26域检查通过；修复已有 Jackson2.18.6 测试锁遗漏，严格离线复跑 5/5。G01 的设计与合成初检通过、无新 APK 或真实权限。
- Android16 Platform 和普通 x86_64 镜像已存在；加速检查 code6，未启动 AVD；G02–G07 仍待。下一步按 v1.5 接续 M1、先复验构建，不做低于16的兼容或测试。未提交、无远端 CI、无日用数据。

## 2026-12-27 · P5 v1.5 架构能力深化

- 源码核对 app/contract Groovy 实际结构、MemberDatabase 单例、Scope 可复制纯 fixture、ReceiptKey Int vs Rust u32、固定 ScaleFixture；[架构边界与契约](docs/P5-Android架构边界与契约深化.md) 明确依赖图、装配、应用级租约、空间发布/schema、三类事务、双端严格 codec 和回执状态机，新增八项 ARCH 子检查挂接原门禁。
- M0 重定基线、接续 M1，不扩业务、不增端点、SDK 三项36不变。此次仅方案/规划校验/协作记录，未改业务实现、未提交、未运行新版构建或远端 CI。 静态复核 50 项任务、12 子门禁、8 ARCH 完整覆盖、9 个反例拒绝、109 处相对文件链接通过。

## 2026-12-26 23:50 · Android 16 v1.4 深化设计与接续重定基线

- 用户确认整合折叠屏、全面屏、会话、加密创建恢复、统一错误码、移动组件主题、权限能力中心、HC/BLE/通知/16KB 与发布质量：[主规范](docs/P5-Android客户端与桌面同步技术规范.md) · [12 项子门禁专项](docs/P5-Android16原生底座深化与验收.md) · [任务映射](docs/p5-android-map.json)。M0 先复核新基线而非重做首轮代码，G01 后接续 M1 G02–G07。旧 APK 只保留历史，Android 16 以下不再开发/测试。
- 此次仅方案、映射、规划检查、协作指南与执行记录；实际 SDK 36 配置保持，新 APK/实机/真实权限均未验，无提交、远端 CI 或产品实现改动。 自审静态验证 50/50 主任务、12/12 子门禁映射、5/5 反例拒绝、88 处相对文件链接通过；方案自评 9.5/10，非产品评分。

## 2026-12-26 23:37 · P5 Android v1.3 仅 Android 16+

- 用户撤回 Android 16 以下开发及测试，采用 [v1.3 规范](docs/P5-Android客户端与桌面同步技术规范.md)、[任务映射](docs/p5-android-map.json)及执行记录。compileSdk/targetSdk/minSdk 均已配置 36；规划一致性检查与 APK 静态门禁同步。不跑旧 API、不下调依赖、旧 API 34 首轮 APK 与合成测试保留原始历史证据。
- Platform 36 与 Google APIs x86_64 镜像安装中，API 36 重编、二轮资源编译复验、真实模拟器和折叠屏待验；不提前计 M0/M1 完成。未提交、不发 CI、不触日用数据。

## 2026-12-26 · P5 M0/M1 首个 Android 离线工程预览

- 独立分支 feat/p5-android-m0-m1，基线 013513c。新增 [Kotlin 工程](mobile/android/settings.gradle)、合成契约与离线加密格式验证、Compose 四入口和 Keystore 自检。规划清单保留定稿时点状态，实际实施进度以本条为准。
- [首轮记录及命令](docs/P5-M0-M1-android.md)：Gradle 离线清理重编 40/40，JUnit 7/7，R0、规划、HDMB 与 APK 检查通过。首次构建缺少新类型，完整重编已解决。未安装、未接真实服务。尚需完成模拟器及真机、状态恢复、加密空间、双栏和备份互操作，不标 M0/M1 整体完成。

## 2026-12-26 · P5 Android v1.1 方案定稿

- [定稿规范](docs/P5-Android客户端与桌面同步技术规范.md)与[任务映射](docs/p5-android-map.json)冻结于 013513c。目标 10/10，保留二轮 9.4 的历史评审，不代替产品验收。明确各阶段停止条件、六项评分依据与版本变更责任。
- python p0/verify_p5_plan.py（50 项任务、30 组归属、235 项注册引用、设置与 B2 等）及 python p0/verify_mobile_contract.py 均通过。离线 HTML 复核 103 处链接引用的本地路径与内部锚点、样例摘要、八图加载、五档页面宽度。M0/M1 尚未执行，真机、真实网络、恢复、签名与发布均未验。

## 2026-12-26 · P5 v1.1 二轮精修（待审）

- [规范](docs/P5-Android客户端与桌面同步技术规范.md)按 M2/M4/M5/M6 分段验 T02；补 HDMB/1 本地发布与恢复、九个上游项目许可和复用决策、模拟与真机矩阵。评审后再启动 M0/M1。
- python p0/verify_p5_plan.py 通过 50 项任务映射，四个临时漏项/重复/错配反例均被拒绝；python p0/verify_mobile_contract.py 通过。二轮 HTML 检查 103 处链接引用（本地路径与页内锚点）、样例摘要、8 图加载、五档宽度无整页溢出。未构建 Android，未验证真实备份、仪器、网络或发布许可。

## 2026-12-26 · P5 Android v1.1 评审稿（仅规划）

- main 013513c 独立工作树。[规范](docs/P5-Android客户端与桌面同步技术规范.md) · [8 组图例](docs/p5-android-gallery.html) · [功能映射](docs/p5-android-map.json)。保留主线归档与 CI 结论。静态盘点 30 组业务与支撑能力、66 项设置、3 项扩展、235 个原生命令注册引用（含测试与候选）。新增 M2-02e / T11、经期与口腔等成员专题、独立私密 B2、仪器准入、备份及失联核对。M4 先真实授权体重链路，未实施。
- 本机 python p0/verify_mobile_contract.py 通过。Python 检查 84 个链接引用的本地路径或锚点、18 项导航、13 卡片、B2 九项、样例 Schema/摘要及 T01–T11。Chrome Playwright 切换八组示意，离线 HTML 五档宽度 320–1440 无整页横向溢出。未做真机或发行验收，未开启监听，方案评分待评审。通过后再启动 M0/M1。

## 2026-12-26 20:24 · 桌面主线收尾归档（定向 CI 结案）

- main 已整合天气/W12、Q8；Apache-2.0 与跨分支资料归档已合入 f2d6f74。原历史条目中的「尚未合并」仅说明记录当时状态，以本条最新状态为准。
- [原完整主线 CI 51934571794](https://github.com/ybochuan/HealthDesk/actions/runs/51934571794) 保持失败：P4 网络 155/156，Windows 凭据环回 storage.failed；后续组合构建/Release 未运行。本机原测试二进制网络组156/156、失败项3/3。
- [一次定向 CI 51944617526](https://github.com/ybochuan/HealthDesk/actions/runs/51944617526) 已结束，前置通过、网络156/156、原失败项3/3；根因未复现，未实施产品修复。详见[诊断结案与证据](docs/quality/windows-credential-diagnosis-20261226.md)。只归档，不合诊断代码/工作流，不重复触发 CI；不宣称原主线已全绿。
- 桌面工程合成候选收口；P5 规划独立，实际手机、物理系统/干净安装、签名、供应商、正式发行及日用覆盖保持独立门槛。

## 2026-12-26 · 最终整合候选 293a855（本机收口）

- 天气2b080c9＋Q8 7b24738两线合并，精确源码293a855dc1df71306e6921b4a3d09cddb03d7e09。Windows 本机 Web417/417、66/66合同、18/18浏览器、默认Rust671+54、组合683+54（各4 ignored，0失败）、Broker106/106，默认/组合原生构建OCR通过。
- 最新真实独立封包772.50s、350110385字节、13探针与7/7成员回读；同包有效合成成员的P6（新增天气默认拒绝）、七日、范围恢复均 exit0。源SHA与后验收据绑定，未运行安装器/未发布/未替换日用。
- [最终工程收尾报告与21项剩余门槛](docs/34-桌面最终工程收尾验收.md) 区分本机通过、物理/授权/签名/真实供应商、P5与主线CI。原48/144证据及评分历史保留；Q8-05.b有直接本机来源证明，不把全部计划评分置绿。main 尚未合并。

## 2026-12-26 · P5 前最终桌面独立整合候选

- 从 `0530743` 分别纳入天气 `2b080c9` 与 Q8 `7b24738`，保留两条独立验收的原始源码绑定、失败及成功记录；当前整合树需重新验收，不以独立候选历史结果代替。新增默认 P6 集中天气 deny-only IPC 负控及 Broker/fixture 持续回归门禁。正式供应商、手机端、物理 Windows、干净 VM、日用安装、签名与发行保持独立，main 不动。
- 整合后本机错误码 104/26 域、P4 85 设计合同与5反例、天气 fixture 21/21（许可0）、48/144历史台账、根级合同 66/66 与 PowerShell AST、Web 417/417、vue-tsc/Vite build 均已实际通过；原生默认/组合/Broker、整合候选的实际封包和独立 P6 等继续待验。

## 2026-12-26 17:48 天气集中服务整合：本机工程候选收口

- 集中天气服务账户 Broker、W12 加密范围备份恢复、WA27/OV3 原生普通导出一体化；旧任意 renderer 导出写入不再保留，普通发布仍限明确类型、当前成员、单次票、源数据版本。合成、默认关闭，不是正式开启。
- Windows 本地完整 Web 417/417、构建、错误码 104/26 域与 P4 设计合同通过；Broker 106/106、Release 库检查通过；默认 Rust 671+54、组合 Rust 683+54（均4个原有 ignored，未冒作通过）。两套 EXE 构建通过。
- 恢复错误分类 RED→GREEN；缺件 storage.failed、损坏/错口令 input.invalid、合法不支持范围 restore.schemaUnsupported，源档/旧包保护。默认 EXE 原生19次精确拒绝、3次失败恢复及1次成功、4份摘要保护通过；七日真实合成回归32行10类、成员切换/恢复对账与16次日历回跳通过。
- 最新组合 EXE 的 W12 和 visit-privacy-native 两个实际 Windows WebView2 合成回归 exit 0。此前18套 P4/设置/交互 browser、S3c 12项与其他本机日志保留；物理 OS、真实供应商/许可/部署与正式发行单列。Q8 独立候选仍验，不合 main 或安装日用。详见 [本机接续证据](docs/p4/weather-final-local.md)。

## 2026-12-26 17:36 接续（本机天气独立候选，进行中）

- Codex 停在 98dd7e4 后接续：原未提交源码和新文件已独立保全；Broker 5 个文件单独本机提交 2664423。补 3 个合成边界后 RED 54 过 5 败，GREEN 106/106、Release --lib、fmt、diff 检查通过。真实供应商调用仍关闭。
- 当前 Web 417/417、vue-tsc/Vite 构建通过；OV3 合成原生定向 4/4、前端定向 5/5；七天隔离真实 WebView2 复跑全脚本 exit 0，原生导出目录独立核对 32 行/10 类、成员隔离与恢复对账。
- 原生范围恢复专项发现损坏加密头的错误码回归：预期 input.invalid、实际 storage.failed。保留失败记录，正在修正错误分类并重编复验；未把先前原生全量日志当作当前源码已绿。Q8 独立候选封包另行进行，正式许可、发行、main 合并与日用安装未执行。
- 详见 [本机接续证据](docs/p4/weather-final-local.md)。

## 2026-12-26 · weather-final 独立整合

[接续证据](docs/p4/weather-final-local.md) · 仅合成候选。受控 Broker 发送与取消按原始 transport nonce 绑定。不得以本轮回环测试作为真实供应商或部署授权。

## 2026-12-26 · Q8 独立候选：真实 Windows 默认构建、封包、P6 通过

- [本机证据与未验边界](docs/quality/q8-windows-default-candidate-20261226.md)：构建源 `8dd7b74`，两项介质只准入本机隔离验收；922 个跟踪文件、275 个 web dist、实际默认 Rust/OCR/NSIS、13 个 WebView2 探针。安装器 349,768,056 B，SHA256 `377b9495…adc5e0f2`，实际 7/7 个内嵌成员独立流式核对一致。
- 真 WebView2 以随机合成账号登录并验证 R3/私密/安全卡/P4/W12/updater 默认关闭，P6 exit 0；根级合同 66/66、Web 399/399。构建清单不回写后续 P6。安装器未运行、日用/真实档案未动、未合主线；干净 VM 安装升级、签名及分发权另验。

## 2026-12-26 · Q8 Windows 介质取证（独立候选，待 Dot 审核）

- [来源、命令、退出码与待验项](docs/quality/q8-windows-media-review.md)。WebView2 固定 WinGet x64 摘要与微软签名通过，ORT 官方归档及两个成员与登记缓存一致。仅修正测试夹具短路径。node --test 定向 37/37、p1 全部根级合同 64/64、Web npm test 399/399，exit 0。
- 新入口拒绝未审介质 exit 1，无发布目录。两锁保留，实际构建、封包、P6、实机与签名待验。

## 2026-12-26 · Q8 默认构建来源与封包准入（独立源码候选）

- [七组实施证据](docs/quality/q8-default-build-provenance-implementation.md)：从49f7784新增单进程默认验证候选入口，确切 Git commit/tree/blob、独立新 target、两锁、Cargo root 零features及实际 artifact、OCR/已知运行时签名和摘要、全部封存输出、同卷无覆盖发布；不接受旧EXE/自报收据，不改历史包/Verify/独立updater，不运行安装程序。真实Windows构建/NSIS/P6/物理/签名/发行许可单列。
- 首次17 RED至17 GREEN；复审新增4及2真实失败修正，最终24新Node测试、新旧44/44、完整Web399/399/Vite20.91s/error-code及P4契约通过；Linux非Windows入口真实exit1且无输出目录。常设CI仅加合成合同与PowerShell AST校验，未运行Windows或完整远端CI。原证据分母、最终评分及D6授权不变。

## 2026-12-26 · 桌面专项主线收尾与候选交接（16:10 北京时间）

- PR #11 精确候选 9a9bbce6f84ed28946d5d5086bd1787faf70ab97 已合入 main 7eb372d2be82e39308937abdeaf8615653e16032；合并后与候选零文件差异，D:\HealthDesk 已安全快进至同一产品树，保留原未跟踪附件。PR [51908024722](https://github.com/ybochuan/HealthDesk/actions/runs/51908024722) 与合后 main [51914175473](https://github.com/ybochuan/HealthDesk/actions/runs/51914175473) 全步骤 success：Web/合同/浏览器、OCR/MSVC、默认原生及构建、P4 组合、Release。48/144 原证据分母和最终评分 null 不因 CI 变更；物理 OS、干净 VM、签名、真实设备/供应商等仍分别待验。不替换日用版、不触真实档案。
- Q8 独立源码候选 [20cb7af](https://github.com/ybochuan/HealthDesk/commit/20cb7affa08576a91f1671bc4f80bceb50e4f03e) 专项37/37、包装合同57/57。独立[介质证据 ea7b2c7](https://github.com/ybochuan/HealthDesk/commit/ea7b2c711b7a74d45c7b5b5e76887ed96f4a8847)：本机 WebView2 x64 SHA与 WinGet 159.0.4402.55 匹配、签名有效；ORT 原归档待核验。两项媒体锁仍 not-verified，真实Windows封包及P6待用户原生Codex接续，不合入main。
- 天气集中服务 W-S2 [64ec379](https://github.com/ybochuan/HealthDesk/commit/64ec379dda27cb5cc1e1293fa96adf23a05dc9ea) 已封存云端独立合成候选（Web412/412、独立Rust140、13浏览器脚本）；完整本体原生/Windows未验。W12 S3-A 历史许可与完整性分离、S3-B1 [2a2cde7](https://github.com/ybochuan/HealthDesk/commit/2a2cde7d0695dcab0698a577e32d23e629de8f78) 完整隔离SQLCipher核心619通过/4原ignore/0失败；HealthOnly/真实接收者授权未开放。S4a [9201403](https://github.com/ybochuan/HealthDesk/commit/9201403fb23a1c30d086e5f7cccfb10b50675b8e) Broker55/55，正式供应商、联网、费用仍关闭。
- WA27/H41 普通导出来源专项独立 [方案2e24066](https://github.com/ybochuan/HealthDesk/commit/2e2406626b9cb86d489a8f279396a0e015507fef) 实际合成复现：旧writer只核自报内容形状/摘要，不验证行原生来源；不是未授权读取未知数据。OV1 [2e29b09](https://github.com/ybochuan/HealthDesk/commit/2e29b09e8cd2900187a80571eeec37bfe6b34db5) 前7类原生投影、9项定向和全库618通过，剩余7类继续独立开发；旧正式接口未切换。
- 本条仅更新文档，不触发源码路径常设CI。各链接均为已存在的独立候选，不代表候选合并、实机通过、发布或权限开放。

## 2026-12-26 · W-S4b 受控回环 TLS/原生响应合成合同（独立候选）

- 在 S4a-3 `b4b2780` 的独立候选推进固定服务身份 TLS1.3、临时 CA/SAN、唯一回环HTTP1.1报文、原始 bytes PoP、原 Broker持久预算/final sender与交付CAS、独立签名响应；新增实际 native wire/runtime/access guard 源码直编。真实回环定向18/18，原 Broker完整90/90，Release/fmt/normal依赖隔离及C21/21、validator通过；保留两批RED和末次真实过期/回拨故障复审，最后native交付按共享合成权威钟再阻断。详见 [S4b专项证据](docs/p4/weather-service/S4B-NATIVE-TLS-INTEGRATION-20261226.md)。
- 仅 cfg(test) 合成临时库/127.0.0.1随机端口/临时公钥证书，生产native/五家25产品/WA实际执行0不变，不真实调用供应商、不部署、不收费、不进main/日用。正式服务信任、注册/私有运营、独立恢复世代、真实跨主机时钟与 Windows/Tauri/OS 交付待另验。S4c继续按真实业务授权逐家核定，不启正式入口。

## 2026-12-26 · W-S2 共享天气切换与旧配置隔离（独立云端候选）

- 在独立 S1 合体 `5db3d80` 合并原生旧配置候选 `8454bd6`、UI `9ffb91d` 与已验当时主线 `7eb372d`，保留 Q1–Q8 及原候选树。实际候选在 native 编译固定 SharedService，旧直连、旧 Grant/jobs/传输/Key 操作和额度均闭锁；真实设置/工作台仅原生 disabled capabilities、旧元数据与本地偏好，cleanup=false。两处实际 RED→GREEN：原生旧合法授权仍可铸造，及 native air=false 合法 DTO 为 UI 拒绝。产品树 `2bfcf30ba2b61dfbb132d6af9e9e77802f3d3ab7` /`b06fc4cb`。
- 真实云端合成独立 Rust broker47、wire23（C真实51 vectors）、runtime22、owner5、legacy10、cutover33，六组测试和 release check exit0；C21+validator、静态21、错误码门禁18、最终Web412/412及构建 exit0；13个定向实际 Chromium 脚本取得通过，其中最终设置7、工作台3、W12历史16及Q4/Q7/support复验通过，先前 Q4 一次失败保留，不替代 Windows。
- 完整 core check 与 actual Accounts 测试因 isolated registry 缺 argon2 exit101；真实 Windows、旧可执行文件退出/防降级、WinCred、可信一次性 OS 定位、实际清理/HTTP/供应商身份许可与费用仍待验。WA36正式执行0、生产产品许可0；不改 main、不动日用、不真实调用供应商。不把 W12 S3 或 P5 算作本批。详见 [S2 实现、证据及后续门槛](docs/p4/weather-service/S2-INTEGRATION-20261226.md)。

## 2026-12-26 · Q-D 独立 Windows Rust 故障注入、在途撤权与 A21/W12 补验（候选）

- 精确8631682候选（产品76e6007），新独立默认 Rust `cargo test --locked --offline --lib --no-run` 冷编589.7s、exit0，不动共享target；新test EXE SHA256 E2AB63E0…，实际614名单中精确选21项，21/21、0失败/跳过、22.67s。单成员 writing/verified/registered 独立子进程exit86、家庭 member-staged/ready/published exit87、SQLCipher max_page_count实际DiskFull、缺块/坏包/错内钥/未来schema、源/旧包及私密原件字节不变；真实原生私密、报告、普通导出、账号在途 guard 的前后提交/迟到结果、旧许可及重开负控，A21成员/家庭恢复与W12确认三边界、暂存/绑定备份中断均实际通过。实际原生test不等于系统物理锁/休眠/断电或显式feature运行时。详见[逐项证据和真实命令](docs/quality/qa-native-recovery-faults-20261226.md)。
- 仅新增文档，不重复构建日用或跑完整远端CI。原33000ba之48/144/33证据基线与最后评分null不改；本轮其它593 lib tests、binary harness、显式safety等feature实际GUI验收、Q8来源证明、系统/手机/供应商/签名、VM和物理断电/空间耗尽仍分别登记。

## 2026-12-26 · Q-D 原生普通成员/恢复与验收夹具深化（独立候选）

- 本机产品树仍76e6007，复制并验SHA256的默认debug EXE 963CBC6… 与DirectML。新合成原生小夹具：同root第二进程exit101及专用诊断，A/B/A九项旧token与三项旧permit拒绝、合法B导出正控；缺件/坏包/错口令三拒绝无新成员、原包/坏副本/A/B四SHA不变、正确还原新成员及旧授权拒绝。纠正首轮错口令名字非法的假负控后，以明确原生错误码正式复验exit0。
- 既有默认验收原第二实例要求违反现行RootLease、旧摘要取按钮文本当原成员名、旧日历图例≤11和异步立即count等被发现并仅修测试。当前真实native revision竞争，旧UI草稿record.revisionConflict、刷新v5/原数据且不追加陈旧历史；就诊匿名→显式命名→应用锁旧permit拒绝、重入切人清理；24原生日历布局按投影和非色标签无重叠/遮挡复验。三套定向原生通过；完整default的各次真实退出与原始失败见[独立证据](docs/quality/qa-native-scope-recovery-20261226.md)。精确package.json test直跑399/399、dispatcher4/4；最终完整default第五轮实际HD_SMOKE_PASS/exit0，原4次全程exit1与独立前置测试失败保留；最后各原生业务小组通过，不把曾经失败的一轮记绿。
- 原33000ba的48/144/33台账、各门槛及最终评分null不改。仍需完整当前Rust故障/显式feature编译、耐久在途撤权、盘满/三处中断、真实OS/手机/新安装/来源证明和正式权利，未变main或日用。

## 2026-12-26 · Q-D 原生权限、家庭和恢复补验（候选）

- 当前产品76e6007、文档基线270c1b1，同一合成隔离Windows debug EXE 963cbc6…，新增 privacy、family-backup、private-space、R2、reminder、household-cabinet六个实际WebView2/native IPC组，全部exit0（第三批累计11原生业务组）。隐私扫描180合成文件；私密扫描226文件、独立凭据、PNG字节/链接/历史、合成恢复保持锁定；家庭定向恢复保留库存/新ID、R2三槽同名/重放/错成员/跨账号，药箱共库存/流水/旧令牌/便携柜恢复、提醒默认关闭/测试锁定事件/错密码拒绝与只读回执。
- [新增证据差量及最小验收包](docs/quality/qa-third-batch-delta-270c1b1.md)保留原33000ba的48/144子项分母及最终评分null。家庭额外 safety candidate L/U=false，便携柜同机合成，提醒测试事件不是真Shell；未验复合A/B/A、真实OS/设备/厂商、恢复故障及默认封包来源/完整CI不提前宣布完成。主线、日用安装、真实健康档案不动。


## 2026-12-26 · 第三批专项组合实际 Windows 补验（候选）
- 76e6007 产品源码组合 + 52f9f8f 台账文档，真实 Windows 399/399、Vue/Vite、27项工程合同、实际 Edge Q4/Q7 七场景、5组 native 合成（encounter/medication/episode/routine/V2）；真实 OCR EXE四模型及DirectML、PowerShell CI路径AST通过。详见 [第三批本机证据](docs/quality/qa-third-batch.md)，全远端CI仍未运行。
- Q7 真实浏览器初始资源 -26.71%，同机探索性5+5首图数据、性能长尾及不同CPU负载如实 [原始记录](docs/quality/qa-q7-third-batch-native-workbench-20261226.json)，尚不证明稳定加速。48高层/144子项台账保留原33000ba基线，最终评分null。Q8独立来源合同49f7784，Codex额度待恢复，未改旧打包流程或日用安装。


## 2026-12-26 · Q-D 第三批精修及验收证据分母（独立候选）

- 源候选 `76e6007`。Q4 就诊/用药/病程/症状点作废恢复和作息来源/提醒重试，11个实际焦点动作×中文浅色1440×900/英文深色853×480（减少动态）=22 RED断言清零，同一 Chromium 两组GREEN；取消、用户主动移焦、锁定后迟到回执负控保持通过。独立前端399/399、构建通过，不等于原生撤权验收。
- Q7 图表按工作台真实进入路径延迟加载，重建候选真实 Chromium Gate/公共参考 JS 原始加载字节分别下降26.71%/26.42%，独立前端399/399、构建、冷包+迟到应用锁两组、v2交互及医学参考焦点通过。历史原始样本与重建分开；不是本机启动时延、安装包或长时运行达标。两个新脚本登记常设CI，整合证据状态见[第三批专项](docs/quality/qa-third-batch.md)。
- [48项证据台账](docs/quality/q1-q8-evidence-map.md)保留原Q0判据，以33000ba为截止：拟定144子项，45通过、73部分、16未验、7需物理、2需授权、1工程阻塞。高层45部分、2未验、1阻塞；未到最终评分条件。新增证据单列，严格证据最低分并非功能完成度。Q8 默认封包来源证明另行交接待实施；现有真实源、正式签名和物理Windows/VM门槛不变，无main或日用安装覆盖。


## 2026-12-26 · P5 前本机补验与 Q-B 首批质量候选（未合并）

- 主线 `fb20490` / CI 51837671567 全绿，本机 main 已安全快进。实际 Windows 11 build 26300 150% DPI，前端376/376、Rust610+53/0/4，原生构建、V2/设置/报告/药箱/家庭备份/D5/R2/减少动效/键盘框选等合成 WebView2 通过。旧隐私与私密 smoke 定位更正复跑 PASS（原始失败保留），独立口令及家庭/成员恢复等详见[本机专项证据](docs/quality/qa-local-windows-evidence.md)。
- W12 9e70100 本地未合并补验纳入候选，最新版实际 WebView2 复跑摘要/打印回调/CSV/JSON 哨兵隔离、应用锁、A/B/A 均通过，真实外发及 OS/供应商权限仍单列。安装/升级/E2合成合同20/20，Windows 合成原生性能 2/2 与240样本，[证据](docs/p4/evidence/pre-p5-windows-performance-20261226.json)。
- [Q1–Q8 方案](docs/33-Q1-Q8桌面产品精修与专项验收实施方案.md) Q0/Q-A 盘点67界面入口/状态、69设置、48高层用例，15项发现；Q-B加本机150% DPI新增1项。独立源码候选 `2fc7026`（29文件），云端393/393、构建、11/11 Chromium，Windows 393/393、构建、错误码、契约85+5、原生 ACL 与真实150%修复回环通过。详见[首批修补报告](docs/quality/qa-repair-results.md)。
- 本机候选 7/7 WebView2 通过，交叉性能复测保留四组原始值；启动/阅读/详情波动，返回焦点中位数仍有开销；5套新/扩展浏览器常设CI已接入（静态检查，待实际运行）。不将其当作已达9.5评分。Q4/Q6/Q7/Q8继续审查，系统锁屏/休眠、实横幅、VM及签名/真实服务许可、发行材料待独立验收。主线/日用安装未被本候选覆盖。

## 2026-12-26 · W-S1 云端共享天气整合及闭锁 owner（独立候选）

- 已正常合入 S1 native lifecycle、设置合成预览、W12 scope审查及后续闭锁 owner（四父 staging `a93a3ad`，owner `022482e` 原12 blobs逐项保留）。新原生命令默认 disabled，无生产 grant/HTTP；独立预览不挂载生产设置。错误码盘点真实 RED 后使用原生成器同步 491/1447/135，104码/26域/65旧串481迁移0残留不变。
- 最终云端实际 broker47/47（含3真实 broker↔Runtime 跨边）、native wire23/23（51 shared vectors）、Runtime22/22、Owner5/5、静态接线3/3、C21/21、Web383/383、实际Chromium5布局、Vue/Vite及四包Release通过。黄金、原截图不变。完整 core/真实Accounts离线编译缺argon2依赖 exit101，物理 Windows 未验；生产许可0、36项 WA正式执行0，UI挂载/旧入口迁移/W12实现/真实供应商/控制面待后续，不改 main/日用或触发远端完整CI。 详见 [整合验收及剩余门槛](docs/p4/weather-service/S1-INTEGRATION-20261226.md)。

## 2026-12-26 · 天气应用级服务账户决策（方案，未实施）

- 用户确认五源统一应用级受控身份/全应用预算，废止逐用户天气 Host/Key 接入方向。新增 [可执行改造方案](docs/p4/28-E2天气应用级服务账户与气象代理改造方案.md)：实际原生/前端改造矩阵、独立网关部署、合成接口契约、权限与密钥轮换、配额/单飞/缓存/撤权、迁移与 UI、W12 独立留存和家庭授权私人备份/恢复、WA0–WA5 与 36 项验收。AI自带Key不变。
- Visual Crossing 公开条款和本次供应商澄清支持按约束的应用内服务方案；具体免费硬停付、长期私有备份与授权跨账号恢复/导出等待逐项核准，不能推及其他供应商。用户明确确认家庭私人备份/授权接收方跨账号恢复按加密、授权、署名及不公开再分发推进（产品决议并非供应商进一步授予许可）。未确认源不新增 W12 历史或输出；已有档案保留不动，明确核心健康档案备份范围，不冒称完整。
- 本轮只更新决策/工程计划，未修改运行功能、未接入或申请云服务、未测试真实上游、未开启天气。WA 测试全部待实施；历史候选与既有验证证据保持原语义。

## 2026-12-26 · P5 前桌面收尾首轮候选（开发中）

- 以 `fd5b3b5` 创建隔离云端检查候选。[P5 前桌面收尾账本](docs/32-P5前桌面收尾与验收账本.md) 归集 01–21 工程/实机/授权门槛；基线前端375/375、Vue/Vite、错误码104/26域、P4 契约85及5负控、医学参考生成器4/4通过。
- 复审修复离线安装后置条件、程序更新候选回执与 OS 失效交接竞态；合成 NSIS 流程6/6，带 updater 打包契约13/13，独立 Rust session_runtime 12/12通过。不开放实际签名更新，干净 Windows/真实 OS 验收独立。
- [第三方依赖清单](docs/third-party-dependency-inventory.csv)：实际 Cargo Windows 默认解析391项及 npm lock150项，分发声明未生效，待真实 payload / OCR / 运行时许可证原文复核。A21、W12、P4性能独立合成补验通过（详见 P4 专项）。协调 `98b427f` 云端 Linux 实际 SQLCipher 全库609通过、0失败、4忽略，152.05s（不编译 Tauri/OCR，单个 OCR 专项不计入）；最终前端375/375、安装/更新13/13、错误码/契约通过。真实供应商许可待答，物理 OS/签名待验，main/日用未变。

## 2026-12-26 · 公共医学参考独立阅读区（候选）

- 响应用户指出的登录窗小弹窗问题：主窗新增纯显示 reference，约1280×810，保留无边框拖拽、缩放/最大化、检索和两栏独立滚动，返回原紧凑圆角登录/锁屏/家庭菜单；不改变成员工作台已有医学参考对话框或原生权限。公共查阅不显示成员读数、不续家庭会话；从锁屏阅读页收到提醒时等几何完成后聚焦解锁输入而不是解锁。废止阅读前排队的旧活动 publisher。详见[实施计划](docs/superpowers/plans/2026-12-26-public-reference-reader.md)。
- 首次开发浏览器合成1280×810双栏各572px、登录/家庭/锁屏回跳、窄屏、原生 JS 模拟几何、程序更新互斥与焦点已验证；两条通知和迟到 touch 复现后修复并定向复验。整合候选实际 Web 376/376、Vue/Vite 通过；真实 Chromium 六套脚本21组通过（窗口5、权限2、参考6、焦点1、更新6、窗控1），新增 window-shell、window-chrome、access-lifecycle 到常设 CI。实际物理 Windows HWND、Shell 横幅、休眠/缩放待验，不改日用安装。

## 2026-12-26 · W12 本地收尾复验（Dot）

- 从本地候选 e3af54d 接续 Codex 未提交的页面许可、同日测量关联、备份失败负控及组合 CI 接线。单员 W12 备份先同步暂存文件、提交绑定精确文件和 manifest 的账户回执、再发布；普通成功审计独立且只在发布后写。回执失败不发布，回执已提交后进程中断不制造可见坏备份，重开清理未发布暂存；已有备份字节不变。非 W12 旧档路径保持可用。
- 原失败用例、真实子进程 backup-bound 边界 RED/GREEN 及普通成功审计失败负控通过；W12 定向 16 项通过（容量另跑）；全量 Web 375/375，Rust 默认 602+49、组合 614+49（均另有2项忽略，容量显式运行），默认/组合构建、组合 Release check、错误码检查通过。
- W12 独立候选 Windows WebView2 w12/v2/w12-pressure 三组通过，P4 浏览器 15 组全部退出0。满容量四组原生 P95 4–74ms，82页525ms，备份14.78s/恢复22.23s；屏幕列表连续/重启 P95 38/44ms，详情17/19ms。证据见 [W12 本地候选验收](docs/p4/27-W12本地候选验收.md)。
- 本轮仅合成账号和隔离随机目录，未更改日用安装，真实来源仍全部拒绝。物理 OS/许可、完整外发哨兵、复杂导入组合、家庭总体压力、D6/P5/A21 分列待验，不冒称生产开放。此处记录实际本地结果；最终 main 集成与远端 CI 另核。

## 2026-12-26 · W12 本地候选 T2–T6

- 四表及审计、容量预留、关系分页、单员与家庭重建、注册后中断恢复、页面代次与原生最终授权已接入。工作台和设置页仅在有原生能力时显示历史。合成天气仅限专用模式。
- [本地证据](docs/p4/27-W12本地候选验收.md) 记录压力集、已测边界和未验项。定向原生 24 项通过，另 1 项压力用例独立执行通过。前端 375 项通过，构建通过。w12 与 w12-pressure 专项 WebView2 均有 HD_SMOKE_PASS。满容量列表连续/重启程序各 30 次 P95 为 29/32 ms，详情 17/17 ms。
- 待最终组合回归、独立复核。尚未合并、推送或安装。真实来源、物理授权、A21、D6、P5 分列。

## 2026-12-25 · W12 T2–T4 本地候选验证中

- 新增容量预留、作废/恢复、关系与分页、成员及家庭受控复制与发布复核。隔离调试版引入成员原生授权和一次性确认，合成发布仅限专用 w12 模式，五真实来源继续拒绝。
- 本地 cargo test --offline --locked --manifest-path p1/core/Cargo.toml --lib -- p4_weather_history p4_weather::history 通过 21/21（.p0/w12-current.log）。仍需完整回归、独立复审、界面和容量压力验收，未合入主线。

## 2026-12-25 · W12 T2 第一批，尚未交付

- 可选四表和索引按受控 DDL 比对 sqlite_schema，档案打开检查完整集合，旧库不创建、不改版本。真实临时 SQLCipher 覆盖整体创建/回滚/重开，拒绝额外索引、触发器、改列、缺表、旧版本带表。复制路径遇到带表档案暂时明确拒绝，避免缺失域被静默跳过。未接入任何产品写入口。
- 合成事务验证初始启用/保存审计、重复来源不改写、冲突拒绝、撤权回滚、规范化载荷摘要与索引和事件篡改拒绝。仅支持初始 enable/save 事件，尚未实现完整保留额度、作废、链接、分页和双恢复；事务 gate 为测试调用，T4 仍须实际原生最终授权。五真实来源 deny。
- RED 缺 layout/create/store（.p0/w12-layout-red.log、w12-save-red.log），GREEN cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib -- p4_weather_history p4_weather::history 15/15（.p0/w12-t2-final2.log），cargo check 同清单 --features p4-w12-history-candidate 通过（.p0/w12-t2-check.log），错误码 --sync/--check 仅文件数 127→129，原有测试 18/18，490/1426 不变。130f261 的 CI 已取消；d22f565 运行 51786869017 最近查询进行中。

## 2026-12-25 · W12 H31–33 合成 owner 复审

- 保留 130f261 计数修复。独立源码审查发现旧菜单清理现槽、交付期间过期、预取回拨问题。实际 RED 11/13（.p0/w12-review-red.log），移除外部 bool 交付及安装/修订/时间入参，原生成员、设备城市/暂停、来源修订和安装重读，最终交付前后双钟与会话重验。独立复核后补固定合成城市、时区及冻结同采时。仅 cfg(test) 自有源，不授予真实供应商许可。
- 独立 60s 预览许可旋转、取消、到期重预览、单次消费，旧菜单、重新进入、锁定和暂停再恢复均有负控。分字段检查署名/许可/获取时间与来源身份。cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib p4_weather::history 13/13（.p0/w12-owner-final.log），功能隔离 7/7、错误码检查通过。51785255537 查询时进行中。
- 合成 owner 不对日用暴露。真实来源五项 deny；持久成员开关、业务 IPC、真实终态、物理环境仍待。下一步 T2 可选四表与重建保护。

## 2026-12-25 · W12 候选错误码门禁修复

- run 51784005091 在 Web 阶段 369/371，两个错误码测试仍沿用旧非错误字面量计数 485/1418；W12 新增 modelEstimate、modelInitializedAt、modelIssuedAt、observation、observationAt 五个合法来源时钟标识，登记表已同步为 490/1426。仅同步测试的固定清单基线，保留完整扫描、白名单、65 个旧码/481 处迁移与负例校验，未修改产品源码。
- 本机复现 16/18，修复后错误码测试 18/18；完整 Web 371/371，error-codes --check 104 码/26 域/65 旧串/0 剩余通过。重新触发候选 CI；完整原生、组合门禁待终态，不据此宣称 W12 已验收。

## 2026-12-25 · W12 T0/T1 原生内核候选

- history.rs 收窄至模块私有。自有合成源经原生成员激活、单槽请求、交付检查、随机一次句柄，重入覆盖、锁定与回拨失效。固定字段规范摘要与来源身份分离、毫秒溢出/值冲突拒绝，五真实源无存档权。5 个天气枚举加入非错误白名单，未新增错误码。
- RED 缺 Deadline/PublishedHistory 与 keys 等，GREEN cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib p4_weather::history 12/12。后续收窄 freeze 可见性并改为先验成员再接收，--features p4-w12-history-candidate --lib p4_weather 171 通过、1 原有忽略。node --test p1/web/tests/p4-feature-isolation.test.mjs 7/7，E0 check-contract 与 error-codes --check 通过。证据 .p0/w12-{red,green,keys-red,keys-green,weather}.log。
- H35 基于 29b402f 独立 Windows debug build、关闭开关实启 exit 1 且两个目录不存在，加载 .p0/p1-env.ps1 后显式开启的 V2 合成桌面注册与布局通过；同 feature cargo check --release 通过，未打包。证据 .p0/w12-{build,release,v2}.log 与 .p0/w12-start.err。
- 未完成 H31 业务终态接线。当前 final_delivery 为内核回调，安装与设置 revision 仅合成传入，尚待实际 owner 重取、生命周期和持久开关接线、独立复审。真实 owner 没有合规 Snapshot，不可从旧票或缓存补造。尚未开始四表、恢复、IPC 和 UI。旧 SHA 的 run 51779497158 最近查询仍进行中。

## 2026-12-25 · W12 T0 启动隔离子项

- 从 main 251fa94 快进后分支开发。Windows debug 独立 p4-w12-history-candidate 需要 HEALTHDESK_W12_CANDIDATE=1 与 32 位十六进制 HEALTHDESK_TEST_ID，在 Builder 前校验数据根、WebView2 目录并获取 RootLease。仅依赖系统 COM 功能。
- node --test p1/web/tests/p4-feature-isolation.test.mjs 先失败 3 项，后 6/6（静态 1024+8）。首次独立实编缺 COM 已修复。cargo test --offline --locked --manifest-path p1/core/Cargo.toml --features p4-w12-history-candidate --bin healthdesk session_runtime 8/8（本机 .p0/w12-session.log），node p1/web/scripts/error-codes.mjs --check 通过。
- H35 仅部分验证，未验 Release 与实际窗口启动。T0 发布桥、T1–T6 与实机待办，五真实源继续关闭。

## 2026-12-25 · 常设回归门禁 PR #10 合并完成

- 18:43，PR #10 按用户明确批准合并为 `f78f2bd7b9ba3aeb20188146f49867f5bb877f62`。独立 PR run 51766332063 所有步骤 success：369/369 web、14 套 P4 browser +7 通用 browser 全过、7/7 打包与7/7隔离工具、582+48 默认 native（1 ignored）、155 network/263+48组合（1 ignored）、build 与 Release check 通过。合并后的 workflow blob c96413463f5d3bbe9fdac543b62cd5e967db46eb 与绿灯 PR 一致；W12 v1.1 两份资料及 AGENTS/两进度完整保留。main push run 51772428406 已实际触发，尚在运行。合并未修改产品源码、未触日用/真实数据/网络开关。
- 当前交接：用户要求 Codex 新会话先核对本地工作区、快进 main，再从最新版新建 W12 独立候选分支按 v1.1 T0/T1 先行；真实厂商与实机仍关闭待验。


## 2026-12-25 · 常设主线回归门禁候选

- 依 [主线持续回归门禁](docs/p4/24-主线持续回归门禁.md)，新增 Windows 2025 自动 main/PR 回归（仅源码/测试/契约/生成表变化触发，支持手动）；完整历史、只读 contents、不持久化 checkout token、同 ref 同事件旧运行取消。动态执行全部 P4 browser（当前14套），另跑7套通用 browser，复用最终全绿 Windows 默认原生含 OCR 与显式组合 feature 命令。
- actionlint 1.7.7 与 PowerShell 7.5.4 实际解析4个步骤，无语法错误；静态核对 main/PR 路径一致、权限、全历史和14套范围。产品源码未改；候选实际 GitHub CI 尚待终态。物理 Windows/真实厂商/许可、W12、E0冻结、D6/P5 不改变。

## 2026-12-25 · 主线合并后查漏补缺

- 以 `2f7b69f9397860afa9a58d940444614990fb9e17`（842 个受控文件）独立完整历史复核；[最终绿灯 CI 51753721562](https://github.com/ybochuan/HealthDesk/actions/runs/51753721562) 与主线产品/测试源码一致。77 个远程分支（main + 34 业务 + 42 CI），31 业务已是主线祖先，3 个历史非祖先分支的修复或证据已有移植记录；不重复合并，不删历史/CI。
- 最新 CI 未重跑的 6 套天气浏览器专项全部补齐，17/17 实际 Chromium 合成场景通过；前端 369/369、Vite 21.00s、PowerShell 7/7、打包契约7/7、错误码与 P4 冻结模板复验通过。没有真实厂商请求、费用或健康资料。现行交付及残余验收详见 [主线查漏补缺与剩余验收](docs/p4/23-E4主线查漏补缺与剩余验收.md)。本轮产品源码未修改，补正 AGENTS 的 S5、E3b-3 和主线状态。
- 发现主线现有 8 个 workflow 仅监听历史专用分支；本次主线 SHA 没有 push workflow run。下一项建立常设主线/PR 回归候选（前端、全部 P4 browser、默认原生及组合 feature、契约与隔离工具），与实机、签名、外部许可严格分离；不把临时 E4 runner 直接合入。A21 恢复后的旧导出许可专项、P4 P95/取消性能样本、真实 OS/厂商/W12/预警/D6/P5 继续明确待办。

## 2026-12-25 · W12 三路源码复审与 v1.1 方案定稿（未实施）

- 用户授权 6.3 Astra Ultra 后端限制自动回退，三路 6.2 Ultra 独立基于 main `b293b56` 核实 native published receipt、账户/成员与双恢复、前端入口和健康 source revision。初审存储8.3、UI8.0；实际尚未实现W12，无已开放P0。补正后的 [v1.1专项方案](docs/p4/25-W12成员环境历史与健康关联实施方案.md) 与 [独立审查收口记录](docs/p4/26-W12源码审查与方案收口.md)：四表（追加审计）、T0 sealed typed 句柄与真实到期、source_key+digest、最后 OS atomic 授权点、单员认证清单与完整 stage SHA、CopyIntent/崩溃后重验、合法旧版本关系、原生反查/精确跳转、成员独立设置与compact零成员历史IPC、导出正常路径边界、容量/游标/实测门槛。方案三路复核收口9.5，新增H31–H44，共44条 notRun，E0冻结85项保持原状。仅修改docs/PROGRESS/AGENTS，未修改产品源码、未实际调用厂商或触日用档。T0/T1合成协议可独立开工，其余真实许可、实际Windows和性能仍待。

## 2026-12-25 · W12 初版方案（历史记录，已被 v1.1 取代）

- 用户确认继续细化 W12，按 9.5 设计目标形成 [成员环境历史与健康记录关联专项方案](docs/p4/25-W12成员环境历史与健康关联实施方案.md) 与 [分任务执行计划](docs/superpowers/plans/2026-12-25-w12-member-environment-history.md)：公共缓存／成员加密快照／健康记录关系分离；原生可信源时钟、稳定记录身份、授权版本、一次性60秒票，三表固定 DDL、事务和单成员/家庭双恢复同阶段；温湿度基础字段、日期/城市/来源/口径、历史页及趋势对照、紧凑深浅双语、P95目标、30条独立验收 notRun。
- 现有 history.rs 五真实源仍无留存许可，禁止真实数据入库；合成底座可独立开发，不开放默认联网/日用、不改原健康记录、不推断因果。W12-1来源门槛、W12-2原生持久化与双恢复、W12-3 UI、W12-4时间线/历史产品、W12-5逐源实际许可验收；待 A21/主线 CI 收尾后按计划推进，本轮仅文档，不修改产品代码或标记任何实机验收通过。

## 2026-12-25 · E2/E4 主线整合收尾（候选默认关闭）

- E2 冻结候选 `6dfa8b1`：[Windows CI 51740270097](https://github.com/ybochuan/HealthDesk/actions/runs/51740270097) 全绿；363前端、7打包和7隔离工具、582默认原生+48 bins（1 ignored），155网络、263 P4+48 bins（1 ignored），单和风6、WeatherAPI5、定位8；默认与候选构建及Release检查成功。
- E4 第一轮 `1f7befb`：[51719403489](https://github.com/ybochuan/HealthDesk/actions/runs/51719403489) 全绿；333前端、387原生+45 bins、101网络、110 P4、构建/Edge。补录历史文档分支 `34afc0c` 的验收证据。E4 第二轮产品候选 `a0e1a9a` 包含完整 E2；独立 CI `35d7400` 的 [51753721562](https://github.com/ybochuan/HealthDesk/actions/runs/51753721562) 全步骤 success。实际日志：369/369前端、7/7打包、7/7隔离工具，Vite 18.19s、Edge；默认Rust 582+48（1 ignored）、P4组合155网络、263+48（1 ignored），debug build 与 release check 通过。Windows 2025 非管理员 Medium integrity（S-1-16-8192），8/8隔离 WebView2 逐个 exact mode/flow/退出码0及 HD_SMOKE_PASS：settings-center、p4-settings-default、p2-week、d5-week、b-line（D4）、family-backup、reference-display、reminder。EXE SHA256 582EBD2B6A5535EBBEE23A0D6DE57371960B8755D99A2DC071A5791E9C3DC6D8。
- 前两次 CI 的真实失败保留：51744121055 浅克隆致隔离工具未知祖先（改 fetch-depth:0）；51746675179 七组正式通过，提醒断言通过/退出0但缺 HD_SMOKE_PASS。信号退出 child.exitCode=null/signalCode 非空，重复 stop 等待已经发生的 exit；修复统一 cleanup 检查 signalCode，实际子进程回归 RED→GREEN，完整 CI 第三次验证 8/8。迁入已测两份测试脚本，不将临时 CI workflow 或 runner 合入产品。主线树的产品及测试代码应与 `35d7400` 一致，只有验收记录与 CI 临时文件不同。
- 历史分支复核：旧更新 `16adcbc` 四提交已逐项移植到 `integrate/windows-app-update-20261222`（后经 `d7cd400` 合入，仍默认关闭）；旧审查 `b7a1cd0` 的通用修复经 `81e777b`、剩余报告参考缺口经 `f8c608d`/PR #4 `3e96c65` 整合，保留已演进主线，不整体重复合；`34afc0c` 仅两份进度文档，证据已补录。CI 专用分支与历史分支暂保留，避免误删尚需追溯的验收记录。
- 用户批准候选整合到 main。真实供应商/费用/WinCred、Windows 物理定位权限/锁屏/休眠/DPI、WX-01–12、完整 OCR matrix、W12真实历史与官方预警、MET 本人条款/Visual Crossing正式许可、P5/D6仍待，E0冻结85项保持 notRun。候选编译开关、联网默认关闭及所有一次性授权不变；本地日用未覆盖，未接触真实健康档或真实 Key。

## 2026-12-25 · E4 第二轮组合验收（E2 实机延后）

- 基线 `6dfa8b1` 包含第一轮 E4 修复，另建独立候选。用户不在家，E2 WX-01–12 待办，暂不启正式联网，不阻断 E4。[E4 第二轮计划](docs/superpowers/plans/2026-12-25-p4-e4-second-round.md)、[验收账本](docs/p4/10-E4整合验收账本.md) 增量记录。实际 6.3 Ultra 仍遭账户拒绝，按用户授权回退三路 6.2 Ultra。
- 模型连接测试真实浏览器复现：键盘打开确认，activeElement 正确但屏外/被裁剪，原两处 focus({preventScroll:true}) 导致。最小修复使用 focus()，确认或计费勾选框及取消回跳均可见；旧版 RED，修复版 GREEN。未修改发送/权限、数据结构、Key 处理。
- 1280×720 四种语言/主题组合加入 P4 设置、模型探测、分析工作台、分析发送、多产品天气、定位选项共六套现有真实 Chromium 合成浏览器；继续保留既有宽窄、键盘、减少动态、无外发、费用同意、切源/过期与失效断言。默认生产 dist 增加设置无 P4/P5 业务 IPC、更新默认关闭、参考阅读独立滚动的 1280 代表场景。Cargo dependency closure 5 项，涵盖512天气/定位/夹具组合、8 AI 组合、默认不启用及负控；只证明 manifest，不是520次编译。
- 基线 Web 363/363、Vite 23.36s；整合 Web 368/368、Vite 24.29s、打包7/7、错误码104/26域/127文件/485非错误标识、E0 85 notRun +5负控。实际 Chromium 合成复验13套/77组：P4 设置7、probe8、analysis workbench8、analysis send8、多产品天气7、定位7、设置集成4、设置业务2、参考库5、参考焦点1、程序更新6、V2 2、modal-keyboard12；各 suite exit=0。预装 Chromium 壳缺失，官方 Playwright CDN 请求失败，改用 npm @sparticuz/chromium@143.0.4 解压后的 Chromium 143.0.7499.0 运行，无系统安装。
- E2 709d574 [Windows CI 51735097266](https://github.com/ybochuan/HealthDesk/actions/runs/51735097266) 终态全绿（默认561+46、候选网络153/P4 239+46、release check；1 ignored）；6d26ac7 [Windows CI 51737824763](https://github.com/ybochuan/HealthDesk/actions/runs/51737824763) 终态全绿（567+46、155 network、248 P4+46、单和风6/WeatherAPI5、release check；1 ignored）。最新6dfa8b1 默认含OCR及构建成功，显式候选仍待 CI；真实 Windows/供应商/配额及 W12、正式警报、P5/D6 均不据此改状态。
- 下一步独立 hosted Windows 合并 AI+weather+location feature 编译/测试、尝试非管理员 Medium integrity 真 WebView2 8组明确模式并核对 HD_SMOKE_PASS，物理系统及全量 OCR matrix 另验；失败如实登记。未接触真实健康记录/Key/收费/位置、main/日用不变。


## 2026-12-25 · E2 独立实机验收准备、定位/预警/历史边界

- 用户要求继续并行，Windows 本机离线。本轮完成 [20-E2隔离Windows实际验收手册](docs/p4/20-E2隔离Windows实际验收手册.md) 和真实 PowerShell 7 runner `p1/validate-e2-commercial.ps1`，Plan/Build/Launch/Record 分离，首次构建专用随机根、精确完整提交与原始 Git blob 校验（拒 replace ref、export-ignore/subst 导致的遗漏或改写、路径大小写冲突/链接/未知文件），只允许独立候选标识，构建配置/EXE/DLL 哈希与另存 receipt 摘要匹配；启动另确认，随机 TEST_ID 与固定独立 WebView2，人工记录只允许枚举 check/outcome/规范码且 verifiedByTool=false。实机步骤全部待验，不使用真实供应商凭据、请求、费用或日用数据。
- 独立审查确认候选只在 Tauri .setup 查 opt-in 可能使自动 WebView 接触日用 profile；原生在 Builder 前查商用/定位各适用独立旗标、Windows native known-folder、固定双根独占/重解析点，覆盖确定 WebView2 profile，禁止配置自动建窗，再用独立绝对 data_directory 构建隐藏窗口，普通 Release 保持不变。定位 UI 等待旧 prepare/start 结算避免票据竞态，native receipt 最多5秒（含最终 IPC 前再查），取消/锁定/换人/关闭定位不交付，草稿另确认才保存，真实 Windows 权限/休眠/定位成功条件、NotAvailable vs Denied 提示仍待验。
- [21-E2-W12五家源留存准入复核](docs/p4/21-E2-W12五家源留存准入复核.md)：五真实源全部无已审核 archival rights，fixture仅测试，区分 forecast/transient/unknown/source clock，不将发布、观测、更新时间或接收时间混同。W12双备份恢复与成员持久化尚未开放。[22-E2和风预警投影候选与限制](docs/p4/22-E2和风预警投影候选与限制.md)：修复官方中文可空 urgency/certainty 被拒，闭合摘要、完整静态已审归因、未知/点查询无返回非无警，双时钟自原始接收锚定TTL、撤销/替代/迟到/跨城不复活；无完整警报原文、真实 owner/IPC/通知或正式安全使用许可。
- 本轮专项合成红绿：原生天气58/58、五源历史6/6、定位27/27、standalone隔离helper7/7。整合 Linux SQLCipher 593 passed /0 failed/1 ignored/1 filtered（真实OCR），前端363/363、Vue/Vite 22.22s、实际 Chromium36组、默认隔离 cargo check；PowerShell 官方便携7.5.4（校验发行SHA256）实际合成工具7/7，默认候选关闭语义、错误码104/26域/485非错误标识1418次127文件、E0模板85 notRun+5负控。完整 Windows 编译/CI、实际 WebView2 profile、WinCred/权限和供应商另验。
- 前阶段 Windows CI 51735097266 默认原生回归与构建已通过、显式候选运行中；51737824763 前端/OCR准备通过、默认原生仍在跑。旧 Windows WouldBlock夹具失败原因已定位，不能以 Linux 合成替代 Windows 验证。主线和日用不变。

## 2026-12-25 · E2 多产品单次工作台授权整合候选

- 从 709d574 独立候选继续五路并行，统一一个原生 owner/单槽/一次性票；和风 current/hourly24/daily7/airCurrent 与 WeatherAPI forecast3 分别按已保存供应商、编译 feature、账户/installation/城市/来源及设备修订冻结，每产品一次明确费用确认及精确 TLS 后一次持久预扣。能力 map 只表示编译候选，默认/非主窗为空，不承诺真实连接；设置中心和工作台按独立产品展示，未获能力/授权/Key 时阻断。详见 [19-E2商用多产品工作台授权与验收](docs/p4/19-E2商用多产品工作台授权与验收.md)。
- 核实并修正 WeatherAPI 文档中的无前导零小时格式（仍要求同 epoch）、两厂商最终 native lookup 后过期/时钟回拨不标 Completed、WeatherAPI 已旧 current 单独 null 而不是新鲜实测；QWeather 逐时/逐日按实际覆盖，空气无来源有效时刻，区分 cn-mee/cn-mee-1h，缺测不假补。独立审查无新增可达 P0/P1；UI 两项 P2（迟到 prepare 覆盖新票、回拨时仍显示未来数据）增加 prepare settlement gate、回执 exact ticket、单调+墙钟高水位检查，以合成回归验证；取消可能实际发送的请求后预算未知直到旧调用结束并只读重查。
- 整合隔离 Linux SQLCipher：578 passed、0 failed、1 ignored、1 filtered（实际 OCR 排除）；前端 361/361、Vue/Vite build 28.95s，和风单 feature 6/6、WeatherAPI 单 feature 5/5、默认 synthetic owner 6/6、默认隔离 cargo check、Chromium 36 组；原生隔离启动 helper 5/5、错误码104/26域/476 非错误标识1405次126文件、E0历史85 notRun+5负控、打包契约7/7。最初前端登记盘点因新增14个纯 DTO 字面量及48次计数导致测试失败，按源码枚举同步生成和基线断言（不削弱错误检查）。首次并行浏览器运行有两组生产 dist 测试早于 Vite 输出，构建完成后实际入口 9/9 重跑通过（不改等待时间或断言）。
- 上批 Windows CI [51733137857](https://github.com/ybochuan/HealthDesk/actions/runs/51733137857) 已终态，完整日志明确默认与 candidate 均3个 QWeather 合成夹具在 Windows socket 10035/WouldBlock 失败（非真实请求）；709d574 已显式将已接收套接字设为阻塞及读写有限期，当前合成 QWeather 19/19 已复核，Windows [51735097266](https://github.com/ybochuan/HealthDesk/actions/runs/51735097266) 仍独立验收。正式供应商、实际 WinCred、Windows 物理锁屏/定位/配额账单、MET 本人条款与联系、Visual 分发许可继续单列。无真实 Key、实际供应商请求、真实患者数据、main 或日用更改。

## 2026-12-25 · E2 四供应商并行扩展适配候选

- 从 3cef78a 单次 QWeather owner 候选继续并行：和风逐时/逐日/空气独立类型化投影及 candidate sender，WeatherAPI 免费三日精确 HTTPS query Key sender（实际 TLS 合成证据），MET 无 Key 人工条款与固定身份、条件缓存/304 纯候选，Visual Crossing 注册计量记录严格1、匿名缺值不是免费额度，更新设置目录真实商业约束。详见 [18-E2多供应商并行适配与商业边界](docs/p4/18-E2多供应商并行适配与商业边界.md)。
- 独立安全检查无新可达 P0/P1，两项 P2 均实证 RED→GREEN：同 provider 其他安装的预扣收据之前能发 HTTP 字节，修复为两 sender 批准 stamp 同 installation 绑定、错误根扣量不退且0 HTTP；扩展预报最终显示过期/回拨之前产生 Completed/Err 不一致，移到最终 publish 前重验，过期 Failed。收紧 Windows 非阻塞 fixture 假 EOF 与 socket timeout，防止假成功。
- Visual Crossing 官方商业免费不允许每安装/BYOK/IP 叠加应用合计额度；多用户发行需共享受控后端或许可。MET 服务条款明确由有权限的人亲自接受，需真实可联系身份、缓存/条件请求、持久限流与受限重定向兼容。正式调度保持关闭，不能用注册、静态目录、模型解析或合成 TLS 宣称实际连接。
- 首次整合 native 562通过、1失败、1 ignored（另隔离 OCR 排除）；唯一失败在既有 IA1 归档提醒否决精确错误码断言，账号源码未改，原二进制同一测试独立重复10/10通过，增强断言输出实际错误以便追查，不放宽。最终全库同默认并发复验 567通过、0失败、1 ignored、1 OCR过滤，那个 IA1 测试也通过；前端356/356、Vue/Vite20.18s、实际Chromium33组、隔离启动 helper5/5、默认隔离 cargo check 通过。错误码104/26域/462非错误字面量1357次126文件，E0历史85 notRun+5负控、打包7/7。真实 Windows 构建及供应商仍另验。无真实 Key、供应商调用、健康档、main 或日用变更。

## 2026-12-25 · E2 商用单次当前天气 owner 与安全审查收尾

- 从 7912b18 凭据/额度底座接线：独立 Account/PublicCity 目的、原生一次性请求、actual peer/TLS 后额度预扣和精确 Key 读取、单次当前天气型值、固定署名与交付重验。只对独立 Windows debug + 显式隔离启动开放；默认包不注册实际业务命令。WeatherAPI 固定 query secret writer 合成候选仍禁止发送。未实际请求供应商、无真实 Key、未修改 main/日用。
- 独立审查未发现 P0；修复 1 项 P1（候选误触日用根、安装身份与 Key）及 4 项 P2（持久时钟高水位、额度预扣到首字节的期限、前端失效事件、设置页候选可用状态）。加严完整额度文件丢失仍拒绝重建，保守120秒任务+5秒启动余量，真实 socket 写检查5秒截止。只读原生状态无网络、额度首启与逐次授权分别确认。新二连接 SQLCipher 撤销期间模拟 OS 读拒绝交付。
- Windows 既有多源/定位修复 CI [51728824794](https://github.com/ybochuan/HealthDesk/actions/runs/51728824794) 全绿，347 前端、25 组 Edge、473 默认 Rust/1 ignored、45 bins、103 network、194 p4/1 ignored + 45 bins，构建通过。旧凭据候选独立 CI [51730753205](https://github.com/ybochuan/HealthDesk/actions/runs/51730753205) 终态 failure：已实读 job，495 默认 lib /1 ignored、109 network、210 p4/1 ignored、45候选 bins 均测试通过；默认 bins/build 编译 E0433，credentials.rs::for_weather 未按 p4_weather_credentials 模块相同 feature cfg 隔离。当前 3cef78a 已修复 cfg，云端无 feature 的隔离 cargo check 通过；仍待最新 Windows CI 51733137857 证明修复。
- 当前隔离 Linux SQLCipher 全库：533 passed、0 failed、1 ignored、1 filtered（真实 OCR 依赖排除）；前端356/356、Vue/Vite 27.36s、实际 Chromium 33 组、原生候选隔离启动 helper 5/5、默认原生隔离 check 通过、错误码104/26域/460非错误字面量1352次123文件、E0 85 notRun+5负控、打包契约7/7。最终 Windows Tauri/WinCred 构建/实机另验。详见 [17-E2商用天气单次请求候选与验收](docs/p4/17-E2商用天气单次请求候选与验收.md)。

## 2026-12-25 · E2 商用天气凭据、精确传输和本机额度候选

- 设置中心允许 QWeather 专属 Host 与 QWeather/WeatherAPI Key 独立保存、撤销及冲突处理；原生账号/安装/来源/修订绑定，Windows Credential Manager 持有真实秘密，合成测试使用 fake provider。1–128 ASCII 字母数字验证覆盖原生、UI 和合成传输；超长不截断为有效 Key、禁止注入、不回显，无真实凭据或请求。
- 专属 QWeather 精确固定城市/产品/Host TLS wire 候选与有限 gzip；仅测试可构造发送认证，生产调用保持拒绝。两商用源汇总本机滚动 24h/31d 额度 120/3600 次、不可退款、持久原子预扣及缺失/回拨失败关闭；本机上限不等于供应商全账号账单保证。WeatherAPI secret query writer、实际授权 owner、额度接线及实机调用尚未实现。
- 实测 Linux 隔离真实 SQLCipher 494 passed / 0 failed / 1 ignored（公开样本历史 replay）/ 1 filtered（真实 OCR）；前端352/352、vue-tsc/Vite43.38s、实际 Chromium 28组；统一错误码104/26域、445非错误字面量/1305次/120文件。完整 Windows Tauri/WinCred、真实商用源和系统定位仍候选待验；main/日用未更新。详见 [凭据](docs/p4/15-E2商用天气凭据与免费额度候选.md) 与 [额度](docs/p4/16-E2商用天气本机请求额度门槛.md)。

## 2026-12-25 · E2 Windows 合成回归阻塞定位与夹具修复

- [Windows CI 51723567033](https://github.com/ybochuan/HealthDesk/actions/runs/51723567033) 前端/Edge/错误码/契约及 OCR 准备成功，默认 Rust 470 通过、3 失败、1 ignored；显式 p4 候选 191 通过、同3失败、1 ignored。实读 job 159895760090：两次均为 Windows socket 10035 / WouldBlock，失败在 `p4_air_live/tests.rs` 合成服务接收、429 的同一夹具及 `p4_weather_live/tests.rs` 合成服务接收内，尚未到实际供给商或原生 Windows 位置的构建/实测。
- 根因是 Windows 接受非阻塞监听器连接可能继承 nonblocking；测试夹具直接 read_exact，设置 timeout 不会切换阻塞模式。参照已有 network_policy transport 测试，显式将 accepted socket 置为阻塞并设读/写有限期；监听器仍非阻塞有界 accept。不变更生产传输、不改断言、不降级、不忽略失败。Linux 隔离定向天气6/6、空气6/6（1 历史公开样本 ignored 前轮单验通过），再跑 Windows 独立候选 CI；未合并 main/日用，未启用真实供给商。

## 2026-12-25 · E2 多天气通道目录与 WinRT 定位候选（独立分支）

- 五种数据源在设置中心可选择：Open-Meteo、QWeather、Visual Crossing、MET Norway、WeatherAPI。原生设备级 CAS、严格固定目录和旧票失效；切换未接通的商业来源会阻断请求而非回退。展示双语许可/额度/功能/连接状态；不注册、不付款、不保存真实 Key。
- QWeather 新版 v1 固定专属 Host 公共天气/空气及独立官方警报 wire、有界 gzip；Visual Crossing 15 天固定城市候选；MET Norway 可变预报 period；WeatherAPI 1–3 天免费能力及严格缺测。仅用于合成契约和解码测试，不上线四家真实供应商，不伪造源采样、源时间或超计划能力。原生历史保存门槛仍只允许合成验证，真实长期保留权未取得。
- 独立 debug WinRT 一次定位候选（已保存意愿、前台系统授权、只提出审核公共城市、再次显式保存才改变设备偏好；锁/休眠/撤权/会话代次拒绝迟到、无精确坐标转发/持久化）。使用真实 windows 0.62.2/windows-future 0.3.2 对 WinRT adapter 交叉 MSVC 类型检查通过；外围 stub，不等同完整 Tauri Windows 构建或实机。
- [完整边界与商用接入顺序](docs/p4/14-E2多供应商设置中心与接入边界.md)；[天气历史保存门槛](docs/p4/13-E2b-15成员天气历史保存门槛.md)；正常 Release、main 和日用安装未启用。下一步实际认证、服务条款/配额和真实源物理验收；QWeather 首选，其他各自独立，不能以静态目录或合成测试宣称 E2 完成。
- 根整合：真实 SQLCipher 隔离 Linux 全库 470/470（1 OCR 排除、1 公开样本 replay ignored；前轮真实 replay 单独通过），前端 347/347、Vue/Vite 39.66s、实际 Chromium 25 组；错误码104/26域、442非错误字面量/1295次/117文件，E0 85 notRun+5 负控，打包7/7。Windows 完整候选 CI 与物理权限/真实商用来源另验，不作为已通过。 收尾独立审查修复安装标记遗失误重建及切源/撤权竞态，地点5/5、provider19/19、来源排序3单测+3浏览器复验通过；商用四源排前，原保存值不改。另 E4 第一轮独立 Windows CI 51719403489 全部通过（默认原生含 OCR、分析候选、Edge 与构建），物理 WebView2、真实来源不作通过。

## 2026-12-25 · E2b-12 空气质量开发候选、定位/预警内核与商用来源评审

- 继承 E2b-11 bb3416a，p4-air-live-candidate 独立 debug 逐次确认一次固定 CAMS global 公共空气 GET，先原生真实账号/安装/设备修订/OS 检查，分离天气许可、最大一分钟一发、单次交付、无额外 Key/真实精确位置/健康档/缓存。US-AQI 明示非中国量表，PM2.5/PM10 μg/m³，当前中国花粉不支持而非零，按模型有效小时独立失效；双语来源署名和明确未知，普通版关闭。
- 新增独立纯 Rust 定位内核（15 定位+11 现有 grants 合成红绿；已允许 OS 权限才取得一次性 grant、迟到/边界/精度拒绝，仅 City），QWeather 独立 transient wire decoder（新增10+7既有预报合成测试，完整署名和多替代ID、不把零结果当全市无警，尚无实际 Host/Key/网络/通知）；非真实 OS 定位或官方来源验收。E2b-11 公共源固定深圳直接匿名采样和真实解析通过，追加 native owner 实际公共端点试发 ai.networkUnavailable、云端 direct DNS 未解析而有代理，未绕过安全，Windows 真实网络待。
- 根整合 Linux SQLCipher426/426（1 真实OCR排除，1 公共天气样本 replay ignored 前轮单独过；独立空气公共样本 parser1/1），Web341/341，vue-tsc/Vite36.96s，实际 Chromium19组；错误码104/26域/108文件、428非错误字面量1251次，E0 85 notRun+5负控。用户优先商用免费接口：QWeather 中国、Visual Crossing 历史、MET Norway 全球预报候选、WeatherAPI 短预报备用；各自服务许可/额度及实际认证、保留/导出另核，Open-Meteo free 仅个人非商业。文档：[E2b-12 与商用来源](docs/p4/12-E2b-12空气质量与商用来源评审.md)。下一步 WinRT 位置实际接线、QWeather 原生专属 Host/Key/有界gzip和通知门槛、历史授权快照；当前 main、日用与真实档未动。

## 2026-12-25 · E2b-11 公共天气真实源开发候选

- 继承 E4 独立修复 1f7befb，增加独立 debug-only p4-forecast-live-candidate。深圳/北京公开参考点（不是设备位置），三条固定 HTTPS GET 逐次明确同意，原生授权期限/暂停/切档/切城、精确 native task 与交付重验；禁自动网络、重试、真实 Key、健康数据、持久历史。Open-Meteo 非商业开发用途并完整署名，当前模型估计不可冒充实况；未知官方预警不显示无警。[说明与许可](docs/p4/11-E2b-11真实公共天气候选.md)。
- 直接匿名公共深圳三产品真实响应成功，1/24/7 及单位/时区正确，原生 decoder 离线 replay 1/1 通过；真实源与受限 transport 端到端独立验收。新原生 5/5（冻结 HTTP 实际回环、无多余 headers、单次、ABA/锁、缺报/取消/迟到），合并 Linux SQLCipher 389/389（1 OCR 过滤、1 真实样本 replay ignored；后者单独1/1），Web337/337，Vue/ Vite build39.27s，Chromium 16 组（live3、weather3、synthetic4、settings3及settings-integration3），错误码104/26域/103文件/416非错误标识，E0 85 notRun+5负控。此轮未运行真实 Windows/Tauri/OS 定位或真实成员外发，未修改 main/日用。公开天气原生实接补验另记。
- 下一步空气质量独立候选（CAMS global，US-AQI，花粉中国缺测）、Windows 定位、官方预警及通知、许可历史快照；并行完成预研不等于真实源已启用。保持 E4 CI 独立。

## 2026-12-25 · P4 E4 第一轮整合审查及定向修复（独立候选）

- 固定 main aec0da5，按 [E4 验收账本](docs/p4/10-E4整合验收账本.md) 逐一对齐冻结 E0 85 项：56 合成覆盖、23 部分、6 待实现/物理/真实服务；此分类不是生产验收通过率。E0 原样 notRun。修复天气远期 JS 定时器溢出、原报告未变时参考库换版仍能授权明文导出、拼错 smoke 模式误跑默认、设置回归过早判断窄窗入口；新增 AI 用量和费用未知双语状态、空气/花粉缺测与零 SQLite 往返和删除派生不改原报告字节验证。
- 本轮隔离 Linux SQLCipher 384/384（真实 OCR 1 项排除；无 Windows/Tauri/系统 Key 实测），前端 333/333，vue-tsc/Vite 构建通过，基线 12 个 Chromium suite/50 组和变更后定向 6 suite/22 组通过；打包7/7、错误码104/26域、412 个非错误标识、E0 85+5 负控。RED/GREEN、证据边界和后续 Windows 明确模式见 [P4 进度](docs/p4/PROGRESS.md)。新 Windows 原生/Edge CI 单独复验；不等于 Windows 原生 DPI、系统通知、真实供应商或计费通过。主线及日用安装不改。

## 2026-12-25 · E2b-10 预警状态与来源展示的隔离验证

- 隔离预报卡新增合成预警区，标明来源与城市参考点范围，区分生效、已撤销、已到期、尚未生效和过期；来源明确报告无预警与未取得有效信息分开显示，缺报不显示“无预警”，撤销或替代的旧公告不再有效，换城清空旧公告。
- 前端 330 项、四组浏览器、V2 原型和隔离 WebView2 通过。[专项验证](docs/p4/PROGRESS.md)。未开启真实天气、定位或通知，未更新日用安装；真实预警源仍待许可与验收。

## 2026-12-24 · E2b-9 逐日与逐小时预报联动

- 隔离预报卡可从七日预报选择日期，按城市当地午夜筛选已取得的逐小时时段，支持返回全部 24 小时。超出范围明确提示，缺测不补值，不发起额外请求。
- 前端 327 项、四组浏览器、V2 原型和隔离 WebView2 通过。[专项验证](docs/p4/PROGRESS.md)。下一步 E2b-10 预警状态与来源展示的隔离验证。

## 2026-12-24 · E2b-8 首页天气摘要与工作台联动

- 隔离调试首页的天气入口显示合成城市摘要，可用键盘进入详情。保存城市、暂停或恢复后返回首页重读，过期隐藏读数，锁定清理。日常构建没有启用预报、定位或联网。
- 前端 327 项、四组浏览器测试和 Windows 合成预报流程通过。[验证记录](docs/p4/PROGRESS.md)。下一步 E2b-9 按城市当地日期联动逐日与逐时预报。

## 2026-12-24 · E2b-7 Windows WebView2 合成预报验证

- 隔离调试程序已通过真实 Tauri IPC 显示合成天气。验证城市切换、产品缺报、暂停和锁定后的迟到响应，普通构建不注册预报测试命令。未请求真实天气或改动日用版。
- 前端 327 项、Rust 385+45 项、四组跨层浏览器测试、V2 原型、隔离及默认 Windows 桌面回归通过。[复现与验证范围](docs/p4/PROGRESS.md)。下一步 E2b-8 首页天气摘要与工作台联动。

## 2026-12-24 · E2b-6 原生预报解析到界面的隔离验证

- 在测试环境将 Rust 合成响应经 Open-Meteo 解析器交给 Vue 预报卡，校验城市时间、降水单位、独立失败和会话失效。未启用真实联网、预报 IPC 或持久保存。
- 前端 327 项、Rust 设置候选 385+45 项、四组跨层浏览器验证、前端与原生构建、V2 原型及 Windows 桌面回归通过。[测试范围与下一步](docs/p4/PROGRESS.md)。

## 2026-12-24 · E2b-5 隔离合成预报卡

- 天气工作台完成当前模型估算、24 小时和 7 日预报的展示组件，支持城市切换、分产品过期、缺测和键盘导航。只有独立浏览器测试提供合成数据，常规入口无预报读取器，未开启联网、定位或持久保存。
- 前端 325/325、构建、四组隔离预报卡及工作台浏览器回归通过。[验证范围和下一步](docs/p4/PROGRESS.md)。

## 2026-12-24 · E2b-4 天气来源选型与许可核对

- [选型记录](docs/p4/09-E2b-4天气数据源选型与许可核对.md)列明五类产品、署名、时效、用量及接入条件。Open-Meteo 优先做模型预报合成展示，和风天气保留为预警候选。未取得可靠发布时间，不写真实预报快照。和风开发者协议全文未读到，长期留存和导出待核实。
- node docs/p4/check-contract.mjs、node p1/web/scripts/error-codes.mjs --check、p1/web npm test（323/323）通过。仅更新文档，未调用天气接口、启用定位或修改日用版。下一步 E2b-5 隔离合成预报卡验证。

## 2026-12-24 · E2b-3 城市切换、收藏与预报缓存按日查询

- 天气候选工作台可编辑本机城市和收藏，保留其他设备偏好。原生缓存支持按城市当地日期筛出逐时与逐日预报，限合成验证，未向工作台提供实际预报。
- 前端 323 项、Rust 设置候选 383+45 项、前端与候选构建、原型与双语工作台浏览器检查、Windows 设置候选和 V2 合成回归通过。详见 [P4 专项进度](docs/p4/PROGRESS.md)。下一步进行真实天气源许可与留存条件核对，未开启联网或定位。

## 2026-12-24 · E3c-4 跨模块本地组合查询

- 结构化问题按记录日期匹配，支持全部、任一、最低条数和排除条件。按日呈现符合条件的原始记录，并显示结果中可唯一定位的既有链接。详见 [P4 专项进度](docs/p4/PROGRESS.md)。
- npm test 323 项、前端与候选构建、双语浏览器测试、node design/v2/check.cjs、Windows 合成时间线两组与 v2 桌面回归通过。未改变默认开关或模型权限。下一步核对 E2 天气环境工作台及日期快照的缺口，真实联网另验。

## 2026-12-24 · E3c-3 多维时间线新增三类本地记录

- 饮食、生活指标和口腔健康可按需加入时间线查询、周期对比及原记录回查，默认不勾选。就诊摘要与模型请求范围保持不变。沿用 p4-evidence-candidate。
- npm test 320 项、前端和调试构建、双语宽窄浏览器、设计原型、Windows 新旧时间线和 V2 合成回归通过。详见 [P4 进度](docs/p4/PROGRESS.md)。下一步推进跨类别本地查询和来源核对，真实厂商及发行另验。

## 2026-12-24 · E3c-2 周期对比与来源回查

- 时间线支持等长前期与两个完整自然月、季度、年度对照。各类别并列记录条数，另列覆盖天数。新增原始记录定位和就诊打印问题备选，未新增外联、存储或导出权限。沿用证据候选开关。
- npm test 319 项，npm run build、node design/v2/check.cjs、双语工作台浏览器检查、Windows 合成时间线与 V2 调试回归通过。详见 [P4 进度](docs/p4/PROGRESS.md)。下一步可补充饮食和生活指标来源，真实联网与发行另验。

## 2026-12-24 · P4 合入与 E3c-1 本地多维时间线

- main 从 27a4335 快进至 9b65675，保留 Windows 更新及 P4 各项默认关闭。E3c-1 在 main 开发，仅已有证据候选工作台显示。详见 [P4 进度](docs/p4/PROGRESS.md)。
- 本地按记录日期查看多类事实、同日出现和无记录区间。就诊摘要继承时间与类别，重新读取当前成员快照，仍需单独预览和确认导出。没有增加外联、模型输入或写权限。
- npm test 316 项，npm run build、原型检查、模拟 IPC 宽窄中英文和 Windows 合成 p4-timeline-candidate 桌面检查通过。后续继续补充跨模块来源定位及周期比较，真实服务商及发行未验。

## 2026-12-24 · P4 主线集成审查

- 核对 main 27a4335 和独立候选 f0ee5c9 的共同历史，修复旧详情请求误消耗新许可的问题，补充默认及分层构建的原生拒绝测试。默认 Rust 381+45、前端 314、打包契约 7 项通过。详见 [P4 专项进度](docs/p4/PROGRESS.md)。
- 本轮评审范围为默认关闭的候选代码。后续整合需复核远程基线，真实厂商、计费、发行与日用安装另验。

## 2026-12-24 · P4 E3b-3 成员分析报告（独立候选）

- 在 022af3e 上接续开发。成员 SQLCipher 追加存档、历史详情与原文页行、来源修订过期、逐版本授权 JSON 导出及删除，备份恢复同步。默认关闭，未改日用安装。详见 [P4 进展](docs/p4/PROGRESS.md) 和 [实现说明](docs/p4/08-E3b-3成员分析报告.md)。
- npm test 314 项、npm run build 和 Windows 合成 WebView2 IPC 通过。后续另验真实厂商和发行环境，未使用真实健康档案。

## 2026-12-24 · P4 E3b-2 独立候选：真实协议、逐次授权和证据校验

- [真实请求与逐次授权](docs/p4/07-E3b-2模型请求与实际发送授权.md)：现有 native 保存profile、精确TEST_OK及成员/来源/配置/Key/设备/参考/任务版本绑定；完整固定三协议正文预览、敏感/费用/可能转发独立确认，原生真实受限transport，拒未知公网、无任意header/正文、无自动重发；严格内层证据输出和HTTP安全分类，失败不返原文，只整理程序事实。独立候选默认关闭；未调用真实服务或健康档案，未实现派生保存/导出。
- 根Linux隔离原生377/377、Web314/314、实际Chromium30组、构建/打包7/7，独立P0/P1复查、429分类/快速且严谨参考库gate修复；真实Windows新CI与经用户明确同意的本机独立候选验收待实测。前序Windows原生通过但CDP未启动，不能当GUI通过。不改main/日用/真实健康数据。完整证据见[P4进度](docs/p4/PROGRESS.md)。


- P4 运行层 Windows CI 51571648260：真实默认342+45、设置/runtime各71、三构建及合成WinCred回环通过，三个WebView2 CDP均未启动；待物理隔离桌面验收，详见[P4进度](docs/p4/PROGRESS.md)。

## 2026-12-24 · P4 E3b-1 独立候选：报告证据和本地确认

- [报告证据与本地确认](docs/p4/06-E3b-1报告证据与本地确认.md)：原生确认态与版本、显式1/2报告最多32行、随机alias和闭集指标/原单位，内外分离，明确遗漏及不足禁确认，缺可比条件不做差量。实际成员、配置/设备/安装/Key与参考版本代次冻结；一次性本地确认，无模型请求、分析结果/存档，不冒充匿名。严格模型结果 schema/引用/固定模板内核，错误码 ai.evidenceRejected，不回显正文。
- 根 Linux 隔离原生363/363、Web309/309、实际Chromium26组、构建、包装7/7。新增 Windows 客观隔离 native IPC smoke 待 CI。独立复查补生命周期清除和参考库ABA、拒旧回执；本机只读确认工具链齐备及主线干净，未运行/安装，不改真实档案。完整证据及失败复跑见[P4进度](docs/p4/PROGRESS.md)，main/日用不动。

- P4 设置/探针修正的 Windows 复验51568326248：实际原生335/335、bins45/45、构建及WinCred和修正fixture通过；真实WebView2 CDP仍未启动，候选桌面未跑，新运行层CI分开跟踪。见[P4进度](docs/p4/PROGRESS.md)。

## 2026-12-24 · P4 E2b-2/E3a3-2 候选：原生运行层、三段连接测试和天气工作台

- 独立候选：按[运行层契约](docs/p4/05-E2b-E3a3联网运行层与阶段测试.md)将保存配置接入原生授权和固定三段探针；明确可能计费的 TEST_OK 单独确认，无自动联网/健康数据。天气工作台只读本机偏好和诚实未发布状态。默认构建不开放，设置候选与运行候选独立。
- Linux 隔离原生340/340、Web302/302、真实Chromium18组、构建/包装7/7，独立审查修复超时状态与异步交付晚到拒绝；Windows真实候选未验。前一 Windows 配置 CI 334+45及构建通过但 CDP未启动，保留失败并新CI独立执行 native 与真实桌面。完整测试范围与失败/复跑证据见[P4进度](docs/p4/PROGRESS.md)。不改 main、日用、生产联网、位置或用户健康资料，D6/P5独立。

更新于 2026-12-23 · Windows x64 · P0 本机验证已收尾，P1 已接通日常记录修订与恢复、冲突自动刷新、离线 OCR、CSV / XLSX 批量导入、复查提醒、就诊摘要与范围导出、体检参考区间展示与表头明确的报告参考区间提取，P2 已接通多来源睡眠 CSV 导入、运动及 TCX 确认导入、作息、病程、就诊、实际用药与不良反应、复查、用药和作息本地提醒、稍后提醒及通知中心；错误码体系 v1.1 已完成 A 阶段（规范、注册表与门禁）、B1（Rust 规范码常量、前端统一错误入口与首批旧串迁移）、B2（后端逐域替换与前端分散映射收口）及 C 阶段（对象化错误载荷、结构化日志与公开清单）

[协作指南](AGENTS.md) · [验收矩阵](docs/03-实施与验收矩阵.md) · [设计审阅](design/v2/index.html) · [P0 验证](docs/05-P0技术验证报告.md)

## 2026-12-24 · P4 Windows 合成探针 fixture 兼容修复

- E2a-2 Windows 专项及真实合成 WinCred keyed 回环通过，完整321/322因 synthetic server 的 accepted socket 继承非阻塞（10035）失败。仅测试 fixture 显式转阻塞；Linux模拟红后 owner 7/7绿，当前候选全库334/334重验通过。详见 [P4进度](docs/p4/PROGRESS.md)。

## 2026-12-24 · P4 E2b-1/E3a3-1 独立候选

- 天气/隐私设备偏好与账号级 AI 配置、Key 原生保存撤销及候选设置接线；工作台配置入口、默认10类66项不变，真实联网仍关闭。Linux隔离原生333/333、Web296/296、Chromium新增3+既有8通过，Windows待验。详见 [P4进度](docs/p4/PROGRESS.md)。

## 2026-12-24 · P4 E2a-2/E3a-2 独立候选

- 固定天气源实际协议合成适配、凭据晚读与精确 native 目标授权、三阶段探针及迟到交付门；无真实外网、Key、位置、健康信息或业务 IPC。Linux 隔离原生321/321、前端290/290通过。E1c Windows 全量通过，本轮Windows待验，详细证据见 [P4进度](docs/p4/PROGRESS.md)。

## 2026-12-24 · P4 E2a-1/E3a-1 独立候选

- 天气原生数据模型及公共 SQLite 持久缓存、13 项 AI 服务预设与三协议合成连接验证解析完成候选；38/38原生专项、Linux隔离293/293、Web290/290通过，103规范码（含未分类服务拒绝），真实联网/Key/UI未开放。见 [P4 进度](docs/p4/PROGRESS.md)。

## 2026-12-24 · P4 E1c 独立候选

- E1c 受限原生 TCP/TLS 与 HTTP 有界传输完成候选，真实合成回环、冻结请求、权限门与取消专项80/80；无生产 IPC/真实数据联网。详细证据、当前测试与 CI 待验见 [P4 独立进度](docs/p4/PROGRESS.md)。

## 2026-12-24 · P4 E1b 独立候选

- E1a Windows 完整 196+45、Web290 已通过；E1b 原生账户权限与账号 SQLCipher 元数据/Windows 凭据安全存储完成候选，合成家庭恢复隔离、并发撤权和 key revision 复核已验，Windows 系统凭据实跑及完整 CI 单列。见 [P4 独立进度](docs/p4/PROGRESS.md)。

## 2026-12-24 · P4 E1a 独立候选

- S5 已合入 main 27a4335；P4 分支同步。联网权限与任务状态内核纯逻辑 25/25、Web 290/290，92 码/26 域检查成功；未注册 IPC、未触发真实联网。完整 Windows CI 待验，具体实现与证据见 [P4 独立进度](docs/p4/PROGRESS.md)。

## 2026-12-24 · 设置中心 S5 旧入口收口（候选）

- 基于已联合验收的 main 681f409。10 类 66 项登记、原生权限、既有候选和延期项保持不变；移除 Desk 旧设置弹窗及兼容按钮、重复文案和样式。语言/主题、人体、提醒与规则、候选私密、公共参考、程序更新说明均已在设置中心接通；保留其独立业务对话框，不改原生 IPC、库、签名或默认联网策略。
- 原有桌面回归脚本中依赖旧弹窗的选择器迁入真实 SettingsCenter 分类与控件。保留用药规则/写入拒绝回读、提醒定位、锁定、候选门、主题及焦点恢复断言；真实工作台隐藏时不测试其几何。新增唯一设置入口的结构回归，先红后绿；不使用生产测试后门。
- 云端前端 286/286、类型检查与 Vite 生产构建、打包契约 7/7、错误码 88/25、脚本语法及 diff 检查通过。
- Windows CI [51506556741](https://github.com/ybochuan/HealthDesk/actions/runs/51506556741) Edge 24 套/V2、Rust 171+45、普通 WebView2 10/13；D2 960px 展开侧栏溢出断言失败，D5 两组因 CI 隔离目录漏复制 TS 投影与依赖在入口前终止。第二轮 [51510581050](https://github.com/ybochuan/HealthDesk/actions/runs/51510581050) 补齐 CI staging 并加几何诊断，普通 13/13（D2 通过），候选编译通过却误分发默认隐藏门测试，原授权场景未执行。
- 第三轮 [51514724784](https://github.com/ybochuan/HealthDesk/actions/runs/51514724784) 修正 CI 模式分流、两阶段真实 Medium 非管理员运行。Edge 24/24 + V2、Web 286/286、Rust 171+45、默认构建 13/13（D2 连续通过、D4、D5、提醒和 B2 隐藏均通过；SHA256 1FD231CE4EC41F266CC8AFFEDD2306D41EB19DA629901F32FF6BADAC149CBE34）。显式候选构建 SHA256 B75A0C93BAF14438636B6D63170BF155237047CE56E07165A24B33CC3C7DB363，安全卡授权 1/1 通过；B2 已通过禁用期间隐私、普通导出、重新授权与内容清除，但后续重新进入成员时设置入口脚本等待 chrome-more 超时，整个 B2 场景未通过。
- 复核 App 的原生窗口调整期间 member-actions=false，宽窗此时 workspace-settings 与 chrome-more 均未创建；原 helper 在两者未就绪时直接依据 isVisible=false 点击仅窄窗存在的 chrome-more。修复仅真实桌面测试 helper：等待真实可见的两个设置入口之一再判响应式路径。合成延迟窗口夹具在旧 helper 宽/窄均重现失败，修改后两种路径均通过；新增两个回归测试，Windows 全量复验待结果。未改产品、原生授权和任何原有业务断言。
- 第四轮 [51519195963](https://github.com/ybochuan/HealthDesk/actions/runs/51519195963) Web 288/288、Rust 171+45、Edge 24/24 + V2、编译与打包契约通过。普通 12/13，D2 首次间歇错误复现：960×720 展开侧栏，main 826/681、chart host 611 而 SVG 791（超宽180px）。其余普通场景通过；显式私密候选 B2 与安全卡均 exit0（2/2，普通权限 Medium），证明重新进入成员后 helper 时序补丁有效。D2 问题不能按已通过处理。
- D2 根因证据：SVG 仍持有折叠侧栏时宽度，Vue 布局先变化，ECharts ResizeObserver 未完成实际 resize。Trend/LabTrends 共用可见正尺寸辅助，隐藏期间不以零尺寸初始化/resize，恢复后重绘或显式按当前 host 尺寸 resize；仅图表渲染宿主局部 contain:inline-size + overflow:hidden 限定过渡帧，不隐藏工作台溢出、不裁切整个页面，保持焦点与证据。新增 2 条尺寸单元、V2 浏览器确定性过宽 SVG 注入（必须实际比 host 宽180，assert main 无溢出；恢复后等待真实 SVG 与 host 相符）、D2 保留即时原断言 + 验实际图形尺寸。第五轮完整 CI 待结果。
- 第五轮 Windows CI [51523817722](https://github.com/ybochuan/HealthDesk/actions/runs/51523817722) 两项 job 均成功，实际日志复核：Web 290/290、Rust 171+45/216、错误码 88/25、打包契约 7/7、生产 Web 构建、Edge 24 套及 V2 设计检查均通过；普通原生 13/13（含 D2 原即时溢出断言及实际图表尺寸、D4、两组 D5、提醒、剂量及默认 B2 隐藏），显式授权候选 2/2（B2、安全卡）。两阶段均 Medium 非管理员 S-1-16-8192，默认构建 SHA256 `29B0AEEB396B00BC644B50A6FE32784F6B739B313A78391227B20BDDAD7B2054`，候选构建 SHA256 `61A863FA91DB2D98DA239E3893F98FF364609009DA3873FA0C81B4EF11A67D55`。CI head `4b3ffd7e4dea54dbad7b44af5a5853a726ec7ce7` 与产品 head `3a97d6152ac7216aed68d5601b3db369aa0935af` 相比仅新增专用 workflow 和 Medium harness，不包含产品差异。D2 最终完整回归通过，不将此前失败抹去。S5 达到候选合并评审门槛，等待用户明确批准。
- 物理窗口、锁屏休眠、真实通知、干净安装与 D6 签名门槛不变，未合入 main、不覆盖日用版。

## 2026-12-24 · 设置中心与 OCR 修复联合候选

- 用户确认推进联合主线回归；以 main d4f213f、设置 PR #7 262ea6a、OCR PR #8 e177689 为明确输入，保留两支历史及各自进度；合并仅 PROGRESS.md 有共同修改，Git 自动合并无冲突。
- 独立验收：设置中心 Windows CI 51481716579 与 OCR Windows CI 51485747498 均通过。后者 Web 256/256、生产 Web 与原生构建、普通权限 WebView2 合成 PDF 原文定位及实际离线 OCR 流程通过；采样人员/报告日期误归属专项由合成 OCR 行测试覆盖。既有十页矩阵、本机多院样本未重跑。
- 联合验收完成：产品候选 c6b2150（树 aea9a2a）及 Windows 测试脚本兼容性修复 eff7698（树 5b1df71）。Windows CI [51501014228](https://github.com/ybochuan/HealthDesk/actions/runs/51501014228) 实际通过 Web 284/284、Vue 类型及 Vite 生产构建、错误码 88/25、打包契约 7/7、Edge 设置入口三组、Rust 171+45/216、默认 native debug build。S4 设置及 D4 文本/扫描 OCR 两个原生 WebView2 smoke 均以非管理员 Medium (S-1-16-8192) 独立合成档案运行，构建 SHA-256 同为 C5C396AE0DF5A195DF14522B9D97E923F08B48F7DA8B157AE840E15D03F09CE5；真实设置持久化／重置、隐私、备份、禁用更新与 PDF 90°锚点、人工确认前不得进入趋势和实际 OCR 疑点标记通过。
- 首轮全量 Windows Edge CI 51501191637 为 23/24 套通过，settings-center.browser.cjs 在执行界面断言前因 Windows 绝对路径动态 import 报 ERR_UNSUPPORTED_ESM_URL_SCHEME。eff7698 仅将测试脚本改为 pathToFileURL(...).href，产品源不变。第二轮 [51503500852](https://github.com/ybochuan/HealthDesk/actions/runs/51503500852) 24/24 套通过（设置外壳五视口、真实入口三组、权限/家庭/参考/更新/键盘等），V2 设计检查通过。两次验收的 CI harness/workflow 不进产品树，原生 CI 与最终合并候选除测试路径修复外产品源一致。
- 按用户 11:27 指示，联合验收通过才推进 main；此记录不代表物理 Windows（DPI/多屏/锁屏/休眠/真实通知）、真实多院报告及设备、干净断网安装/备份恢复或正式签名升级通过。保留程序更新默认关闭，不覆盖本机日用版、不接触真实档案。

## 2026-12-24 · 设置中心 S4（综合审查及候选冻结）

- 逐项核对 10 类共 66 个设置描述，新增实际交付状态（已接通 50、只读政策 4、候选 5、延期 3、草稿 4），修正默认启动概览、窗口记忆默认关闭、作用域和重置边界；完整矩阵见 [S4 集成验收及冻结](docs/31-设置中心集成验收及冻结.md)。
- 修复离线保留版本回滚因源未配置而无法检索、更新本机状态刷新跳页、备份回执读取失败掩盖历史确认、程序与参考库公开回执投影；新增只读网络能力概览，搜索结果焦点在键盘/高对比度可见，控制按钮有独立可访问名称。隐私、更新、同步、备份与成员授权的原生规则不放宽。
- 云端：Web 282/282、类型与生产构建、错误码检查、打包契约 7/7 通过；独立 SQLCipher 原生逻辑 170/170（Windows GUI/真实 OCR 不在这个执行环境），参考库实际签名合成 11/11。S4 整合初轮 23 套浏览器脚本通过（包含 12 组模态键盘布局），新增全量注册表回归发现 TDesign 的全局 tabindex=-1 !important 抑制搜索行焦点样式，局部覆盖处理；最终生产构建新增 3 组通过（1440×900 中浅普通 59 项、853×480 英深候选/高对比度 66 项、720×480 中深普通/高对比度 58 项），无越权入口、无外部请求、焦点边框和能力刷新断言均通过；在最终 CSS 上另复跑设置外壳、入口、业务路由、导航、偏好、支持、参考焦点七套脚本全部通过。
- S3c Windows CI 51471179687 全绿（默认171+45、既有候选179+45、更新器48及编译）。最终 S4 Windows CI 51473791142 前端282/282、Edge 三组、原生171/171及默认编译通过；隔离 WebView2 smoke 首次 ECONNREFUSED。诊断 51478026599 证实 Runtime 158 的调试端口参数在管理员环境被过滤；普通权限对照 51481716579 通过，父高完整性、子 Medium 非管理员，同一构建程序哈希一致，真实设置中心 smoke 完整通过。不改应用安全配置、不降低 Runtime 版本。
- PR #7 合并评审：原 head a77c861 基于 main d4f213f、18 提交、无落后及冲突；与实际 S4 CI 产品代码一致。仅证据文档更新。旧设置兼容入口保留；Windows 物理 DPI/多屏/圆角/停机锁屏/通知、D6 签名升级等独立待验，不自行合并或覆盖日用版、不读取真实档案。新发现 OCR 日期误识别为既有独立巡检修复，非 S4 变更。

## 2026-12-24 · 设置中心 S3c（程序更新与医学参考更新）

- 程序更新独立显示实际程序版本、候选/禁用/本机信息不可用、上次尝试实际运行版本的已更新/旧版/未知三态、本次运行最近检查结果。重新读取本机信息不联网。登录成员仍只可查看与显式返回家庭菜单、退出后才进入原更新入口。
- 签名更新候选原生下载逐 64 KiB 有界读取，512 MiB 上限，单次 32 hex ID 绑定版本。真实已接收字节、已知总长度百分比与未知总量不定进度、接收完成后独立验签；只有原生验证后发布并返回 true 才允许安装。取消与内存发布互斥，旧 ID 拒绝，原生完成后才确认取消（阻塞 I/O/验签需等待结束）；不写未验签文件。对话框关闭可重新打开继续查看，查更/下载/安装期间阻止登录提交，锁定/代次失效优先。安装增加绑定目标版的二次确认，原生再次核对同源清单、签名、OS 与 signed-out。正常构建 IPC disabled，无自动联网、无正式发布。
- 参考库继续使用独立单例、离线本机读取、明确联网查更及安装；显示当前/候选/本地可回退版本、源配置、撤回、最近检查和实际变更。未知/变化状态清旧候选，未配置不执行联网；回滚确认绑定当前及目标，两者同时由原生事务验证，未满足不得发布。版本状态无法确认时仍隐藏内容。原始报告与个人记录不涉入。
- Windows 旧专项 CI 复核：S3a 51462789541 普通和候选原生/编译均通过；S3a-2 51465144293 原生 166/166 但 bin 编译 E0107/E0599（desktop_close_policy 状态别名错误）。本轮改为实际 tauri::State；S3b 51468307091 原生 167 通过、1 失败（ocr_reads_synthetic_scan_and_keeps_coordinates 新固定图 report.ocrFailed）；改用先前 Windows 通过的完整仓库合成 OCR 样本（内置 b64 与 p0 合成文件逐字节相等），必须识别“采样日期”、固定合成日期、至少 40 行及有效坐标/置信度，不放宽验收、不写真实档案；该修复与 GUI 编译仍需 Windows 候选 CI 确认。
- 云端最终 279/279 Web、错误码门禁 88/65（非错误字面量 271/881，70 文件）、打包契约 7/7，隔离 SQLCipher 170/170（含下载已知/未知长度、取消读取/验签边界、旧 ID、限额），另实际 reference/catalog 签名合成测试 11/11（含过时当前版本拒绝、回退），最终构建及浏览器：vue-tsc/Vite 与 9 套 Chromium 27/27 组通过（模拟 IPC；含取消、后台重开、签名与恢复门槛）。隔离原生不包含 Tauri Windows GUI 和 OCR runtime；Windows opt-in updater overlay 编译及实际签名 VM 升级分别待验。不改 main、日用安装或真实档案。
- 下一步 S4 全面集成审查及验证、规范与验收矩阵同步；D6 签名与实机发布仍单独排期。

## 2026-12-24 · 设置中心 S3b（数据、OCR、关于与诊断）

- 数据：家庭存储统计和完整性检查通过原生 leave 换取家庭菜单票据，旧成员票据拒绝。仅统计账号与成员已知非空加密数据库及三类备份文件（合计字节、数量、最近文件修改时间），不递归扫描、跟随重解析点或枚举私密对象。可选现存 .hdb/.hdfamily/.hdcab 并输入各自独立备份口令；只读检查成员数据库/密文、家庭容器/清单/分块 SHA 与柜清单/账本摘要，不恢复、不解锁私密原件、不声称替代独立逐件比对。
- 最近成员备份：原生备份发布成功后在现有账户 SQLCipher 事件表记录 member.backup 审计回执，读取只按当前有效成员；没有可信旧归属则明确无回执，家庭目录修改时间不冒充个人备份。已成功发布的备份不因回执写入失败而删除或假装未备份；本次会话显示实际确认完成时间，回执长期读取仍以原生为准。恢复新账号不继承旧成员的备份回执。
- OCR：PP-OCRv5 Mobile/ONNX Runtime 固定 CPU；读取真实 engine initialized 状态，固定内置 HEALTHDESK 字样测试图执行识别，原生授权前后复核；不接触真实报告、不生成健康候选。真实 OCR runtime 单元新增固定图验证，待 Windows CI。GPU/自动策略和临时缓存清理未开放；未定义、未验收的缓存白名单绝不删除模型、参考库、档案、原件或备份。
- 关于与诊断：实际应用版本、架构、Tauri WebView 运行时版本（缺失为空）、当前成员数据库 quick/cipher integrity、OCR 初始化状态，明确区分引擎初始化与专项识别通过。诊断预览严格五字段、二次明确确认、原生重新生成及对比，固定本机 support-diagnostics 目录无覆盖发布；不导出健康值、原输入、口令、token、路径、记录 ID、图片、私密模块或日志。错误码目录支持本地搜索；失败只显示注册表文案及符合 32 位十六进制的追踪号，复制不带原始错误。品牌字体/图标已核实许可声明，完整发布许可和法律条款标草稿/待定，项目主页仅明确点击。
- 验证：前端 275/275、vue-tsc/Vite、错误码门禁 88/65（非错误字面量 272/880，69 文件）及 git diff --check 通过。真实 SQLCipher 隔离专项 2/2（包括三类备份正确/错误口令、菜单/成员跨票据拒绝、跨账号隔离、重新登录后成员回执及脱敏导出守卫）；中间全库并发重编译时三个硬中断子进程测试报 storage.failed，固定最终二进制逐项复验 3/3 通过。固定二进制最终全库和浏览器回归结果：167/167 通过（204.53 秒），14 套 Chromium 35/35 组通过（中英深浅、窄窗；模拟 IPC）。隔离库不含 Tauri GUI 编译及单个实际 OCR runtime 测试，Windows 原生编译/物理验收单列。
- 未改 main、日用安装、真实健康档案；S3c 继续程序更新独立状态与资料库更新/回滚状态，S4 全面验收，D6 签名、覆盖升级、自启动卸载及实机待办保持。

## 2026-12-24 · 设置中心 S3a-2（导航个性化与窗口行为）

- 成员导航顺序及显隐写入现有加密 workspace_preferences 事件，完整 18 项枚举校验，概览不可隐藏；候选模块继续受原生能力门槛控制。可按名称恢复隐藏入口，窄窗可查看全部；支持键盘上下排序、保存/取消、独立重置。成员切换互不影响，旧事件未带导航字段时保留原值；备份恢复复核通过，不改档案 schema。
- 本机窗口记忆为默认关闭的独立设备偏好，用户开启后只持久化正常工作台物理坐标、尺寸及缩放，恢复时沿用当前显示器工作区约束；不记录登录小窗、最大化或最小化状态。关闭时自动模式沿用现有提醒托盘规则，另支持明确选择始终收起托盘；原生只读/写入自有标记、有失败回读，仍保留授权锁定与明确退出，不会因新偏好终止既有提醒。
- 开机启动尚未开放写注册表：当前正式安装流程缺卸载清理闭环，待 D6 完成归属标记、升级卸载和真实 Windows 验证后再接通。界面明确说明，不展示虚假已启用状态。
- 前端 272/272、vue-tsc/Vite 构建、错误码门禁（88/65，非错误字面量 269/866，68 文件）、git diff --check；18 套 Chromium 共 45 组通过（模拟 IPC、中英/深浅/窄窗）。专项 2 组包含导航排序隐藏/搜索恢复、成员隔离、重置、关闭策略失败回读和开机项不可用。隔离真实 SQLCipher Rust 库 165/165（含新专项 2/2；与 S3a 相同临时环境排除 Tauri GUI 构建及单项原生 OCR runtime 测试）。Windows 原生命令编译与窗口物理验收不能由模拟结果代替，仍待实际验证。
- 本轮仅设置候选分支，不改 main、日用安装或真实档案。下一阶段 S3b：数据存储、备份、OCR 与诊断；S4 实机全量回归后再考虑收起旧兼容入口。

## 2026-12-24 · 设置中心 S3a（显示与成员首页个性化）

- 本机非敏感偏好独立版本化白名单：标准/紧凑布局、90/100/110/125% 常用界面字号、系统/减少动效、总览/历史/日历默认启动页（只在已进入成员时生效）。系统减少动效优先，CSS/图表淡入/人体过渡同步；打印与原生窗体边界不缩放。写入未确认时界面保持原值，默认重置需先预览并再次确认，不改语言、主题、健康记录或授权。
- 当前成员默认总览及首页卡片使用原生 workspace_preferences 命令，成员 SQLCipher 现有 member_records 新增独立 preference 事件，独立 revision、操作 ID 幂等、严格枚举和 4–6 张互异已知卡校验、原生会话前后验证。无新增任意 SQL/万能设置写入，旧全局 ui.view/ui.cards 不再读写或跨成员复制，已有人体关联与可见性不变。未读取或保存失败不假成功，冲突重新读取后提示核对；临时切总览不改默认。成员重置只写当前成员默认趋势/四卡。原备份完整性哈希和恢复重建含偏好事件；旧代码不识别新事件时拒绝重建，不静默丢数据，正式升级前仍验。
- 前端 268/268、vue-tsc/Vite、错误码门禁（88/65，非错误字面量 269/864，67 文件）、git diff --check，16 套 Chromium 共 41 组通过（S2b 37 + S3a 2 + V2 交互 2）。新用例覆盖重启保留本机偏好、存储写失败、成员切换和版本冲突、卡片持久化、独立恢复默认、系统减少动效与锁定时的迟到响应；合成 IPC 不是 Windows 实机。
- 云环境单独安装 Rust stable 1.100.1。隔离复制原生库源码，去掉 GUI/Tauri 构建依赖与单个需 OCR runtime 的测试（不改仓库），仍链接真实 bundled SQLCipher vendored OpenSSL。专项实测 1/1：成员隔离、版本拒绝、幂等、家庭备份/新账号恢复；完整隔离库 164/164 通过。Tauri Windows 命令编译、原生 OCR 及候选特性完整回归另列。新建独立 Windows CI 验证分支 ci/settings-s3a-windows-20261224，源码等价于本轮实现提交（额外仅 CI workflow），等待运行结果。
- 当前只完成 S3a 的显示/启动页与成员首页部分。下一项 S3a-2：成员导航排序/显隐、窗口恢复尺寸及关闭/自启动的原生门槛，视 Windows 验收条件推进；随后 S3b 数据/备份/OCR/诊断。main 与日用版未改，未接触真实档案，旧设置兼容入口等待 S4 实机回归。

## 2026-12-24 · 设置中心 S2b（业务入口与权限交接）

- 家庭账户信息、密码、成员管理、共享药箱、家庭备份、药箱备份、单成员副本恢复、离线多人导入及 R3 候选设备绑定均接入设置中心。固定 allowlist 导航仅通过原生 leave 取得有效新家庭票据后展示相应原有 Gate/panel；迟到回执在锁定后不复活档案，门槛与独立口令/备份确认不变，未启 R3 隐藏设备项。回到家庭页不会自动退出登录、启动配对或写记录。
- 当前成员备份仍用原密码对话框，授权导出进入原就诊摘要/范围选择，来源回执直接打开原成员来源账本 receipts 页签。私密候选入口按实际原生能力在安全与隐私分类显示，仍须各自独立授权，不扩大访问。原设置兼容入口保留到 Windows 实机全量回归后再删除。
- 医学参考沿用现有公共离线查阅、原生本地版本读数与 singleton 内容更新组件；只有显式检查才调用内容更新，未配置不出现联网检查。程序更新独立显示原生版本/上次尝试结果，候选登录时仍无检查/下载/安装，返回家庭菜单再主动退出到原更新入口；普通构建不启更新。关于显示实际 HealthDesk 版本；声明/未实现诊断及新偏好如实预留。
- 新增生产入口合成 IPC 浏览器用例，S2a 基线因未连接成员备份入口 RED，S2b GREEN。双尺寸 1440×900 中浅、853×480 英深验证家庭票据、等待与迟到锁定、无隐式退出/写入、成员备份/导出/回执、R3 关闭接收窗、参考库显式查更、更新状态与关于；私密安全卡既有完整测试迁入新入口。前端 265/265、vue-tsc/Vite 构建、14 套 Chromium（37 组）均通过：settings-business 2、settings-entry 2、settings-center 5、window-shell 4、program-update 5、safety-candidate 2、family-members 2、family-backup 2、household-cabinet 2、offline-family-import 2、member-external-history 2、r3-family 2、medical-reference 4、medical-reference-focus 1。git diff --check、脚本语法检查通过。
- 未改 Rust、数据库结构、许可或签名边界；未运行真实 Windows 安装/锁屏/更新、未测试真实健康数据或手机连接，main 与日用版不变。下一步 S3 按注册表接入真实新增偏好（本机布局与成员个性化分离、默认/重置、持久化、备份/OCR/诊断状态），再 S4 整体验收；暂留旧设置兼容入口以保证原 Windows smoke 及回退。

## 2026-12-24 · 设置中心 S2a（生产工作台入口与现有偏好、提醒迁移）

- 真实 App/Desk 标题栏偏好设置接入独立 SettingsCenter 全页工作台；原业务视图保持挂载但隐藏、inert，退出恢复原滚动与有效焦点。仍保留明确的「原有设置（兼容入口）」供尚未迁移的私密候选、医学参考、旧设置操作，避免遗漏；密钥、账号权限和 native 命令未变。
- 常规语言、外观三主题实时复用 App 当前状态；人体总览开关沿用成员级 body_links 与 revision。通知中心/用药定位直接打开通知分类，实际 master/in-app/review/clock/routine/mode/dose/preview/sync retry 复用原 read/save 与调度，保留成功回执、失败恢复/未确认提示与原有中性通知规则。写入在途或用药草稿阻止普通导航，保存与重读均失败的草稿仍可取消/重试；原生锁定优先并清除设置。程序更新展示实际 info.currentVersion、enabled，登录时不能触发更新；关于与尚未迁移项维持预留。
- 新增生产入口 Chromium 2 组（1440×900、853×480，中英/浅深互切），S1 基线因未连接真实入口 RED，修复后 GREEN；验证读取、保存、拒绝后的回显、重读失败保留草稿、通知深链、锁定时草稿消失、焦点返还。完整 npm test 264/264、vue-tsc/Vite、git diff --check、S1 fixture 5 组、window-shell 4 组、program-update 5 组、safety-candidate 2 组均通过。所有数据为合成 IPC，不代表 Windows 原生锁屏/实际横幅/真实升级。
- 原 Windows smoke 调用显式经兼容入口，通知与剂量定位跟随新工作台；相关脚本仅语法检查，尚未在 Windows WebView2 运行。普通版本仍默认禁用程序更新，不改 Rust、数据库、main 或日用安装。下一步 S2b 迁移家庭菜单、成员/家庭备份、设备导入、医学参考与实际更新结果/关于信息，逐步去除兼容入口；S3 再新增设备/成员偏好。

## 2026-12-24 · 设置中心 S1（独立 UI 壳层通过云端验证）

- 按 v1.1 完成静态 66 项注册表投影和 10 分类、双语同义词搜索、权限/capability 过滤、不可变 descriptor、焦点回跳、独立目录与内容滚动、紧凑卡组，主题三态只读预览及独立程序更新状态卡。未连接的操作显示待接入或只读，禁止虚假保存和联网；App/Desk/Gate 原实际入口、Rust、数据库、签名及默认关闭更新机制均未修改。
- 首轮 Chromium 实际发现既有 scTitle 与安全卡文案重名、全局 header/aside/button 样式泄入（宽窗卡头过高、窄窗侧栏拦截搜索）。以独立 settingsCenter* 扁平文案命名空间保持项目 i18n 结构；使用隔离 div/region、作用域 CSS 修正，RED→GREEN；主题预览缺失断言也已 RED→GREEN。注册表 10 条测试、完整 npm test 264/264、vue-tsc/Vite build、git diff --check 通过；现有大包提示与 npm 弃用提示仍保留。
- 使用实际 Chromium 158 隔离 fixture 验证 5 组（1440×900 中浅、1280×720 英深、853×480 英浅、720×480 中深、390×760 英深），全部通过，覆盖搜索、焦点、长文案/滚动、更新关闭/登录门槛、切代次和移除成员作用域。截图为真实浏览器渲染的隔离设置组件，不是合成设计图或 Windows 实机。
- 原生产构建仍不含 fixture。既有 window-shell 4 组与 program-update 5 组实际通过（合成 IPC）；modal-keyboard 原脚本要求 Edge，云端无 Edge，临时验证副本仅替换 executablePath，用 Chromium quick 700 中浅 1 组通过，未修改原 harness；完整 Edge/Windows/DPI/物理系统交互未验。前端依赖使用独立可写 npm cache 安装；初次默认缓存权限失败，未改 lockfile。
- [入口迁移矩阵](docs/30-设置中心入口迁移矩阵.md) 明确 S2 应复用原本 title bar/通知深链/成员菜单/备份/更新路径。S1 仅新增独立 Vue 组件、文案及测试，未将 fixture 或模拟能力加入正常应用。下一步 S2 按真实原生状态接入语言/主题/人体与提醒，再移迁其余既有入口；不合入 main，不覆盖日用安装。

## 2026-12-24 · 设置中心 S0（设计精修，独立候选）

- 用户确认紧凑双栏十分类、独立程序更新、关于声明，设计自评 9.5/10；评分仅为设计完整度，浏览器/Windows 实际验收尚待。
- [设置中心专项重构方案 v1.1](docs/29-设置中心专项重构方案.md) 与 [66 项设置注册表](docs/settings-registry.json) 冻结作用域、能力门槛、默认/重置及原生权威；[S1 工程计划](docs/superpowers/plans/2026-12-24-settings-center-s1.md) 确定壳层、搜索、响应式及 S2 入口迁移合同。注册表在独立文档审查中核对 10 分类、66 唯一 ID、字段及状态分布；不代表产品功能已实现。
- 普通应用程序更新仍默认关闭；候选退出登录和签名门槛保持，医学参考库更新独立。新设置/预留均不得显示可用行为。原型已交付、静态 Node 模拟 DOM 逻辑通过，浏览器渲染未验证；没有修改前端/Rust/数据库或日用版，没有重跑应用测试。
- 下一步 S1 独立 UI 壳层及搜索测试，然后 S2 逐项迁入既有入口，不影响 main 或日用安装。

## 2026-12-24 · 程序更新默认关闭与 D4/D5 最终主线整合

- PR #3 已经过精确 head cf671191 的 Windows CI 51368664394 并合入 d7cd400。更新候选源代码默认关闭；正式签名/实机升级另行验收。
- 在 d7cd400 上整合 D4/D5，组合验证树 7ed7f3118ce53e50769698d5660aca1add2b7051。Windows 254 项前端、164+45 Rust、Vite/开发构建、错误码 88/25、6 项打包契约全通过；云端 6 套 Chromium / 17 组通过。
- 最终 Windows 桌面 b-line（D4）、ocr-coverage、reduced-motion、p2-week、d5-week 退出码全为 0；OCR 90/90、错列/定位错/漏提示均为 0；P2 七天＋16 组返回、C1–C4 与个人/家庭恢复回归通过。详见本地 `.p0/d5-combined-*` 验收日志。此次合入为源代码，不代表真实横幅、设备、干净系统签名升级已验证。
- 历史候选 DLL 相对资源路径修复已单独整合：打包暂存五个 DLL 并以相对资源键映射裸文件名；7/7 契约、PowerShell 解析及合成暂存通过。未签名、未执行两版真实升级，不整支移植旧 CI。
- 正常默认关闭 Release 构建成功，4 个 OCR 模型完整性通过，离线 NSIS 包通过 WebView2 版本探针、隔离目录安装、重复安装保护与六个程序文件 SHA-256 比对。Release SHA-256 B21B78D7D3759AEF07AD7A851B5E1191C920683D9658BB25F9BE43CBA7A0649B；离线包 SHA-256 FBB60DE49268F6E71B7B1A793C8E15E9492CE340441F152A426A3A463E83B4B3。按用户指示完成 Windows 本机日用程序六个已验证 Release 文件的安全覆盖及逐件 SHA-256 回读，保留旧程序回滚副本；既有快捷方式和健康数据目录未改动，未启动或迁移真实档案。当前 NSIS 仍只支持空目录安装，日用覆盖使用经过核验的程序文件替换，不据此宣称完整安装器原地升级能力。
## 2026-12-23 · D5 跨模块七天回归（独立分支验收通过）

- 旧 P2 七天及 16 组日历返回真实通过，适配成员身份独立断言。C1–C4 新增生活指标、口腔、饮食、人体总览与 D3 七天导入撤销、单成员备份恢复同一档案对账真实最终通过。
- 新增原生七天家庭共享库存、同 ID 跨成员隔离、旧权限拒绝、锁定私密恢复与家庭快照验证。完整 Rust 164+45 项通过；新批次 ID 流水映射逐笔校验通过。
- 查出并修复跨时区/夏令时重复时刻的日历与摘要排序，保留当地自然日归属，变化箭头按真实先后。全前端 246/246、类型检查、Vite 构建及错误码门禁通过。
- 最终 Windows 开发构建成功，两组 WebView2 七天回归均退出 0，包含提醒定位不改周摘要、16 组返回、C1–C4 及恢复。详见 [D5 七天回归](docs/28-D5七天跨模块回归.md)，独立分支验收完成，等待程序更新候选合入后整合主线；未安装日用版。真实系统通知、锁屏、设备、真实多院报告和正式安装验收仍独立保留。

## 2026-12-23 · D4 PDF 与 OCR 深化

- 共用中英文明确表头字典，新增 90° 旋转文字层的显示坐标定位；孤立数字、拆离比较符号和不明确的历史列不猜测。核对增加按待处理／疑点／缺日期／当前页筛选、原文行预览、前后差异和修正计数，未确认结果不进入趋势。
- 收尾复现并修复三处：OCR 的 ASCII 微量单位漏提示、OCR 当前列缺历史表头的孤立数字、窄窗渲染中的焦点转交。均保留原始识别文本，不自动改值。
- 2026-12-24 独立巡检修复：OCR 中文采样标签由任意关键词改为明确日期/时间字段，仅解析完整日期（可带明确时间）；采样人员、说明、报告日期混排、冲突或孤立的多个日期留空人工确认，不改变原件、已确认记录、表格定位及文本层既有标签规则。新增 2 组回归，原实现两组均失败、修正后 OCR/纠偏/报告 24/24、完整前端 256/256、vue-tsc/Vite 构建通过；隔离 Windows D4 实测单列。未改日用或真实档案。
- Windows 合成 10 页矩阵 90/90 可提取读数；项目 89、数值 90、单位 80、日期 90、四项全对 79；漏行、错列、定位错、未提示错误均为 0，疑点提示 13 条。实际授权的多院样本另验。
- 前端 241 项、Rust 163+45 项、开发构建与 Release 构建通过；六组桌面回归及 853/1440 设计检查通过；4 个 OCR 模型固定字节与 DirectML.dll 检查通过。证据为本地 .p0/d4-final-*、.p0/d4-final2-* 日志，详见 [D4 PDF 与 OCR](docs/27-D4文档与OCR.md)。
- 未安装日用版、未接触真实档案，未签名发布。下一项 D5 跨模块七天回归；真实多院样本与正式安装、升级另验。

## 2026-12-23 · Windows 程序更新候选重新整合

- D3 精确整合：以更新候选 `d2ba73d` 与主线 `ed84543` 为父版本，保留双边注册表及日常导入/时区。云端合成 Web 244/244、vue-tsc/Vite、打包契约 6/6、smoke 语法、错误码（88 码 / 25 域、65 旧串 481、269 非错误标识 862 处 / 66 文件）与六套 Chromium（更新、外壳、窗控、参考库、参考焦点、会话）通过；D3 专项 3/3 已包含在 244 项。默认无程序更新入口、无生产渠道地址或签名密钥。本提交仍需对应的 Windows CI；云端浏览器不代替真机升级验收。

- Windows CI 51347754913（eb50e77，C4 基线）全绿：默认原生 157+45、已有显式候选 165+45、app-updater 显式原生 48/48（含 3 项更新入口），均成功构建；Web 241/241、打包 6/6。后续 main e6bec62 又新增 D1 账号与恢复、D2 工作台验收，按最新主线复整合，保留独立更新禁用门槛。D1/D2 整合后前端 241/241、vue-tsc/Vite、6 打包及 17 组 Chromium 再通过；错误码 88/25、65 旧串 481、269 非错误标识 853 处/66 文件。保留账号安全按钮语义及更新安装时禁止登录提交；无新增更新行为。

- Windows CI 51340725088 默认和既有候选功能原生、Web、OCR/MSVC 通过；显式 updater 编译 E0425/E0422，原因候选子模块漏导入 AttemptResult。修复该作用域导入，移除未使用 Manager；为防止遗漏 C4，同步最新 main 7881aba，重新整合并重跑全部 CI。C4 合入后前端 241/241、构建、6 项打包契约、17 组 Chromium 复验通过；错误码 88/25，65 旧串 481 不变，267 非错误标识 850 处/66 文件。

- 基于 main fee031a（含 v3.3 W/R 与连续医学参考）重新整合，并同步 dc9fe53 的 C3 桌面回归与窗体品牌 smoke 修正 PR #3 的隔离更新候选 e6ac051；9 处冲突按当前账户/锁定、原生单根 lease、窗体权限、业务 UI、错误规则解析，未回退新架构。默认不编译 updater 插件，操作返回 disabled、前端隐藏入口；候选仅独立 AppID、Windows、显式 app-updater、非 debug 且有效构建期测试渠道；全程不接触健康数据，不自动联网、不启动安装器。错误码新增 appUpdate 9 码，历史旧串 65/481 保持不变，不新增历史计数。
- 修复候选打包漏复制 v3.3 capabilities；错误 AppID 在申请数据根 lease 前拒绝。原生检查/下载/安装需完全退出账户（包含锁定状态拒绝），并检查 OS 可用；无自动授权、安装前再次核实同一已签名版本。保留签名、独立目录、测试证书与真实升级验收边界。
- 云端最新前端测试 238/238、vue-tsc/Vite 构建、打包契约 6/6、错误码门禁 88/25 域（65 旧串 481 全迁）通过；Chromium 合成 IPC 程序更新 5 组（含默认关闭）、窗体 5 组、医学参考 5 组、会话生命周期 2 组通过。未接触真实健康档案。
- 当前 Windows CI 专项将覆盖默认及既有候选特性、含注入候选依赖的 app-updater 原生二进制测试和构建。真实签名包、VM 断网首装、v1→v2 重启/合成档案保留、撤回/取消、无更新路径仍待独立实机验证。默认关闭的源代码候选可以在 CI 通过后合入；不发布或启用正式更新，不覆盖日用版。

## 2026-12-23 · D3 日常导入与时间

- CSV／XLSX 每次确认生成独立批次。原行重传不可重复选择，同值独立读数默认跳过、可逐条明确保留。历史页提供来源与版本预览、整批撤销、合并与拆分，要求操作原因。修订、作废、恢复或有效合并阻止整批撤销，写入原子且可重放。旧记录无批次编号，不依据文件名补推。见 [D3 日常导入与时间](docs/26-D3日常导入与时间.md)。
- 快速记录、修订和导入支持选择测量时区，夏令时重复分钟需明确偏移，跳过的分钟拒绝。原生使用离线时区数据复核新时间，同日趋势按实际时刻排序，旧资料保留原始偏移。
- Windows x64 合成验证通过。p1/web 执行 npm ci、npm test 236 项、npm run build，错误码 --check 通过。cargo test --locked --manifest-path p1/core/Cargo.toml 163+45 项，cargo build --locked --manifest-path p1/core/Cargo.toml 通过。含同值独立身份、批次幂等与冲突、备份恢复、重复小时、缺失分钟和跨日。
- node design/v2/check.cjs 与调试版 p1/smoke.cjs 的 b-line（HEALTHDESK_D3=1）、v2、reduced-motion 通过。实测 CSV 重传、XLSX 日期与工作表、八种导入布局、同值保留、合并拆分、撤销拦截、整批撤销和时区修订。证据 .p0/d3-{ci,test,web,rust,build,design,b-line,v2,reduced-motion}.log。
- 未改日用安装。FIT／GPX 尚无设备样本，未新增解析器。下一阶段 D4 PDF 与 OCR，真实多院样本和发行构建验收另列。

## 2026-12-23 · D2 桌面体验

- 保留现有 1200 px 自动折叠与同宽度区间手动选择规则。修复搜索框、成员切换按钮和侧栏导航在缩窗时丢失键盘焦点的问题，隐藏前转交导航按钮，正文焦点保持不变。清除无结果搜索后回到输入框，展开侧栏可悬停查看完整成员名。
- 自选卡按现有 4–6 张规则和真实可用指标动态显示范围、已选数量，提交时再校验类型和重复项。当前只有 5 类日常指标，界面可选 4–5 张。人体部位映射独立。
- Windows 隔离调试回归先复现两处焦点丢失。扩展到成员切换按钮后出现间歇性失败，改为在移除控件前转移焦点，最终构建连续三轮通过。p1/smoke.cjs 设 HEALTHDESK_SMOKE_MODE=b-line、HEALTHDESK_D2=1，覆盖 1440×900、1280×720、1200/1199/960×720、853×480，中英浅深色、长英文成员名、合成血压、4/5 张切换、随宽度收放与手动展开、键盘和减少动态。见 .p0/d2-final{1,2,3}.log。
- npm ci、npm test 233 项、npm run build、cargo test --locked --manifest-path p1/core/Cargo.toml 161+45 项、cargo build --locked --manifest-path p1/core/Cargo.toml、node design/v2/check.cjs 通过。v2 和 reduced-motion 调试回归通过，最后调整焦点时序后另复跑前端测试、构建及上述三轮 D2。见 .p0/d2-{ci,test,web,rust,build,design,v2,reduced-motion}.log。
- 未变更日用安装，模拟视口不覆盖 Windows 原生 100%/125%/150% 缩放验收。下一项 D3 日常导入与时间，先核对批次撤销与修订冲突。

## 2026-12-23 · D1 账号与恢复

- 家庭菜单新增「账号安全与恢复」，可核对备份范围、打开家庭备份、验证当前密码并修改本机账号密码。SQLCipher 改密前后校验账号库，改密后退出。原成员文件、备份口令、独立私密凭据不变。详见 [D1 账号与恢复](docs/25-D1账号与恢复.md)。
- 注册按闭合清单发布，失败与下次注册仅清理可验证的暂存。五处故障注入、强制退出、外来文件保留、拒绝旧票据、成员库字节比对和改密前家庭备份恢复均通过。旧版 WebView2 缓存仅做源码评估，未读取或清理日用资料。
- Windows x64 合成测试通过。p1/web 执行 npm ci、npm test 233 项、npm run build，错误码 --check 通过。cargo test --locked --manifest-path p1/core/Cargo.toml 161+45 项，cargo build --locked --manifest-path p1/core/Cargo.toml 通过。node design/v2/check.cjs 和 p1/smoke.cjs 的 b-line（HEALTHDESK_D1=1）、family-backup、v2 通过，覆盖注册改密重登、恢复及两档模拟视口中英文浅深色。增加完整性校验后重跑全量 Rust 和 D1 桌面流程。证据 .p0/d1-{ci,test,web,final,build,design,b-line,family-backup,v2}.log。
- 未安装日用版。未验证历史发行包跨版本迁移、跨机恢复及真实断电。下一项 D2 桌面体验，先复核已有侧栏断点和自选卡数量限制。

## 2026-12-23 · C4 人体总览深化

- 人体健康层扩展到 11 个部位，支持点击标点、键盘选择、编辑和清空指标、按 7/30/90 天查看记录。颈部、腹部、背部、骨盆、腿部、足部默认不推断指标。体型尺寸保持独立，不做风险着色。
- 仅手动关联当前成员的普通病程、症状、就诊和已确认的报告结果，可跳回来源、隐藏、恢复显示或解除关联。来源作废时不展示。入口显隐、指标映射与关联写入成员加密账本，校验修订和操作 ID，随家庭备份恢复。旧版浏览器共享偏好无法判断成员归属，未导入。
- Windows x64 合成验证通过。p1/web 的 npm ci、npm test 233 项（含错误码检查）、npm run build，cargo test --locked --manifest-path p1/core/Cargo.toml 157+45 项，cargo build --locked --manifest-path p1/core/Cargo.toml。原生覆盖跨成员隔离、重放、作废与家庭恢复。
- node design/v2/check.cjs、调试版 p1/smoke.cjs 的 b-line（HEALTHDESK_C4=1）与 v2 通过。实测症状关联回查、隐藏恢复、取消关联、添加及清空指标、入口开关。1440×900 和 853×480 中英浅深色检查 11 个标签无重叠。证据见 .p0/c4-{ci,test,web,rust,build,design,b-line,v2}.log。
- 未更新日用安装。就诊和报告逐行跳转仍需单独桌面复验，原生多 DPI、跨机恢复及发行验收留待 D 线。

## 2026-12-23 · C3 与 v3.3 合并后桌面回归

- 同步 main 至 fee031a 后复验 C3。V2 脚本仍在旧页面标题寻找品牌图，改为在实际窗口栏检查唯一可见且已加载的品牌图片，覆盖两档视口及中英文浅深色。未改变产品代码。
- Windows 隔离合成验证通过。p1/web 的 npm test 230 项及 npm run build，cargo test --locked --manifest-path p1/core/Cargo.toml 156+45 项和 cargo build --locked --manifest-path p1/core/Cargo.toml。node p1/smoke.cjs 的 b-line 分别运行 C3、C2、C1 和原流程，v2 修复后重跑通过。证据 .p0/c3-merged-{test,web,rust,build,ui,C2,C1,B,V2}.log。未覆盖日用安装，原生多 DPI 及跨机恢复待验。下一项 C4 人体总览。

## 2026-12-23 · 医学参考连续目录与阅读视窗增强

- 基于 W 线整合候选，取消前端可见分页；保持原生接口每批限制与稳定排序，目录下滑/键盘接近末尾时自动追加 40 项，按稳定 ID 去重，保留已读详情、位置，检索/分类/撤回或换版后作废旧请求，失败可重试。参考库内容、医学身份匹配、报告原文及联网策略不改。
- 医学参考专属弹窗利用标题栏下几乎全部高度，压紧搜索区及说明，底部固定备注、版本与折叠更新入口；两栏独立滚动，窄窗目录/详情分屏返回，不影响其他对话框。
- Chromium 合成 IPC 实测 1440×900 中文浅/深色：正文高度 450→652px（约 +45%），左目录视窗 602px，页脚 y845–883、距底 17px；四组宽窄窗及中英深浅色浏览器回归通过，窄窗焦点与更新撤回回归通过。Web 230/230、vue-tsc/Vite 构建通过；真实 Windows WebView2 仍待点验。未改日用版或主线。

## 2026-12-23 · v3.3 W 线单原生窗体双态候选

- 继承 R 线候选（远端 0c597a7，Windows CI 51318692333 全步骤成功：Web/OCR/MSVC、默认及 R3/safety/B2 原生 lib 与构建）。三路开发并集成，详见 [v3.3 方案及视觉基线](docs/23-矩形无边框窗口改造方案.md)。单 main 隐启 890×482，不透明、自绘 Auth 32px/Workspace 36px，工作窗直角；Auth DWM 系统圆角作默认安全基线，固定 16-DIP 增强单独 feature auth-region-candidate，默认关闭。真实实体机验收未经证实，不假称到达16px。
- 原生 Tauri 2.13 窗口适配器、单调代次串行切态、工作区和物理/逻辑像素多屏计算、八向拖边、真实系统状态、错误重试及监听清理。原生窗口命令权限仅 main 的明确 allowlist。系统锁和关窗/托盘保留原 Rust 权威；窗口系统操作不续期，工作窗内容不在切态错误或锁定时展示；同表面操作/监听故障重试不卸载工作台，避免草稿丢失。
- Vue 标题栏：Auth 仅最小化/关闭；Workspace 右上医学参考、加密备份、偏好设置、锁定和最小化/最大化或还原/关闭均调用既有流程或真实 Tauri window API，窄窗业务四键折叠而三个系统键保留，只有当前有效成员上下文显示；取消旧侧栏重复入口。按钮 hover、pressed、focus、max/restore 图标切换和 reduced motion；同一窗口内容滚动壳、打印隐藏标题栏及 8 个缩放命中区域；登录 16px 仅外观目标，不改工作台内部卡片。
- 独立审查复现两项 P2：首次 native 监听失败无法重新订阅、业务弹窗遮住原生窗控。修复后重新订阅不重挂工作台；控制区按实际 hit-test 验证业务模态下系统键仍可点击、业务快捷键不穿透（Auth 两键与 Workspace 三键，四组窗口）。另收敛公共参考宽窗高度使页脚说明可达。
- 云端 230 项 Web、15 控制器专项、7 Rust 窗口 policy/config 真测试，默认与 16-DIP candidate Win32 helper Windows-GNU 交叉 cargo check，前端构建和 79/24 域错误码门禁（65旧串481全迁、265非错误837次64生产文件）通过；实际 Tauri 完整 Windows 默认/显式候选构建、桌面物理拖边、DPI/多屏、影子、真实 WebView2、系统锁/休眠/托盘、16-DIP 视觉验收仍独立待验。16 套 Chromium 合成 UI（原 14 套 39 组，加 4 组窗体 Shell 与 1 组窗控微动效；模态键盘用云端浏览器适配），监听、模态控制命中、宽窗参考页脚与关键回归在最终代码上重验。未覆盖日用版、未合主线、未启真实 LAN。

## 2026-12-23 · v3.3 R 线登录与医学参考查阅优化候选

- 基线 main 455a569（第二轮八项修复已合）。仅登录中英 authHint 删除，注册密码安全提示保留；参考库共用既有对话框组件，在宽窗布局设定独立高度和左右内容滚动，左计数/分页固定，新详情从顶开始；窄窗依旧上下布局并支持焦点回跳。对照仍用原报告和严格解析的指标身份、单位、适用条件，不从搜索命中推断。
- 公共内置参考库 schema、内容和签名不改。检索支持全角/普通空格/常见连字符、完整名称或 ID/别名优先、前缀及子串、同一条目的全词多关键词组合，稳定 ID 分页；检索结果显示双语名称和已收录别名。无联网、无 SQL 拼接、无健康档案修改。
- 真 SQLite 隔离专项 5/5（包括旧全角红测→绿），生成器 4/4、内置 33 指标/34 来源一致，前端 215/215、Vite/vue-tsc、错误码 79/24 域通过。Chrome 模拟 IPC 参考库 4 组（含双向独立滚动、长详情回顶、登录文案）及 640×360 窄窗焦点与更新门禁 1 组通过。物理 Windows/WebView2、Windows CI 待独立核查；未改安装版及窗口 W 线。

## 2026-12-23 · IA 第二轮边界缺陷修复候选

- 基线 `591a0e8596cc1de69ea4616aa592173627297ba0`（C1–C3 已纳入），独立 `fix/ia-second-round-audit`，未变更 main、日用安装、真实健康档案、真实 LAN，不含 C4 或无边框窗口改造。
- **8 项**：家庭恢复最终发布要求精确齐全目录及所有必要数据库，无 sidecar；普通 `.hdb` 根和路径拒绝链接/reparse；共享药箱在途/未知回执保留操作及正常导航门禁；家庭备份冲突重新获取权威名册、换票并清旧确认；菜单切换旧 touch 不误锁；安全卡/B2 固定授权 UI 单调时钟；同证书同槽位原挑战的配对起始丢失回包幂等；终态拒绝回执从活动待审额度分离，限定总容量/窗口、撤销不复活。详见 [第二轮专项](docs/24-IA二轮边界修复与回归.md)。
- **专项结果**：储存 19/19、R3 17/17 及旧真实 TLS 超时用例额外三次均通过；未放宽超时。四类界面反例已转绿，真实 OS lock gate 不被普通导航限制阻断。
- **集成结果**：Web 215/215、vue-tsc/Vite、14 套 Chromium 模拟 IPC 共 39 组、真实 SQLCipher 173/173（真实 OCR 1 项过滤）、R0 10/26/18+5/7序列30次、R1 27/27（1 worker ignored）、错误码 79/24域且65旧串481次全迁、265非错误/836次、61生产文件。Windows CI 与实际安装/物理 WebView2、锁屏休眠及真实手机仍分别登记，不直接合 main。

## 2026-12-23 · C3 饮食健康

- 在 main 的普通成员档案加入饮食健康，主导航和紧凑菜单均可进入。按早餐、午餐、晚餐、加餐、饮品和其他餐次记录，可填开始与可选结束时间、归属日期、最多 40 项食物或饮品（份量可选，数量与单位分开）、标签、来源和备注。默认按开始日统计，跨午夜只记一次，可自选归属日期。
- 支持常用模板及版本快照，模板变更不回写已有餐次，也不含日期、时间和关联。记录可修订、作废和恢复并保留修订历史；同刻、餐次和食物名称相同的重复提示需确认后分别保存。可手动关联症状、用药和口腔记录供回查，不推断因果，最多 30 条。7/30/90 天统计按归属日显示记录数、有记录天数、饮品条目和各类开始时刻范围；日历只取有效记录，可回跳原记录。记录写入成员加密账本，备份核对并重放。
- Windows 本机合成测试。npm ci、npm test 213 项、npm run build、错误码 --sync 与 --check 通过。cargo test --locked --manifest-path p1/core/Cargo.toml 151+37 项、cargo build --locked --manifest-path p1/core/Cargo.toml 通过。证据 .p0/c3-{ci,test,web,rust,build}.log。
- node design/v2/check.cjs，调试版 p1/smoke.cjs 的 b-line 加 HEALTHDESK_C3=1、HEALTHDESK_C2=1、HEALTHDESK_C1=1 及原流程分别运行，v2 通过。覆盖可选份量、模板历史、跨午夜改归属、三类关联、日历隔离、重复提示、作废恢复和 1440×900 中文浅色、853×480 英文深色模拟视口。证据 .p0/c3-{design,ui,c2,life,bline,v2}.log。
- 未安装或发布。真实 Windows 通知送达、更多原生缩放和跨机恢复留待专项验收。下一项 C4 人体总览。

## 2026-12-23 · C2 口腔健康

- 在 main 的普通成员档案加入口腔健康，主导航和紧凑菜单均可进入。FDI 双位数牙位图支持恒牙、乳牙、键盘方向键、按牙位回查和多选，圆点仅表示有有效记录。可录单牙档案、症状、检查就诊、洁牙、治疗及复查。支持全口或指定牙位的刷牙、牙线、漱口和其他护理，7/30/90 天统计，未填时长不作零值处理。用品支持开封、更换、名称复用和历史检索。
- 口腔记录在成员加密账本中追加修订、作废与恢复，备份核对并重放。日历仅取有效记录的日期、时间、类型和定位 ID。可手选就诊和复查计划，也可打开已有复查抽屉新建，计划独立保存，取消录入或作废口腔记录不会取消提醒。
- 药箱批次只作引用，不扣库存。原生会话核对账号、成员和有效批次，失焦清空标签，前台定时复查且不续期。旧身份的批次引用在新家庭恢复后不激活。隔离测试覆盖失效票据、越权批次、历史修订、批次作废与恢复、重复操作和跨家庭恢复。
- Windows 本机合成测试。npm ci、npm test 209 项、npm run build、错误码 --sync 与 --check 通过。cargo test --locked --manifest-path p1/core/Cargo.toml 150+37 项、cargo build --locked --manifest-path p1/core/Cargo.toml 通过。证据 .p0/c2-{ci,test,web,rust,build}.log。
- node design/v2/check.cjs，调试版 p1/smoke.cjs 的 b-line（HEALTHDESK_C2=1、HEALTHDESK_C1=1 和原流程分别运行）及 v2 通过。覆盖牙位、键盘、复查创建关联、修订历史、日历回跳、库存不变、用品更换和 1440×900 中文浅色、853×480 英文深色模拟视口。证据 .p0/c2-{design,ui,life,bline,v2}.log。
- 未安装或发布。真实 Windows 通知送达、更多原生缩放和跨进程批次并发变更留待专项验收。下一项 C3 饮食健康。

## 2026-12-23 · C1 生活指标管理

- 按用户要求直接在 main 上开发。桌面主导航与紧凑菜单接入普通成员档案。数量、时长、状态、事件共 26 个预设，也可自定义。默认空白，启用后可改名、停用、重新启用，类型和单位固定，历史变更可查。停用后日历不再显示，管理页保留历史。
- 支持按本地日期与时间手填、注明未知、修订、作废和恢复。7/30/90 日趋势按自然日汇总，数量按十进制定点求和，时长为 0–1440 整分钟并在午夜拆分，状态与事件显示已知条数，未知和缺测单列。点击趋势筛选当日记录。日历按手动或 CSV 来源筛选，可回跳到原条目。
- 单个指标导入 UTF-8 CSV，最多 1 MiB、500 行数据。首行 date,time,value,note，日期 YYYY-MM-DD，时间 HH:mm，未知填 ?。相同读数在预览中提示，确认后分别保存。整批原子提交，操作 ID 防重，已被修订的批次拒绝整批撤销。按成员在 SQLCipher 的 member_records 中分别校验和重放经期及生活记录，读写检查原生会话，备份恢复保留精度、来源与历史。
- 隔离合成验证通过。p1/web 的 npm ci、npm test 206 项、npm run build，node p1/web/scripts/error-codes.mjs --sync 和 --check。cargo test --locked --manifest-path p1/core/Cargo.toml 149+37 项，含混合经期与 C1 备份恢复、失效令牌、批次原子性、冲突及撤销。cargo build --locked --manifest-path p1/core/Cargo.toml 成功。证据 .p0/c1-{ci,test,web,rust,build}.log。
- node design/v2/check.cjs 853/1440 通过。调试版 p1/smoke.cjs 的 b-line 加 HEALTHDESK_C1=1 通过四模板、自定义、未知、跨年分摊、日历回跳、修订恢复、CSV 导入撤销和停用，中英文浅深色及 1440×900、853×480 模拟视口。原 b-line 与 v2 回归通过。证据 .p0/c1-{design,ui,bline,v2}.log。
- 未覆盖日用安装。真实 Windows 多 DPI、夏令时与旅行时区、大量历史记录性能、跨机家庭恢复待后续专项验证。按路线下一项为 C2 口腔健康。

## 2026-12-23 · B2 性健康九分区改造

- 按用户要求在 main 开发。保留 sexual-health-candidate 显式构建开关、成员独立凭据、固定期限和逐次写入授权。旧事件归入性生活记录。身体感受、性功能健康、检测与筛查、避孕与生育、用药与预防和生殖健康档案分别记录，统计与趋势、隐私与授权单独展示。Vue 与 Rust 共用 p1/web/src/b2-schema.json，已写入的字段编码、选项和指标序号应保持稳定。
- 第九区含 29 项尺寸及自定义、形态变化、检查、手术史和恢复。按原始字符串保存数值，单条一项，记录来源、体位与方法。列表默认隐藏尺寸，显式查看后显示局部正侧示意及同项最近 20 条对比。示意线按组内最大值缩放，不做诊断。筛查支持粘贴 PNG 报告原件（最多 1 MiB），独立授权后加密保存，撤下仍保留修订历史。系统剪贴板可能留副本。
- 关联为显式选择的历史标签快照，普通用药、共享批次、经期和就诊均不回写。统计按 7/30/90/365 日，保护率只计明确回答，平均时长只计填写时长的活动次数。就诊摘要再次验证口令并核对版本，仅在私密页显示所选有效记录的日期与个人摘要，最多 100 条，无明文文件导出。
- 本机隔离合成验证通过。p1/web 执行 npm ci、npm test 201 项、npm run build、错误码 --sync 和 --check。cargo test --locked --manifest-path p1/core/Cargo.toml 默认 184 项，附加 --features sexual-health-candidate,safety-card-candidate 共 192 项。cargo build --locked 默认与 sexual-health-candidate 调试版均通过。日志 .p0/nine-{npm,web,default,test,default-build,build}.log。
- node design/v2/check.cjs 与 p1/smoke.cjs 的 v2、b2 通过。HEALTHDESK_B2_NINE=1 覆盖七类新增、PNG 添加预览撤下、精度、隐藏与摘要范围。原有 B2 流程覆盖双语主题、窄窗、修订、成员隔离、普通出口排除及家庭恢复。HEALTHDESK_NATIVE_B2=1 验证 150% 缩放窗口及模拟锁屏和休眠消息，默认版 HEALTHDESK_B2_DEFAULT=1 确认隐藏。日志 .p0/nine-{design,v2,ui,restore,native,hidden}.log。
- 未安装或发布。后续验收包括真实系统锁屏和休眠、带附件的多分区恢复、关联快照跨账户隔离及更多原生缩放。未使用真实健康数据。

## 2026-12-22 · 按成员选择共享全部普通用药

- 本地分支 codex/member-dose-sharing，保留此前未提交工作。家庭药箱增加「家庭用药共享」。默认关闭，仅能在当前档案确认开启或停止，家庭菜单仅查看。按档案设置，由本机已认证账号操作，并无成员独立身份验证。范围含已有及今后的有效普通用药，不要求关联批次。按成员只读显示日期、时间、药名、剂量，排除备注、不良反应、私密账本和关联详情，不改库存。
- 账号 events 记录开关与 access_epoch，版本过期拒绝。归档恢复和新账号恢复不延续共享。展开列表按需只读访问已共享成员，失焦清空，显示时每两秒复查范围变化。跨进程并发未实测，列表中药品内容变化需收起重开。
- node p1/web/scripts/error-codes.mjs --sync 与 --check，npm test 198/198，npm run build 成功。cargo test --locked --manifest-path p1/core/Cargo.toml 147+37，cargo build 同参数通过。node design/v2/check.cjs 853/1440，通过 HEALTHDESK_SMOKE_MODE=v2、b-line 的 node p1/smoke.cjs .p0/target/debug/healthdesk.exe 回归。双成员合成验证已关联与未关联记录、备注排除、停止与恢复后关闭、英文深色窄窗键盘取消。证据 .p0/share-{test,webtest,build,web,v2,b-line}.log。未安装或推送。后续补多进程撤回及大档案性能。

## 2026-12-22 · 最新工作区构建并覆盖日用版

- 以当前工作区（codex/member-dose-sharing @5ae394b，含未入档的 B2 与家庭用药共享改动）的默认构建为准：node --experimental-strip-types --test tests/*.test.mjs 198/198，vue-tsc --noEmit、vite build 通过（17.94s），cargo build --locked --manifest-path p1/core/Cargo.toml 通过（20.52s）。产出 p1/out/HealthDesk-P1.exe 90,532,352 字节 SHA256 D312325A1014340F246D705C38C24D2E577CB80EC0EA0BC5179B757FE152DBFE，离线包 348,043,774 字节 SHA256 5670991940DBDE36E051F4C424AE825FB825DC48D0C9292225857B6296CB7D76。证据 .p0/daily-upgrade-{web-test,web-build,cargo-build,package}.log。
- 安装前基线见 .p0/daily-upgrade-baseline.json：原日用 HealthDesk-P1.exe 78,692,352 字节 SHA256 F3E8968F7523825312D549A6D1F5C26F453CD4A42B5B43A3C4F308AA38DDF51C，6 个文件已另备份至 .p0/daily-backup-20261222-231915。因 offline.nsi 拒绝非空目录（exit 11），先将原安装目录移到 .p0/daily-upgrade-prev-install，再运行 p1/out/HealthDesk-P1-offline-x64.exe /S，exit 0；新目录 6 个文件的 HealthDesk-P1.exe 哈希与构建产物一致，其余 5 个 DLL 同基线，桌面与开始菜单 HealthDesk V2.lnk 均仍指向 %LOCALAPPDATA%\Programs\HealthDesk-P1\HealthDesk-P1.exe。结果 .p0/daily-upgrade-install-result.json。
- 安装后 HEALTHDESK_SMOKE_MODE=v2 执行 node p1/smoke.cjs %LOCALAPPDATA%\Programs\HealthDesk-P1\HealthDesk-P1.exe 通过（V2 gate、registration、encrypted dimensions、active step tracks、modules and layouts）；node design/v2/check.cjs 853/1440 通过。证据 .p0/daily-upgrade-installed-v2-smoke.log、daily-upgrade-design-check.log。未跑 Windows 原生锁屏/休眠或发布签名验收。
- p1/package.ps1 -Verify 的静态检查（13 项 WebView2 版本、clean destination、重复安装 exit 11、哈希一致）通过，但自带默认全量 p1/smoke.cjs 失败：第 887、2869 行 click('aside .setting') 取第一项，新增的 medical-reference-open 成了第一项后找不到密码框（超时）。已将两处改为 page.locator('aside .setting').nth(1).click()（备份按钮），复跑前进到第 357 行 Missing second desktop page 止步；此为既有全量 smoke/冲突用例问题，不在本次构建与 V2 回归范围。下一步单独定位 secondInstance 的 WebView2 调试连接。

## 2026-12-22 · B2 单条容量与长文本恢复

- 仅 v15 B2 结构化事件的新增、修订与历史读取使用 16 KiB JSON 上限，与原生解码一致。修订理由、其他模块及旧格式维持原限制，历史账本仍为 4 MiB。B2Candidate.vue 按 Unicode 码点显示字段用量，超限保留输入并禁止保存。旧候选程序对超过 1024 字节的新版正文不兼容。
- npm test 198/198，npm run build 通过（分块体积提示）。首次盘点将测试样本 x 计入生产代码，已将边界测试归入独立 cfg(test) 模块，未更改扫描规则。cargo test --locked --manifest-path p1/core/Cargo.toml --features sexual-health-candidate,safety-card-candidate 153+37，默认 146+37。B2 单候选及默认 cargo build 通过。日志 .p0/b2-cap-webtest.log、b2-web.log、b2-cap-rust.log、b2-cap-default.log。
- node design/v2/check.cjs 853/1440；HEALTHDESK_SMOKE_MODE=b2 和 v2 运行 node p1/smoke.cjs .p0/target/debug/healthdesk.exe 通过。合成 1000 字符摘要及 500 字症状在家庭恢复后四版均可读，1001 字符无法提交。默认构建 HEALTHDESK_B2_DEFAULT=1 无入口。证据 .p0/b2-ui.log、b2-cap-v2.log、b2-cap-hidden.log。后续用药关联需核对私密与普通记录的授权边界，跨机恢复与物理锁屏休眠仍待验。

## 2026-12-22 · B2 原生窗口 DPI 与锁定消息回归

- 新增 p1/b2-native.cjs、p1/b2-window.ps1，由 p1/smoke.cjs 启动。cargo build --locked --manifest-path p1/core/Cargo.toml --features sexual-health-candidate，设置 HEALTHDESK_SMOKE_MODE=b2、HEALTHDESK_NATIVE_B2=1，执行 node p1/smoke.cjs .p0/target/debug/healthdesk.exe。仅随机命名空间的合成档案，核对 Node 父进程、调试路径、PID 与窗口标题。初跑 MainWindowHandle 未命中应用窗口，改按 PID 枚举标题后通过。
- 本机 GetDpiForWindow=144，WebView2 DPR=1.5，无视口模拟。1280×810、原生调整后 854×480（目标 853×480，容差 1）待确认表单无水平溢出。分别向隔离窗口投递 WM_WTSSESSION_CHANGE 和 WM_POWERBROADCAST 消息对，确认清除表单、恢复仍需账号及 B2 独立授权、未出现待确认记录。证据 .p0/b2-native.log。
- cargo test --locked --manifest-path p1/core/Cargo.toml desktop_alert:: 20/20，默认 cargo build 成功，取消 HEALTHDESK_NATIVE_B2，HEALTHDESK_B2_DEFAULT=1 复测无入口。见 .p0/b2-native-alert.log、b2-native-default.log、b2-hidden.log。node --check 两个相关 CJS 和 git diff --check 通过。
- 未实际锁定或挂起主机，消息模拟不覆盖 OS 广播投递和真实唤醒。系统通知弹出及交互、其他缩放比例和跨机恢复仍待验。未安装或推送。

## 2026-12-22 · B2 桌面隐私与家庭恢复专项

- 扩展 p1/b2.cjs、p1/smoke.cjs，抽取 p1/restore-family-smoke.cjs 供 B1/B3 与 B2 共用。首轮按列表位置选择恢复成员后等待解锁超时，改按两人合成家庭的身份区分，复跑通过。仅测试改动。
- cargo build --locked --manifest-path p1/core/Cargo.toml --features sexual-health-candidate，HEALTHDESK_SMOKE_MODE=b2 运行 node p1/smoke.cjs .p0/target/debug/healthdesk.exe。停用后以普通血压记录为对照，导航搜索无匹配、通知中心分类无日程、日周月各仅普通事件，周月当天计数 1，实际普通 CSV / JSON 各一条且无私密样例。家庭恢复预览未含样例，目标账号密码无法解锁，原独立口令读回四版摘要、标签与用药备注，另一个成员恢复前后均未初始化 B2。日志 .p0/b2-ui.log。
- 默认 cargo build 后重跑 b-line 及 b2（HEALTHDESK_B2_DEFAULT=1）通过，见 .p0/b-line.log、.p0/b2-hidden.log。限 WebView2 合成档案及本机恢复。导航搜索非全文检索，通知中心非系统通知。物理锁屏、休眠、系统通知、原生 DPI 和跨机恢复待验。未发布或安装。

## 2026-12-22 · B2 桌面候选首轮

- codex/b2-private-events 新增 b2_private.rs、b2_grants.rs、B2Candidate.vue、双语资源和 p1/b2.cjs。仅 sexual-health-candidate 注册业务命令，设置页按构建能力显示入口。支持独立初始化、恢复密钥确认、授权、记录和修订历史、作废恢复、撤权、停用及重启用。1024 字节按 JSON UTF-8 显示余额，复查不生成通知，用药仅备注。停用后候选设置保留重新启用入口。
- node p1/web/scripts/error-codes.mjs --sync / --check，更新 B2 三处 serde camelCase 带来的非错误计数断言 798→801；npm test 198/198，npm run build 通过（分块体积提示）。cargo test / build --locked --manifest-path p1/core/Cargo.toml --features sexual-health-candidate 151+37 通过，默认 cargo build 通过。证据 .p0/b2-npm.log、b2-web.log、b2-ui-rust.log、b2-ui-build.log、b2-ui-default.log。
- node design/v2/check.cjs 853/1440 通过。HEALTHDESK_SMOKE_MODE=v2 和 b2 运行 node p1/smoke.cjs .p0/target/debug/healthdesk.exe 通过。随机隔离 WebView2 中文浅色 1440×900、英文深色 853×480，含错误账号口令、历史、撤权、停用重启用需重新授权、超容量阻止提交。默认版 HEALTHDESK_B2_DEFAULT=1 验证无入口。日志 .p0/b2-v2.log、b2-ui.log、b2-hidden.log。
- 待验 B2 家庭恢复、锁屏休眠、跨成员与普通搜索/通知/导出泄露检查。候选档案勿在默认版使用。未安装、未发布。

## 2026-12-22 · B2 独立私密账本与成员备份恢复

- codex/b2-private-events 的 sexual-health-candidate 在新建 v15 私密表允许独立 b2-event 空间，复用模块级密钥、限时授权、一次性写票和加密历史。写入前校验结构化正文和独立凭据，拒绝无绑定写票及跨模块引用。旧 v15 表缺少该模块约束时拒绝初始化，不改旧表。默认构建不识别含 B2 数据的候选档案，限隔离合成资料。
- 文件型 SQLCipher 测试 b2_independent_revision_and_locked_restore 覆盖安全卡和账号口令隔离、篡改拒绝与票据消费、两版记录、成员备份恢复后旧授权失效、独立恢复码重读、撤权阻止在途作废以及停用。cargo test / cargo build 均使用 --locked --manifest-path p1/core/Cargo.toml，附 --features sexual-health-candidate,safety-card-candidate 151+37 通过，默认 146+37 通过，两版编译成功，证据 .p0/b2-{candidate,default}-{test,build}.log。node p1/web/scripts/error-codes.mjs --check 及 git diff --check 通过。
- 当前仅 Rust 层，单条 JSON 正文受既有 1024 字节限制。下一步明确长文本容量、接专用 IPC 和候选页面，补家庭恢复、停用后搜索与通知无泄露、实机锁屏和休眠验证。未发布、未安装。

## 2026-12-22 · B2 性健康候选数据模型

- codex/b2-private-events 新增 sexual-health-candidate 编译开关及 private_space/sexual_health.rs。结构化事件含匿名标签、保护、同意、不适、检测状态、复查和用药备注。沿用私密空间加密函数，以记录编号和修订号绑定密文。仅内存合成测试，未写入 v15、未开放 IPC 或页面。
- cargo test --locked --manifest-path p1/core/Cargo.toml --features sexual-health-candidate --lib 150/150（含 B2 四项，.p0/b2-final.log）。首次重链遇旧测试进程占用，结束后复跑通过。node p1/web/scripts/error-codes.mjs --sync 和 --check 通过，仅更新盘点。
- 下一步实现独立模块存储与凭据、原生读写授权、版本审计和恢复验证，再接候选界面并验证关闭后无泄露。当前用药备注尚无跨记录关联。

## 2026-12-22 · B1 / B3 日历与家庭恢复联验

- 扩展 p1/b-line.cjs。HEALTHDESK_SMOKE_MODE=b-line 执行 node p1/smoke.cjs .p0/target/debug/healthdesk.exe 通过，证据见本机 .p0/b-line.log。默认调试版 WebView2 隔离合成家庭，仅有经期记录时，日、周、月无经期事件或合成备注，周、月当天格无计数及标记。
- 从家庭菜单备份两名成员并显式恢复到新账号，预览无样例备注、用药名或批次。登录新账号后本人周期统计、用药关联和双批次余额保留，原账号的药箱与用药跨域引用双向均未自动启用。未验跨机恢复。B2 性健康仍处于规划阶段，后续单独验证授权、停用无泄露和恢复。

## 2026-12-22 · B1 / B3 合并版 WebView2 联合回归

- 新增 p1/b-line.cjs，由 p1/smoke.cjs 在随机隔离账号注册后运行。HEALTHDESK_SMOKE_MODE=b-line 执行 node p1/smoke.cjs .p0/target/debug/healthdesk.exe，默认调试版 1440×900 中文，完整流程两次通过。本机末次日志 .p0/b-line.log。两个脚本 node --check 通过。
- B1 跨年区间结束日计入、次日排除，单日记录修订后均值 28→29 天，漏记不计，作废后 0/1、恢复后 1/2，加入当天持续中且间隔不确定的记录后 1/3。关联实际用药后切换成员，另一成员无记录或用药选项，切回可读回关联。日历仅验证当前页面无合成经期备注，未验证全部视图或标记。
- B3 同药不同批各 10 mL，甲盘点 8.5、更正 9.25，乙保持 10。用药跳转批次及批次反查用药通过，未自动扣库存。切换成员后余额共享、个人用药反查入口隔离。下一步补跨视图标记及备份恢复后关联核对，物理锁屏、休眠、原生 DPI 和发布验收独立记录。

## 2026-12-22 · B 线检查与安全卡导出

- 扩展 p1/smoke.cjs 的 safety-card 流程。cargo build --locked --manifest-path p1/core/Cargo.toml --features safety-card-candidate 后，HEALTHDESK_SMOKE_MODE=safety-card 下运行 node p1/smoke.cjs .p0/target/debug/healthdesk.exe 通过（本机 .p0/ia4-ui.log）。WebView2 隔离合成 PNG 上传、预览解码、确认前无新增导出 JSON、正文与原件分别导出、原件逐字节一致、撤权后无预览。已重新编译默认调试版。仍待物理锁屏、休眠和原生 DPI。
- B1 的 node --test p1/web/tests/cycle.test.mjs 2/2，成员账本恢复见 .p0/ia4-r3-lib.log 的 cycle_crud_replay_and_member_backup_stay_separate。B3 的 node p1/web/tests/household-cabinet.browser.cjs 两组模拟 IPC 通过。后续补合并版 WebView2 的周期修订、成员切换与日历检查，以及同药两批盘点更正与用药反查组合，不据此判定整体验收通过。

## 2026-12-22 · IA-4 安全卡候选桌面回归

- 仅改 p1/smoke.cjs 测试。旧 family-backup 候选用例用纯文本写入失败，改为结构化卡片，验证修改 notes 后一次性票据被拒且不可重用，独立恢复码授权后逐版本比对卡片。新增 safety-card 模式，失败时不抓取页面正文和截图。
- cargo build --locked --manifest-path p1/core/Cargo.toml --features safety-card-candidate 后，以 HEALTHDESK_SMOKE_MODE=safety-card 和 family-backup 分别执行 node p1/smoke.cjs .p0/target/debug/healthdesk.exe（后者 HEALTHDESK_EXPECT_SAFETY_CANDIDATE=1）。隔离 WebView2 实测创建、恢复码确认、拒绝账号口令、独立口令批准写入、撤销、853×480 重新授权读回通过。家庭备份与恢复经原生 IPC 通过。恢复默认 cargo build --locked --manifest-path p1/core/Cargo.toml 后以期望值 0 重跑 family-backup 通过。证据见本机 .p0/ia4-ui.log、ia4-native.log、ia4-default-smoke.log。
- cargo test --locked --manifest-path p1/core/Cargo.toml --features mobile-r3-candidate,safety-card-candidate --lib 146/146（.p0/ia4-r3-lib.log）。node p1/web/tests/safety-candidate.browser.cjs 中文浅色、英文深色通过，附件、导出、超时、系统锁定及成员切换为 Chromium 模拟 IPC。后续仍需真实 WebView2 附件与导出、物理锁屏和休眠验收。未安装或开放 LAN。

## 2026-12-22 · 合并后 Windows 本机回归

- 以 5ae394b 为基线，仅调整测试。p1/smoke.cjs 核对随机隔离根下的 accounts 目录。R3 回环配对测试初跑及单跑均在绑定轮询处超时，改为先等 TLS 应用数据，避免轮询与服务端 try_lock 争锁，保留 4 秒期限、未消费首次回包和绑定数量校验。
- cargo test --locked --manifest-path p1/core/Cargo.toml 复测 146+37 通过，配对另跑 5 次通过。cargo build --locked --manifest-path p1/core/Cargo.toml 成功，有未使用代码警告。node design/v2/check.cjs 通过 853/1440。HEALTHDESK_SMOKE_MODE 分别取 v2、household-cabinet、family-backup、r2-family-import 运行 node p1/smoke.cjs .p0/target/debug/healthdesk.exe，四组 WebView2 合成档案通过。证据在本机 .p0/main-5ae-*.log。
- 独立更新分支 e6ac051 复跑 node p1/package-updater-candidate.test.cjs 4 项、node p1/web/tests/program-update.browser.cjs 5 组模拟 IPC 通过。当前账号无 Hyper-V 管理权限，下一步在隔离 Windows 11 VM 验证签名升级、重启保留、取消和无更新。未安装，未验原生 DPI、物理锁屏休眠、真实手机或安全卡候选桌面流程。

## 2026-12-22 · IA 主线合并

- main 通过 006944f 合入 IA1–IA6 及审计修复，通过 134abc7 合入七项分支专用 Windows 工作流。PR #4 已在主线，Windows 更新 PR #3 继续保留待验。
- 本地 p1/web 执行 npm ci、npm test（198/198）、npm run build 通过，有分块体积提示。git diff --name-only 71b0e42 134abc7 仅六个工作流有差异。[Windows 集成验证](https://github.com/ybochuan/HealthDesk/actions/runs/51024710641) 通过。本轮未在本机重跑原生测试或安装，后续仍需完成 Windows 更新隔离验收。

## 2026-12-22 · IA1–IA6 集成审查缺陷修复候选

- 基线 IA-6 `8dbde58cdb5ed3013c89f828dc8e2fee80d32e4a`，独立候选 `fix/ia1-ia6-integration-audit`。按已批准报告处理 1 P1、9 P2；未接触真实档案、日用安装或 main，不开真实 LAN。
- **存储/恢复**：严格检查复制布局，未知或不支持格式拒绝且保留源，保留已知空表及 1515 组合；账号菜单不再扫描旧全局根档案，不隐式迁移；缺档成员仍显示但不可进入/绑定/导入，家庭备份明确确认省略名单并原生复核。家庭恢复暂存仅清理确知所属对象，未知文件/链接保留并提示；三个进程中断保护继续通过。
- **会话/私密**：旧 token 先拒绝再决定生命周期副作用，系统锁屏/休眠 barrier 保留；原生普通空闲截止单调计时、前端可信输入年龄和单在途+最新待发；候选安全卡 DTO 与允许动作/所属原件精确限制，独立凭据、一次性写入/导出授权不扩大。
- **R3**：同证书、有效窗口内有限恢复丢失的批准回包；暂停/恢复代次安全交接，撤销/过期不复活；一次性提交后同绑定其他待审终结、原回执幂等；UTC 半开边界支持整日步数结束点而不扩大授权。
- **验证**：Web 198/198、vue-tsc/Vite、真实 SQLCipher 隔离 162/162（真实 OCR 1 明确过滤）、R3 专项 14/14、R0 10 投影/26 无效批/18 raw+5 wire/7 序列30次、R1 27/27（1 worker ignored）、14 套 Chromium 模拟 IPC 共 39 组（含焦点专项、12 组弹窗与键盘）、79 规范码/24 域、Node 语法/test 和 diff 门禁。第一次原生 160/161，固定历史安全卡测试合成时钟、不改生产授权时限后全绿。详细 [IA 专项集成修复与验收](docs/22-IA专项集成修复与验收.md)。
- **待验**：本轮 Windows CI 完整 OCR/MSVC 和默认/显式候选原生测试及编译单独重跑。真实 WebView2 界面、物理锁屏/休眠、可信证书引导、实际手机/真实 LAN 与后续 Android 客户端仍独立待验。不以云端模拟替代，不直接合 main。

## 2026-12-22 · IA-6 / R3 手机配对、授权与单向提交候选

- 基线 IA-5 `c6c62320ba6f7d57bb7d45180824cc1dc1bacd5d`，候选 `feat/ia6-r3-device-pairing`。IA-4/IA-5 Windows CI 全绿。仅云端合成数据，未变更 main、日用安装或真实档案。
- **账号与权限**：账号 v2 默认不增加网络域；显式原生开接收窗才迁移至严格 v3，旧程序拒绝。稳定设备证书、槽位、目标成员、来源、本人/代录、指标和 UTC 范围固定，独立桌面批准，5 分钟一次性挑战、最多 5 次失败、有效待批准查询不是失败、15 分钟临时窗/凭据、一次性 24 小时或最长 90 天授权。成员归档/代次变化、暂停/撤销、退出/锁定、窗口结束及过期均拒绝旧权限；同来源不可跨成员改投、重复活跃绑定拒绝、恢复无信任。
- **传输与事务**：成熟 rustls TLS1.3 mTLS，经标准链与主机验证、桌面 SPKI 核验；合成证书测试用，唯一回环端口，无明文、公网、任意 IPC 代理、自动监听或自动回写。五个受限 POST，严格字段、2 MiB/100 事件、6批/绑定/分钟及全窗20批；无 roster/history。原生只在已打开的正确目标成员收 pending，待审内存，原件入库前人工确认。同批原回执，单次许可与成员 SQLite 事实同事务消耗；错误/超限不入库，窗口关闭/切档丢待审。+800 正交成员布局，防旧程序和错误标志打开；加密备份保历史而不复活授权，设备证明与人物身份分开。不将外部记录自动并入趋势。
- **UI**：显式 `mobile-r3-candidate` 才显示家庭设备授权和当前成员待审核收件箱，真实接收窗关闭时禁止启动配对。双语深浅色、范围/指纹确认、暂停/恢复/撤销、逐项核对和拒绝、失效后清除以及历史来源徽标。
- **验证**：冻结快照前端 197/197、vue-tsc/Vite 构建、10 组 Chromium 合成 IPC（R3 家庭授权、成员收件、R2 历史、离线导入、IA-2 各两组）通过。真实 SQLCipher 原生 146/146（真实 OCR 1过滤），含账户授权4、R3 明确待审/一次性账本3、实际 mTLS/五路径与完整链3。真实 TLS 1.3 双证书信任与服务公钥 pin、错误证书/凭据拒绝；六次合法等待 202、七次错误凭据不耗合法批、撤权后无回执或密钥、发布互斥；多来源、同批幂等、+800 备份及合成恢复；R0 Python 全部契约、R1 27/27（1子进程入口 ignored）；错误码 78/24域、65旧串全迁、257非错误/784次、53生产文件，diff/check/build 通过。详见 [候选验收](docs/21-R3手机配对与单向提交候选.md)。
- **未完成**：候选真实 Windows CI 待执行；无真实手机或真实内网监听。下一步独立网络安全批准、可信设备证书 provisioning/二维码、Android Health Connect 采集和加密 outbox、两设备真机、跨设备可证同源的登记与去重、实际 Windows 生命周期验证，再开放生产。

## 2026-12-22 · IA-5 / R2 多成员离线采集候选

- 基线 `08fde850b04a9ba118fcc28f8067667b53e8194d`（IA-4/IA-3b），独立分支 `feat/ia5-r2-multi-member-ingest`。IA-3a Windows CI `50975415829` 已全绿；IA-4 Windows CI [50979838656](https://github.com/ybochuan/HealthDesk/actions/runs/50979838656) 已全绿。只使用合成资料，不访问日用档案，不合 main。
- **文件与身份**：按 v1.1 §17 使用 `.hdi` 外层清单（8 MiB，最多 8 槽/16 批/6 MiB 解码，每批 2 MiB/100 事件）、标准 Base64 原始 R0 字节和 SHA-256，严格拒绝未知/重复字段、重复批次或无法区分人物的同一来源分槽、摘要错、非法数值和时区。R0 原逻辑移动至共用纯模块 `ingest_contract/r0_shared.rs`，保留 R1 测试与固定 IANA 2026f；内部协议错误映射桌面规范码。二进制 WebView IPC（Uint8Array／原生 raw body，账号票据在 IPC header），原生先验限额再复制解析，拒绝 JSON 数字数组/任意路径。未经配对始终标未验证，本身不是手机服务。
- **账户侧**：家庭菜单 300 秒临时包预览、逐批明选本机 active 成员稳定 ID、标签与修订，原生在读取和写入时检查菜单权限、member epoch/租约、原生真实操作者。一次性 review，返回/取消/失效/切人/换户清除旧票。确认后本包槽位/来源范围的路由摘要记入账户审计（不是成员提交回执、绑定或授权）；失败/丢回执只能重核对同目标，其他批次独立。新 package_id 需重新人工确认，不能凭自报身份自动匹配。五项账号原生用例覆盖同名两成员三个来源、未确认/归档/跨户、已确认但失败、成员/家庭恢复与新 Accounts 丢响应回放。
- **成员来源域**：独立 SQLCipher `r2_receipt/r2_fact/r2_head`、+400 正交布局标记（411–415/511–515/611–615/711–715），旧程序拒绝；精确 R0 批次原子追加事实/修订、冻结投影、真实操作者和未验证来源、原字节摘要/规范摘要及回执。相同规范内容重放原回执，不同批无变化仍留回执，冲突整批无事实，近似值不同来源不合并；最多 4096 回执、5 万事实版本、64 MiB。分页事实与回执仅当前成员 token；成员和家庭 backup 按已知 schema 重建并验证历史、序列、摘要、投影（包括冻结自然日端点）和计数，不保留临时授权/外部信任。普通趋势与报告、日常、活动及睡眠统计不自动混入外部记录。
- **UI 与专项**：已接家庭菜单离线导入、原值/换算复核、明确确认，取消旧 review、明确保存失败/未知回执及重试边界；个人工作台独立事实与回执分页，中英文、深浅主题、窄窗与键盘。复核发现全局 `.entry`/标题布局冲突已隔离，摘要折叠而完整可键盘查看，1440×900 可同屏确认；改 raw IPC 后实际 Chromium 复跑。新增 `HEALTHDESK_SMOKE_MODE=r2-family-import` 真实原生 IPC 合成脚本，Node 语法通过，未执行 Windows 实机。
- **验证**：前端 196/196，vue-tsc/Vite 构建通过；8 套真实 Chromium 模拟 IPC × 2 共 16 组，新增的两组 × 双主题 4 组、此前六组 × 双主题 12 组，二进制及新布局专项再验。真实 SQLCipher 隔离完整回归 136/136，0 失败、真实 OCR 1 明确过滤（非 Windows Tauri 完整构建）；R2 15 条（contract 5、ledger 5、account 5），包括全部十组 R0 投影、防缺中间事实/损坏、组合标志、冻结步数日边界、备份及丢回执重登。R1 独立 27/27（1 子进程入口 ignored），R0 Python 10 投影/26 无效批/18 raw+5 wire/7 序列30次；错误码 73/23 域、65 legacy 全迁、225 协议/非错误字面量/656 次、47 生产文件，原始 R0 错误仅在内部映射。`git diff --check`、`node --check`、Cargo locked metadata 通过。详细 [R2 验收](docs/20-R2离线多成员导入.md)。
- **Windows CI**：2026-12-22 13:58（北京时间）[50982215892](https://github.com/ybochuan/HealthDesk/actions/runs/50982215892) Web、OCR/MSVC、默认原生 R2 测试及 raw IPC 编译、显式安全卡候选测试/构建均成功。
- **待验**：真实 WebView2 R2 文件和账户生命周期、已登记真实安装/锁屏/休眠/A8；没有真实手机或厂商数据证据。下一阶段 IA-6 / R3 显式单向局域网配对与提交候选，严禁默认监听公网或启动回写。

## 2026-12-22 · IA-4 / IA-3b 家庭恢复、独立安全卡候选与成员用药引用

- 基线 IA-3a 远端 `87bab6233cf3ebf2f519bf1824b4b42cd841cca3`，独立 `feat/ia4-family-backup-private`，仅合成数据、未修改日用版或 main；IA-3a Windows CI 正独立运行。用户明确继续专项，不承担旧测试格式迁移，不自动删除或覆盖原有资料。
- **三类备份**：在账户菜单显式选择本人及可选家庭成员（含明确归档状态），家庭备份 `.hdfamily` 使用独立口令加密 SQLCipher 外容器、固定格式清单及 64KiB 分块的独立加密成员快照（最多 64 成员、单件 256MiB、累计 1GiB），共享柜恰一份。源账号/柜一致窗口 + 成员独占租约；只读清单预览不显示健康记录、私密内容、密钥或临时授权。恢复必须核对清单指纹、源数据完整性和原件、独立新账号口令，经目标全新账号暂存，重建账号、主体、成员与批次 ID；源操作历史不假冒新成员，发起恢复的真实主体及来源单独审计。原子无覆盖发布、不自动切换或登录；关闭恢复后提醒，无外联绑定。单成员恢复保持共享柜不变，独立柜备份维持既有空柜规则。正确密码但坏内层、缺块、额外 schema、未来版本、错误口令、非空目标、符号链接及 SQLite FULL 拒绝；三个中断点以真实子进程退出验证，区别于物理断电。
- **安全卡独立授权**：仅 `safety-card-candidate` 明确构建能力开放当前成员 SafetyCard 候选，默认构建关闭；历史 debug 模块 `linktest` 与测试 hook 仍仅隔离，不得从安全卡入口调用。独立口令和恢复密钥，固定 300 秒只读 grant；写和导出再次独立凭据、精确变更或选中范围/版本/一次性许可，错内容或 peer 票据不获授权，拒绝的有效票据不会复用。撤权/停用（先撤权再确认）、切档锁定、迟到响应与对象 URL 清理。成员/家庭恢复的锁定密文 L 与重新输入私密独立凭据后 U（原始 PNG 字节/记录历史一致）分开。未通过 A8 前不宣布常规生产开放。
- **IA-3b 双向关联**：成员 SQLCipher 独立追加事件表及 +200 正交 schema 标记（211..215、311..315），明确旧版不支持。原生获取真实账户/成员/操作者，校验当前实际用药和当前有效共享批次；只更新成员侧引用、理由、版本及幂等操作 ID，固定锁序校验两端而不写柜。个人用药页和当前成员共享柜可互跳；账户家庭菜单不取得任何个人回链，其他成员看不到名称、条数或占位，作废隐藏。旧引用历史随加密成员备份保存，新账户/成员/批次身份恢复不自动重绑，不改变库存或健康记录，不自动扣减。
- **中断与平台收敛**：普通/家庭柜/私密明文导出在授权输出目录内创建专用随机标记暂存目录，明确完成前不发布，无覆盖移动，撤权正常清理；已标记、无活跃句柄、无额外文件的崩溃半成品由下次合法打开/导出目录恢复清理，拒绝符号链接/reparse；不扫旧 .partial/.part、不承诺磁盘取证不可恢复。成员/家庭备份逐域 guard。Tauri CSP 仅 `img-src` 补 `blob:`，不放松 script/connect/object/frame（静态测试旧版本红、新版绿），真实 WebView2 附件预览还需实点。
- **前端**：家庭备份入口、范围预览、新目标/独立口令确认、提交期间等待真实回执；安全卡候选状态探测与独立授权、范围导出；用药↔共享批次显式确认理由，冲突重新读取、未知回执同 operation 重放、隔离与无权限时不展示旧内容。中英深浅、键盘/窄窗、锁屏拒迟到数据。
- **验证**：前端 194/194；vue-tsc/Vite 构建；真实 Chromium 模拟本地 IPC 六套 12 组（家庭备份、安全卡候选、用药关联、IA-3a、IA-1、IA-2）通过，家庭提交等待回执、停用先隐藏且等待原生撤权、失败不显示旧关联各双主题增量复跑，通过。原生最新版真实 SQLCipher 全量 121/121 通过、0 失败、1 项真实 OCR 明确过滤；专项安全卡 3/3（含 L/U）、关联 5/5，家庭菜单范围、新身份、错密码/容器/空间不足（实际 SQLITE_FULL，未填宿主盘）、三处真实子进程直接退出无 Drop、跨户与成员占用案例通过；明文导出真实进程退出标记恢复以及符号链接边界通过。R0 契约保持 10 投影、26 无效批次、18 raw+5 wire、7 序列/30 次通过；错误码 71 规范码、23 域、65 legacy 已迁移、185 非错误字面量/441 次、42 文件。新 `HEALTHDESK_SMOKE_MODE=family-backup` 脚本用真实桌面 IPC 验收（仅语法检查，未运行真实原生 UI）；以显式候选构建并设置 `HEALTHDESK_EXPECT_SAFETY_CANDIDATE=1` 可覆盖真实安全卡恢复 L/U。
- **下一步**：IA-5 R2 多成员离线批量导入与强身份目标核对，之后 IA-6 R3 手机单向配对/提交；真实 Windows WebView2、家庭备份/用药/独立安全卡 A8 与系统锁屏/休眠另验。

## 2026-12-22 · IA-3a 账户级共享家庭药箱候选

- 从 IA-2 远端 `f0df8df4af1c5f0c367eb794f9038ddc23342010` 建立 `feat/ia3a-shared-cabinet`。用户确认开发期无实际数据，不迁移旧库存，不自动删除/覆盖旧账户、旧文件或旧备份，候选不合入 main、不安装或接触本机健康库。
- **账户共享域**：账号 schema v2 独立 SQLCipher `household_cabinet_events`，新账户空柜；v1/异常 schema 明确拒绝并保留旧副本。菜单票据与当前成员票据均可访问所属账户唯一柜，原生识别账号操作者与成员操作上下文，不假扮成员本人。旧 `member_book/save_member_record` 收窄为 cycle；删除旧柜原件/导出 IPC；带旧 personal cabinet 事件的成员备份明确拒绝，不无声丢库存、不复制到新柜。女性健康、实际用药仍按成员管理；本阶段不实施跨成员用药引用、不自动扣库存。
- **原生库存**：append-only 事件，唯一操作 ID、修订冲突、百万分位精准库存、日期校验、作废与恢复保留历史，PNG/JPEG 原件完整解码和摘要、当前有效附件才可预览。流水展示原因、原生操作者历史标识、成员操作上下文、之前/差额/之后的确切余额。每件原件 1MiB、累计 128 件/16MiB，事件 2 万条/32MiB 限额。备份深检历史已解除附件；独立柜 `.hdcab` 加密备份只含库存事件、共享原件及严格结构清单，不含账户密码/钥匙、私密、成员档案。经用户明确复制备份文件到目标账号目录、登录、备份口令与空柜确认，可恢复到新账户；不自动枚举其他账号。密码错误、损坏、多余数据库对象、非空柜、非普通文件拒绝，保留历史操作者及来源审计，不映射成现成员。单成员恢复不改柜。
- **界面**：账户菜单及成员工作台入口共用独立 HouseholdCabinet，明确全家共用。搜索、类别/位置/归属、到期、排序、近效期/过期汇总；冲突后重载最新版本，保留草稿、不可编辑库存从最新版本取值；未知投递结果可用同 operation 重试。共享附件与明文导出均显式提示，业务历史与原件按选择范围核对，不导出未选原件名称。锁、失效与迟到请求清理；深浅色、中英文与窄窗独立测试。
- **验收脚本替换**：旧私密柜 `private-v15` 桌面 smoke 停用；新 `HEALTHDESK_SMOKE_MODE=household-cabinet` 真实 Tauri IPC 合成测试脚本检查账号菜单和两成员、回放、修订、精确流水及原生操作上下文、锁、跨账户隔离及显式空柜恢复。Node 语法验证通过，真实 WebView2 执行仍待。隔离 Rust fixture 同步生产 PNG/JPEG 特性及锁定依赖；两条旧柜准入反例在 IA-2 基线可重现失败。
- **独立复审**：跨账号空柜备份恢复、备份 schema 严格白名单以及导出历史计数三项确认缺口已收敛；未再发现可证实的 P0/P1。新柜来源/原生 permission 不对其他成员个人用药开放。详见 [IA 施工清单](docs/19-账户权限与接入专项实施清单.md) 第 9 节。
- **云端验证**：前端 Node 24 191/191，原生真实 SQLCipher fixture 104/104（1 项真实 OCR 过滤），专项账本 5/5（含独立连接同修订并发出库、原件、账本精度、预览/导出边界），账户层 3/3（菜单/A/B 共享、异账户隔离、单成员恢复、显式跨户空柜恢复、非空/损坏/额外结构/链接拒绝），旧成员柜拒绝和 cycle 正常备份 3/3。类型检查、Vite 构建、两组真实 Chromium 模拟 IPC（中文浅色 853×480 / 英文深色 1440×900）通过，含跨账号显式恢复、原 operation 未知回执重试、冲突保留草稿/最新余额、导出重新确认、作废拒绝预览、锁定丢迟到原件、女性健康个人 dose 标签；IA-1 / IA-2 各 2 组回归通过（非真实 Windows 原生 UI）。R0 契约 10 投影、26 无效批次、18 raw+5 wire、7 序列/30 次通过；错误码 registry 71 规范码、23 域、65 legacy 全迁、175 非错误字面量/414 次，37 个生产文件。
- **下一步**：IA-4 家庭范围备份和私密保护，承接 IA-3b 个人用药合法反查，两端授权，不做自动扣库存或伪原子跨库。真实 Windows WebView2、安装和系统锁屏/休眠按独立待验记录。

## 2026-12-22 · IA-2 原生授权与会话生命周期候选

- 基线为 IA-1 候选 `8396f2a64d683863dbfb691ec783444cdc05e572`，本阶段独立 `feat/ia2-access-lifecycle`，不合入 main、不覆盖日用版、不访问真实档案。遵照 [IA 施工清单](docs/19-账户权限与接入专项实施清单.md) 第 8 节；此阶段收口现有账号、普通成员与私密许可的生命周期，不提前开放账户共享柜、细分家庭角色或手机网络接口。
- **原生权限**：Account / Vault 使用原生生成的 lease、会话代次和单调截止时间；`MemberAuthority` 保存实际账号/操作者/成员 ID、成员 epoch 和原生 operation guard，绝不让前端指定实际操作者或读取范围。背景查询不更新空闲时钟；仅显式、有效 token 的 touch 更新活动；账户与成员期限统一以最先到期为准。原生 watchdog 即使 WebView 隐藏也主动检查 900 秒与固定私密许可的 300 秒期限。
- **事务与敏感结果**：普通日常、运动/TCX、睡眠、病程、就诊、体检、作息、用药、提醒、整档刷新、旧成员药箱写入和原件等增加原生有效性检查；长耗时 OCR、私密附件预览和导出在交付前复核；旧 session 在切档或撤权后不允许迟到回执。普通明文导出一次性许可、同目录随机 `.partial` 暂存、写完同步、不可覆盖发布和取消清理。进程被强杀仍可能在**本就明确授权的明文导出目录**残留 `.partial`，不进入内部数据库暂存目录，不作为有效导出；IA-4 进一步收敛导出恢复。已经合法提交/交付的数据不能因之后失效自动回滚或追回。
- **Windows 生命周期**：WTS 锁、锁屏启动检查、休眠/唤醒独立 OS 门禁；先失效全局 barrier 再清原生密钥（不能被慢 OCR/事务持锁阻塞）。恢复系统不自动解锁。托盘关窗隐藏立即锁定，仍允许匿名提醒；显式退出停止调度。每个数据根只有一份桌面实例 OS 级租约，避免同根多进程队列串扰。私密/普通已撤销会话不再返回敏感响应。
- **前端**：锁定后立即卸载健康工作台/弹窗、清本地成员名称与待查看数据、拒绝迟到登录/档案切换/离开/恢复响应；锁失败不显示旧资料。仅前台真实按键、点击或滚轮续期；不信任后台轮询、鼠标移动和派发事件。
- **跨平台回归修复**：IA-1 Windows CI `50970065756` 的三个错误码生成校验在 CRLF checkout 下误报；现统一 UTF-8 读取的 CRLF 到 LF，不宽容实际内容变更，并新增模拟 Windows checkout 和真实漂移反例。错误码仍保持 65 个旧串迁移完成，无迁移回退。
- **实测**：Node 24 前端测试 189/189、类型检查及 Vite 构建通过；真实 Chromium 离线模拟 IPC 两组（中文浅色、英文深色）覆盖真实活动、锁屏/自动锁、迟到切换响应与无权限渲染；IA-1 两组回归保留。R0 合同 10 个投影、26 个非法批次、18 raw JSON+5 wire、7 序列/30 次通过。独立 Rust OS gate/根租约 4/4 通过；真实 windows-sys 0.61.2 类型与 Tauri window 替身编译校验通过，**不是**完整 Windows/MSVC 或 WTS 实机。
- **原生 SQLCipher 复验**：Rust stable 1.100.1 隔离真实加密数据库 fixture 93/93 通过（1 个真实 OCR 测试过滤）。覆盖旧菜单票据、两个空闲时钟、后台无续期、撤权后旧响应、私密 120/300 秒许可清理、提交前回滚／提交后拒绝交付与查询幂等、普通导出撤权无半成品及报告事务回滚。独立复审发现全档案刷新跨期限、进入成员慢查询越过旧截止、普通导出暂存位置三个 P1 后均收敛；明确保留强杀瞬间显式导出目录 .partial 边界。
- **Windows CI 复验**：2026-12-22 12:45（北京时间）[独立 run 50972869463](https://github.com/ybochuan/HealthDesk/actions/runs/50972869463) 已实际通过 Web regression、固定 OCR 模型/MSVC 准备、完整原生测试及编译；上一轮 CRLF 误报已闭环。CI 不代表真实 WebView2 界面交互或物理锁屏、休眠通过。
- **下一步**：真实 WebView2、系统锁屏/实际 900 秒/休眠待验；不能将替身编译当实机。IA-3a 继续以同账户共享库存为独立域、新账户空柜、不迁移旧测试库存；IA-4 收敛恢复/导出与私密范围，再进入 R2/R3。

## 2026-12-22 · IA-0 / IA-1 账户与家庭成员改造候选

- 用户确认项目仍在开发期，没有实际使用数据，不要求旧账户或旧测试库存的兼容迁移。允许采用新结构，不自动删除/覆盖旧目录、旧库或备份。基线 `3b0b458a8986098484195c478dccc96755a0c8ed`，独立候选 `feat/ia1-account-member`；未合入 main、未安装或修改用户本机。
- **IA-0**：[实施清单](docs/19-账户权限与接入专项实施清单.md) 对固定基线 85 个 Tauri IPC 做数据域与权限分类，无遗漏/重复，明确新账号格式、共享药箱、独立私密与 R2/R3 边界。更新 AGENTS/产品与技术规范；取消旧账户迁移和旧柜期初并账路线；既有明确输入口令、恢复副本的成员备份路径暂保，IA-4 按新格式收口。
- **IA-1**：新账号 SQLCipher 目录使用独立 schema 版本、account_id、owner_principal_id、self_member_id、固定登录名；物理 display_name/relationship_code 替代旧列（旧程序查询拒绝）。成员身份与显示名分离，可新增/编辑同名不同标签成员，不可归档本人；来源与关系分开，归档/恢复非删除，修订冲突拒绝并保留草稿。现有成员随机密钥、独立加密档案与已有正常备份链继续使用。原生进入/恢复带当前 Member 快照，UI 必须核对目标 ID；同名报告/表格确认和操作页显式带区别标签，普通 Visit 明文导出不隐式写入标签。
- **复审收敛**：活跃或锁定会话保留 OS 成员租约（锁定后无数据库连接/密钥），阻止其他窗口编辑或归档而出现旧标签或归档后旧提示；归档前须关闭该成员提醒。锁定仅留期望成员 ID，清空名称/标签。返回错档案或缺少权威身份时拒绝显示并注销回登录（注销失败禁用再次解锁）。全局跨进程提醒与系统事件的完善仍属 IA-2，未声称通过 Windows 物理锁屏/休眠验证。
- **错误码**：新增 `account.schemaUnsupported`、`member.alertsEnabled`、`member.inUse`。登记直接使用新码，不虚构 legacy 映射；扫描校验实际生产常量引用、忽略注释/字串/use/生成文件/测试，死码仍拒。保留 65 个旧串、0 残留。校验 71 个规范码、23 域，173 个非错误字面量，401 次出现。
- **验证（仅云端合成测试）**：Node 24 前端测试 187/187，类型检查与 Vite 构建通过；IA-1 Chromium 合成 IPC 两组（中文浅色 853×480、英文深色 1280×720），V2 设计原型 853/1440 两种视口（云端 Chromium 替代 Edge 启动，非 Windows）。R0 合同校验通过 10 个共存投影、26 个无效批次、18 个 raw JSON + 5 个边界、7 组/30 次操作。Rust stable 1.100.1 + SQLCipher 真实加密文件隔离 fixture `p0/mobile-ingest-r1/session/check.py --existing` **85/85 通过、0 失败、1 个真实 OCR 用例明确过滤**；含新增 6 个 IA-1 真实库用例（固定账号身份、同名冲突、归档/恢复和租约、旧格式双向拒绝、最新成员身份、锁后提醒档案互斥）及既有备份/私密/隔离/R1 会话用例。原生 Tauri GUI、真实 OCR 不在该 fixture。
- **未验与下一步**：完整 Windows MSVC Tauri/OCR 构建与真实 WebView2、锁屏/休眠待独立验收；尚未实现账户共享药箱、IA-2 权限内核、R2/R3 正式采集或真实手机。先完成 IA-1 候选审查，再进入 IA-2；不得因旧测试柜已能使用而提前标记 IA-3 完成。

## 2026-12-21 · 离线医学参考库集成（第一批准入）

- 在独立 worktree `D:\HealthDesk-worktrees\offline-medical-reference-20261221` 的集成分支 `integrate/offline-medical-reference-20261221`，以 `origin/feat/offline-medical-reference`（`977490a`）为来源整合离线医学参考库。最初基线为 `origin/main` `b17f73a`；`origin/main` 随后前进到 `ad88184`（错误码体系 v1.1、成员健康模块与最新工作区记录），已将最新主线合入并重新对齐，保留主线全部既有改动。冲突按主线语义逐项合并；医学参考库界面、数据、原生命令及文档接入，文档编号 16–18。原工作区全程未动。
- 初版集成为提交 `1a45318`（37 文件，+4851/−22）并推送，PR 因主线前进暂报冲突后，将 `ad88184` 合入同一分支并重解 `App.vue`、`Desk.vue`、`PROGRESS.md` 三处冲突。按主线错误码体系 v1.1 收口医学参考：注册表新增 `reference` 域 9 个规范码、映射 12 个旧字面量，医学参考命令改返 `healthdesk::CommandResult<Value>`（`command_result_async`），前端改用 `errorMessageKey` 与全局 i18n 展示。`error-codes --check`：68 码、22 域、65 旧字面量（65 已迁移、0 残留、481/481）、167 非错误字面量、33 文件。
- 复验（合入 `ad88184` 后）：`npm test` 169/169、`npm run build` 通过（23.66s）、`cargo test --locked --manifest-path p1/core/Cargo.toml` 63 + 33 通过、`cargo build --locked --manifest-path p1/core/Cargo.toml` 通过；`medical-reference.browser.cjs` 4 组、`medical-reference-focus.browser.cjs`、`v2-interaction-polish.browser.cjs` 2 组、`modal-keyboard.browser.cjs` 12 项、`HEALTHDESK_SMOKE_MODE=v2 node p1/smoke.cjs`、隔离 WebView2 交互均通过。初版集成复验（`b17f73a` 基线）：`npm test` 138/138、`cargo test` 90（57 + 33）、Python `build.py --check` 与 unittest 4/4、浏览器与隔离 WebView2 通过；Windows 下 `build.py`/`test_build.py`/`release.py` 的 SQLite 连接改用 `contextlib.closing`，未改断言。

## 2026-12-22 · Windows 程序更新集成（第二批准入）

- 在独立 worktree `D:\HealthDesk-worktrees\windows-app-update-20261222` 的集成分支 `integrate/windows-app-update-20261222`，从 PR #2 合入后的 `origin/main` `a6f998a` 重开；仅逐提交 cherry-pick `origin/feat/windows-app-update-candidate`（`16adcbc`）的 4 个自有提交（`f827566`、`72d8d6d`、`530306e`、`16adcbc`），不整支盲合，不带共享历史。冲突只在 `App.vue`、`main.rs`、`PROGRESS.md`，按主线结构合并。初版以旧错误字面量返回；按主线错误码体系 v1.1 收口：注册表新增 `appUpdate` 域 9 个规范码及 9 条旧字面量映射，`app_update.rs` 三个命令改返 `healthdesk::CommandResult<Value>`，`program-update.ts` 与测试改用 `errorMessageKey`。
- 复验（合入错误码体系后）：`npm test` 177/177、`npm run build` 通过、`error-codes --check` 77 码/23 域/74 旧字面量/490 迁移/169 非错误字面量/34 文件、`cargo test --locked --manifest-path p1/core/Cargo.toml` 63 + 33 通过、`cargo build --locked --manifest-path p1/core/Cargo.toml` 通过。`program-update.browser.cjs` 5 组、`package-updater-candidate.test.cjs` 4 项通过。
- **Windows 隔离 Win11 实机验收未执行**（本机无可用 VM、无管理员权限）：签名候选包 v1→v2 实机升级、重启后的版本与合成档案保留、取消及无更新路径待验；PR 留待验证，不合入、不发布、不部署、不安装宿主机、不覆盖日用版、不接触真实健康档案。
- 合入推进后的 `origin/main` `3e96c65`（含 `53223c1` 与审计遗留修复）到本分支（merge 提交 `d774698`；仅 `PROGRESS.md` 冲突，两边章节均保留）后复验：`npm test` 182/182、`npm run build`（23.13s）、`error-codes --check` 77 码/23 域/74 旧字面量/490 迁移/169 非错误字面量/34 文件、`cargo test --locked --manifest-path p1/core/Cargo.toml` 63 + 33 通过、`cargo build --locked --manifest-path p1/core/Cargo.toml` 通过；`program-update.browser.cjs` 5 组、`medical-reference.browser.cjs` 4 组、`medical-reference-focus.browser.cjs`、`v2-interaction-polish.browser.cjs` 2 组、`modal-keyboard.browser.cjs` 12 项、`package-updater-candidate.test.cjs` 4 项通过。Windows 隔离 Win11 实机验收仍未执行，PR 仍待验不合入。

## 2026-12-21 · Windows 更新候选：断网保留、安装前复核与重启结果

- 已校验的包在本次运行保留；重新检查失败不丢包，确认安装只复查同源清单，不重复下载。发布撤回或版本、地址、签名变更时不安装旧包。更新记录只存候选 AppData 的原版本和目标版本；下次启动按实际运行版本在登录页展示结果，不触碰健康档案。
- 本次在临时联合候选验证（`b7a1cd0` + `f827566` + 本轮修复）：`npm test` 148/148，`npm run build` 及 4 项打包静态检查通过；Chromium 合成 IPC：更新专项 5 组、日历/活动交互 2 组和参考库焦点专项通过，不等同 Windows 原生验收。
- Windows 原生编译、签名安装包、隔离 v1→v2、撤回/取消的真实安装器和重启验证待做；日用版迁移另验。不推送、不发布、不覆盖任一远端分支或日用安装。

## 2026-12-21 · Windows 程序更新候选（独立分支）

- 前端默认不联网。设置说明如何退出账号；登录页手动检查、下载并再次确认安装，页内等待状态不因关闭对话框丢失。仅隔离候选有入口。
- Windows 候选仅允许固定 HTTPS 源和同源包，无重定向；程序版本、下载内容与签名一致才交给 Tauri/NSIS。重新检查或关闭应用不会保留下载包供以后自动执行。无需读取健康数据或变更数据库。
- [候选打包与 Windows 验收](docs/14-windows-app-updater-candidate.md)：日用首装不变。待 Windows x64 原生编译、签名打包和隔离 v1→v2 实机检查，未发布、未部署。

## 2026-12-22 · 审计遗留修复复核（报告参考回链补齐）

- 复核 `origin/fix/healthdesk-audit-findings`（`b7a1cd0`）相对已入主线的 `81e777b`：只提取仍未在主线的独立缺口，不整支合入。报告草稿的「说明与比对」重新带回报告 id、原行 index 与返回原草稿原文的 `open` 回调，从参考库「查看原报告」可直接回到原报告原文，且不重复读取；Desk 的 `ReferenceSourcePoint` 保存该回调；医学参考搜索占位示例改为库内可查的「糖化血红蛋白、LDL-C」／「HbA1c, LDL-C」；补报告参考单测与浏览器回链回归，并删掉旧重复断言。
- 复验：`npm test` 171/171、`npm run build`（19.40s）、`cargo test --locked --manifest-path p1/core/Cargo.toml` 63 + 33 通过、`cargo build --locked --manifest-path p1/core/Cargo.toml`（12.28s）；`medical-reference.browser.cjs` 4 组、`medical-reference-focus.browser.cjs`、`v2-interaction-polish.browser.cjs` 2 组通过（Edge headless、仅合成数据）。本项为通用界面修复，无数据库、权限或真实健康数据变更。

- 将随后前进的 `origin/main` `53223c1`（失败时清理暂存注册与档案文件、侧栏折叠重置、总览卡片缓存上限）合入本分支（merge 提交 `3016869`）后复验：`npm test` 174/174、`npm run build`（23.51s）、`cargo test --locked --manifest-path p1/core/Cargo.toml` 63 + 33 通过、`cargo build --locked --manifest-path p1/core/Cargo.toml` 通过；`medical-reference.browser.cjs` 4 组、`medical-reference-focus.browser.cjs`、`v2-interaction-polish.browser.cjs` 2 组、`modal-keyboard.browser.cjs` 12 项通过。合并后首次 `medical-reference-focus.browser.cjs` 曾一次退出码 1，随后连续 3 次及同序列重跑均通过。

## 2026-12-22 · 坏备份、私密撤权与药箱边界补验

- **备份失败保护**：Windows 调试版在有药箱、周期和附件的合成账本上验证，备份文件缺失、截断或损坏时都不能新增成员或发布新档案；原成员和完好的备份不受影响。随后仍能从完好备份恢复，账本和 PNG／JPEG 原件逐字节一致。另复跑原生恢复的三个进程中断点，全部通过。没有填盘，恢复目标实际空间不足仍待隔离磁盘验证。
- **生活安全卡撤权**：原件预览和导出分别启动后，用测试闸门确认操作仍在进行，再在 Windows WebView2 界面撤权。两项均通过：迟到预览不显示，导出无成功提示、成品或半成品；独立重新授权后仍能打开安全卡模块。此为调试版定向用例，未替代物理锁屏、休眠或旧综合脚本。
- **家庭药箱边界**：JPEG 附件读取及恢复后核对原始字节通过；未过期／到期当天拒绝过期处置，过期次日允许并正确更新库存；实际用药作废后从关联候选移除，后端拒绝再次关联。用药页到药箱的反向入口仍未实现。
- 全程使用随机临时合成档案及调试副本；未动日用版、系统盘设置或真实健康档案。

## 2026-12-22 · 家庭药箱导出、用药关联与库存补验

- **导出通过**：当前成员会话只导出选中的批次。默认不带历史和附件；显式选择后，历史仅含库存和资料修订，选中 PNG 原件逐字节一致，不混入其他批次、附件及用药标记。过期版本、重复或外批附件、未知批次、切成员后的旧会话和跨成员导出均被拒，未新增成品或半成品。此为成员会话授权，不是私密空间的独立二次解锁。
- **库存通过**：库存 10 的批次出库 11 被拒，快照无变化。正常出库 2.5、盘点为 7、更正为 7.25；余额、动作顺序和更正理由能在历史核对。
- **用药关联部分通过**：登记实际用药、关联和解除关联均未扣库存；药箱可按该次用药筛选关联批次。**「用药与反应」页面没有反向打开药箱批次的入口**，不能标为双向跳转通过；若需要该体验，应新增反查入口后再测。
- 使用 Windows 调试副本、合成档案和临时导出目录；未改运行时、未安装或覆盖日用版。本轮未覆盖原生锁屏、跨机及晚期发布验收。

## 2026-12-21 · 双成员隔离、备份恢复与安全卡桌面补验

- **药箱与周期记录**：Windows 调试版用两个合成成员跑通原生 IPC。第二成员不能读写第一成员的批次、周期记录或药箱 PNG，切换后旧会话被拒；第二成员自己的周期记录也未进入第一成员备份。错误备份口令不新增成员；正确口令恢复到独立成员后，两个账本、库存余额、修订历史及 PNG 原始字节完全一致。修改恢复副本后，原档仍与恢复前一致。
- **生活安全卡**：在 Windows WebView2 的私密空间定向冒烟通过：过敏信息未人工确认不能保存，确认后可新建并读取；关闭私密面板后内容清除，重新打开必须再授权，成功后恢复显示。本次没有用旧的跨模块冒烟结果代替；旧 `private-v15` 综合脚本仍需对齐当前导航和模块。
- **该轮边界**：药箱导出、用药关联与盘点的后续结果见上方 12 月 22 日补验；P3 A8 的物理锁屏、休眠、原生 DPI 和跨机恢复仍未覆盖。本次只使用随机临时合成档案和调试副本，未安装或覆盖日用版。

## 2026-12-21 · Windows 最新工作区复验与剩余验收

- **已复跑（合成数据）**：错误码注册表门禁（59 个码、53 个旧标识无残留）；前端 155/155、`vue-tsc --noEmit` 与 Vite 构建；Rust 63 + 21 项、Windows 调试构建均通过。R0 使用临时隔离依赖验证 IANA 2026f、共享向量与 30 次状态操作；R1 独立测试 27 项通过（另 1 个中断测试子进程由主用例调用），原生会话专项 10/10 通过。
- **可操作的 Windows 回归**：WebView2 安装判定 13 组合成参数、V2 设计 853/1440、Edge 模拟 IPC 键盘 12 组合和界面 2 组合通过；Windows 调试桌面 V2、报告参考区间与原页焦点、P2 周回归通过。周回归脚本改按结构化 IPC 错误码断言，区分记录状态与版本冲突；未更改运行时行为。
- **当前源码新增常规入口**：`MemberRecordsPage.vue` 已从成员导航打开家庭药箱和女性健康；这不是旧版隔离药箱页签。核对调试窗口加载本次前端资产后，用全新合成档案验证女性健康创建、修订、作废、恢复；家庭药箱批次创建、入库、流水及页面重开回读。源代码存在常规入口，不代表安装包已发布，也不等于这两个模块完成开放验收。旧 `private-v15` 冒烟运行未通过，旧导航／关联步骤与当前源码需重新对齐；保留此项，不以原生绿灯代替。
- **P3 还差的**：新成员账本的跨成员隔离、带记录和原件的备份恢复、附件／实际用药反查／授权导出与完整库存组合；A1–A3 的精确重复样本、旧档迁移、`SQLITE_FULL`、错误口令和截断恢复、重锁后旧句柄、全目录扫描、满容量分项压测及 A3-11 三态基线。A8 的物理锁屏、休眠唤醒、真实超时、原生 DPI、跨机恢复和开放评审仍未整体通过。
- **需单独环境**：新版无 WebView2 干净机断网安装、候选覆盖与回退，以及 Windows 更新分支的签名实机升级需隔离虚拟机；既有 P2 用户实测与本次参数检查不能替代。DSH 的医学参考库分支验收独立；R2、真实设备端到端不在本轮。未触碰真实档案，未安装或覆盖日用版。

## 2026-12-21 · B3 / P3-4 家庭药箱首轮隔离开发

- [药箱界面](p1/web/src/CabinetEditor.vue)与[批次明细](p1/web/src/CabinetLot.vue)已接入 `private-v15`。可新建空药箱，独立管理药品和保健品的归属、批次、购买、开封、存放、到期、单位及期初库存。入库、出库、盘点、更正和过期处理先核对再确认。普通用药不自动扣库存，授权药箱内可关联当前成员有效的实际用药并反查批次。
- 原生库存规则（历史路径：`p1/core/src/private_space/cabinet.rs`，未在当前 Git 中保留）采用定点数量，保留流水原文。资料修订不能改余额和单位，不能让历史流水与购买或到期日冲突。沿用加密修订历史、作废恢复、操作编号防重与按范围授权导出。药箱新增 JPEG 原件及预览，安全卡仍限 PNG。详见[架构与数据规则](docs/02-技术架构与数据规则.md#b3--家庭药箱v15-隔离开发)。
- 开发验证使用 Node 24，本机 npm CLI 在 `p1/web` 运行 `test` 153/153、`run build` 通过（保留 Vite 大分块提示）。`node p1/web/scripts/error-codes.mjs --sync` 和 `--check` 通过（29 文件、59 码，非错误字面量出现次数由 314 增至 318，已同步两处固定数量断言）。根目录加载 `.p0/p1-env.ps1`，`cargo test --locked --manifest-path p1/core/Cargo.toml` 64 + 21 通过，`cargo build --locked --manifest-path p1/core/Cargo.toml` 通过。[原生合成测试](p1/core/src/v15_tests.rs)验证重复操作、版本冲突、库存变动、实际用药关联不扣库存、普通导出隔离、备份恢复后独立授权和 JPEG 原始字节。
- 原型 `node design/v2/check.cjs` 通过。`HEALTHDESK_SMOKE_MODE=v2` 的登录、尺寸、总览与布局调试回归通过。`HEALTHDESK_SMOKE_MODE=private-v15` 运行 `node p1/smoke.cjs .p0/target/debug/healthdesk.exe` 通过，覆盖同药两批、超量拦截、过期处理、JPEG 附件预览和排除原件的单批导出、重开、浅深色中英文逻辑视口、第二成员和 173 个非导出文件扫描。见中文窄窗（历史路径：`p1/out/cabinet-zh-dark-853x480.png`，未在当前 Git 中保留）、英文宽窗（历史路径：`p1/out/cabinet-en-dark-1440x900.png`，未在当前 Git 中保留）与本机 `.p0/b3-{tests,build,web-tests,web,desktop,design,v2}.log`。
- 按本轮指示跳过阶段验收，未打包、部署或开放日用入口。实际用药反查及完整盘点更正组合尚未逐项桌面操作，物理锁屏、原生 DPI 和跨机恢复仍待验证。后续业务按路线为 B1 女性健康。

## 2026-12-21 · B 线开工，B4 / P3-5 生活安全卡隔离样板

- 依[已确认的业务顺序](docs/08-后续工程与交付路线.md)先做安全卡。新增[编辑](p1/web/src/SafetyCardEditor.vue)、[查看](p1/web/src/SafetyCardView.vue)及[原生结构与校验](p1/core/src/private_space/safety.rs)。支持紧急联系人、已确认过敏信息与原件引用、急救备注、修订、作废恢复、按 A7 预览和授权导出。原笔记不迁移，不读取或转换用药不良反应。新写入的 v15 操作回放快照增加模块加密。
- 前端使用 Node 24 和本机 npm CLI 在 `p1/web` 执行 `test`（150/150）、`run build`（通过，保留大分块提示）。新增 Rust 文件后运行 `node p1/web/scripts/error-codes.mjs --sync` 和 `--check`（28 个文件，59 码）。加载 `.p0/p1-env.ps1`，运行 `cargo test --locked --manifest-path p1/core/Cargo.toml`（63 + 21 通过）、`cargo build --locked --manifest-path p1/core/Cargo.toml` 通过。[合成恢复测试](p1/core/src/v15_tests.rs)覆盖错误模块、缺少确认或依据、重复保存、普通快照隔离、独立导出、新档案恢复后重新授权和原件字节比对。
- `node design/v2/check.cjs` 通过。分别设置 `HEALTHDESK_SMOKE_MODE=private-v15`、`v2` 运行 `node p1/smoke.cjs .p0/target/debug/healthdesk.exe` 均通过。隔离桌面验证手工确认、引用 PNG、修订、仅导出卡片、锁屏事件、第二成员隔离、171 个非导出文件扫描，以及 1440×900、853×480 逻辑视口和浅深中英文。见中文窄窗（历史路径：`p1/out/safety-card-zh-dark-853x480.png`，未在当前 Git 中保留）、英文宽窗（历史路径：`p1/out/safety-card-en-dark-1440x900.png`，未在当前 Git 中保留）和本机 `.p0/b4-{web-tests,web,tests,build,desktop,design,v2}.log`。
- 本轮为隔离调试开发，跳过阶段验收。未开放日用入口，未打包或部署。图片限 PNG，未做物理锁屏、原生 DPI 或跨机恢复验收。下一步按路线推进 B3 家庭药箱的归属、批次、开封、存放和到期，药箱上线前补 JPEG。

## 2026-12-21 · UI 视觉走查 · 按用户要求恢复原登录页

- 用户发来原登录页截图，明确要求「按回原来这个登录页面」。已撤销本轮针对登录页的全部视觉修复：`Gate.vue` 错误提示回原样，`app.css` `.entry` 回 `min(850px,96vw)` 并删 `.gate .gate-alert` 占位，`base.css` 的 select 规则收回到 `.p2-form-dialog select`，`v2.css` 删除 `.gate .entry` 在 ≤480px 的 padding/gap/font-size 规则。登录页布局、字号、间距与文案恢复原值；不影响其余弹窗修复。
- 复测：`login_matrix.restored.json` 与改动前 `login_matrix.before.json` SHA-256 完全一致（CF8C2A6D…C548，逐字节）；1440×900 scroll 1440×900，375×812 scroll 380×812（原值）；`vite build` exit 0。见 `.p0/ui-audit-vision/report-restore-login.md`。
- 此前「高中级问题修复与复测」「剩余低级别问题修整」两节涉及登录页的改动均以上述撤回为准。

## 2026-12-21 · UI 视觉走查 · 剩余低级别问题修整（已按用户要求撤回登录页改动）

- 按用户指示处理 `report-retest.md:36-37` 仅剩的 1 条新观察（低）：375×812 登录 default 标题「欢迎使用 HealthDesk」折两行（207.6×72）。`p1/web/src/v2.css:139-140` 在既有 `@media screen and (max-width:480px)` 块内新增 `.gate .entry form>.spread{gap:0}` 与 `.gate .entry form>.spread h1{font-size:22px}`，只改 CSS。
- 复测：375 全 8 状态 h1 均 33px 高（单行，default 200.9×33），scrollWidth=375、scrollHeight=812、overflow=0；1440×900 全 8 状态与 `login_matrix.after.json` 逐项相同（8/8）；375 en 同修（229.5×33 单行），1440 zh/en 不变。vision-lens default 无 computed findings；lens_compare 7.96%/10 区（「欢迎使用」+「HealthDesk」两行 → 一行）；8 张 375 回归扫描无新 high/medium。`vue-tsc --noEmit` exit0、`vite build` exit0（44.34s）、`node --experimental-strip-types --test tests/*.test.mjs` 148/148 pass。详见 `.p0/ui-audit-vision/report-polish.md`。
- 剩余：无。

## 2026-12-21 · UI 视觉走查 · 高中级问题修复与复测

- 首轮 UI 视觉走查（`p1/web/dist`，Playwright + vision-lens，1440×900 / 375×812）交付 `report-login.md`、`report-dialog.md`、`report-components.md`（`.p0/ui-audit-vision/`，已忽略）。按用户指示只修去重后的 5 组高/中：375 登录全状态 5px 水平溢出；错误提示使卡片/submit 位移 26.5px；全局 select 字面只露 9px；375 睡眠弹窗日期省略号截断；弹窗关闭 span 20×20 且键盘不可达。
- 改动（5 文件）：`p1/web/src/app.css:14` `.entry` width `min(850px,100%)`；`app.css:23-24` 新增 `.gate .gate-alert{min-height:37px}` 占位及 `aria-hidden` 隐藏；`app.css:59` 新增 `.p2-form-dialog .t-dialog__close` 44×44 点击区；`p1/web/src/base.css:101` 新增 `select{padding-block:0}`；`p1/web/src/v2.css:137-138` ≤480px `.p2-form-dialog .pair{grid-template-columns:1fr}` 与 `.gate .entry form{padding:16px}`；`Gate.vue:114` 错误提示改 `.gate-alert` + `:aria-hidden="!error"`；`P2Dialog.vue:4,9,28-39` 补 `t`、关闭控件 tabIndex/role/aria-label/Enter·Space。详见 `.p0/ui-audit-vision/report-retest.md`。
- 复测：375 全 8 状态 scrollWidth 380→375、scrollHeight 812、overflowing 0；1440/375 default↔error 的 entry/submit 位移差 0；select computed padding-block 0、像素字高 9→12px；375 弹窗日期完整 240.5px 单列、dialog 11.3,76,352.5×660 无内滚；关闭按钮 44×44、Tab 首站、点击/Enter/Space/Escape 可关。vision-lens after 16 张无新 high/medium；新观察 1 个低：375 default 标题因变窄折两行（207.6×72），copies 原「份」孤字随变窄消失。无未处理高/中。
- 验证：`vue-tsc --noEmit` exit0；`vite build` exit0（两次，20.18s / 20.33s）；`node --experimental-strip-types --test tests/*.test.mjs` exit0 148/148 pass、0 fail；`15_retest.out.txt`、`16_after_pixel_probe.py` 的几何/像素测量与 lens_compare 一致。未跑桌面冒烟/截图验收（本轮仅 Web 样式）。
- 剩余与下一步：无新 high/medium；低级别新观察待下轮评估。工作区另有既有未提交改动（错误码 v1.1）未动。

## 2026-12-21 · P3-1 私密空间 A4、A5、A7 隔离开发

按本轮要求跳过阶段验收。仅在合成档案的 `private-v15` 调试入口接入，未开放常规入口、打包或替换日用版本。A1–A8 仍未整体验收。

- **A4**　原有 PNG 附加、读取和预览已接通。新增文件归属核对、取消选择、移除、同事务换件、历史原件回看和加载中关闭。换件追加移除和附加两次历史，失败整体回滚。正文可修订、作废和恢复。模块独立按固定五分钟清理，切换关闭预览。
- **A5**　原有同模块及日常引用扩展为双向查看。可从日常读数发起、从私密记录发起或跨安全卡和药品柜建立关联，支持跟随最新、固定历史版本、解除原因、作废隐藏与恢复。日常反查仅在已解锁的隔离面板内，普通快照不添加私密索引。跨模块事件保存在来源模块的加密历史中，单模块读写结果不返回这些事件。代码见 [history.rs](p1/core/src/private_space/history.rs)、[access.rs](p1/core/src/private_space/access.rs)。
- **A7**　原先导出全部有效原件，改为默认空选、按记录选择正文、正文修订历史与当前有效 PNG，预览后再次确认明文 JSON。正文历史含原文和修订原因，不含关联与附件。整张图片是否在范围内由用户核对，未确认不得导出。原生许可绑定清单与模块版本，撤权及锁屏可在等待账户锁前通知导出工作线程，交付前复核。普通导出未改。界面见 [PrivateSpaceV15.vue](p1/web/src/PrivateSpaceV15.vue)。
- **开发验证**　Node 24 在 `p1/web` 用本机 npm CLI 运行 `ci`、`test`（148/148）、`run build`（通过，保留 Vite 大分块提示）。`node p1/web/scripts/error-codes.mjs --check` 通过。根目录加载 `.p0/p1-env.ps1` 后运行 `cargo test --locked --manifest-path p1/core/Cargo.toml`（62 + 21 通过，含 [v15 新增两例](p1/core/src/v15_tests.rs)）及 `cargo build --locked --manifest-path p1/core/Cargo.toml` 通过。原型 `node design/v2/check.cjs` 在 853、1440 宽度通过。日志位于本机 `.p0/a457-{ci,test,web,native,build,design}.log`。
- **隔离桌面回归**　分别设置 `HEALTHDESK_SMOKE_MODE=v2`、`private-v15`，执行 `node p1/smoke.cjs .p0/target/debug/healthdesk.exe` 均通过。覆盖 V2 登录和总览、双模块固定版本反查与撤权隐藏、取消选图、同名换件和旧件字节、加载中关闭、按范围导出与中断、第二成员隔离。中英文浅深色逻辑视口 1440×900、853×480 覆盖导出核对页。证据见本机 `.p0/a457-v2.log`、`.p0/a457-pv2.log`、窄窗截图（历史路径：`p1/out/private-v15-en-light-853x480.png`，未在当前 Git 中保留）。日常双向引用和正文历史文件内容由原生用例验证，未逐项做桌面操作。
- **范围与下一步**　保留 PNG 规格与历史存储上限。A6 恢复副本联测、A8 原生缩放、物理锁屏与开放评审等仍待安排。后续可用恢复副本复核固定版本、换件历史与导出范围。

## 2026-12-21 · 错误码体系 v1.1：独立审查与验证收尾

- 审查：两路只读独立审查（Rust 载荷/日志/命令覆盖率与前端映射/文档一致性）无阻断。复核并修复 1 个高优先级语义回归：[PrivateSpaceV15.vue](p1/web/src/PrivateSpaceV15.vue) 的 `fail()` 曾对 `context === 'auth'` 的 `private.grantExpired` 先清理模块并置 `pvExpired`，与基线 `privateLocked` 在认证上下文的 `pvDenied` 行为不一致；现 auth 上下文的 `private.credentialInvalid` / `private.grantExpired` / `input.invalid` 均走 `pvDenied`，仅非 auth 上下文清理模块，并新增回归测试锁定。4 个前端测试夹具的旧串改为规范码（`agenda-recovery`、`alert-settings-order`、`alert-settings`、`clock`），旧串扫描扩为全部 53 个 legacy 名。
- 验证（修复后复跑）：`node p1/web/scripts/error-codes.mjs --check` 通过（59 codes / 21 domains / 53 legacy literals 全部 migrated / 0 occurrences / 465 of 465 / 123 non-error literals / 27 files）；`p1/web` `npm test` 148/148 通过（新增 1 条私密 auth 回归）、`npm run build` 通过（`✓ built in 20.11s`）；`cargo test --locked --manifest-path p1/core/Cargo.toml` 60 + 21 通过、0 失败；`cargo build --locked --manifest-path p1/core/Cargo.toml` 通过。未重跑桌面冒烟与截图验收。
- 审查残余（未改）：`error.rs` 的 getrandom 失败回退 traceId 可由时间戳预测且无直测；`errors.ts` 的 traceId 仅判非空字符串；`error-codes.mjs` 的 `validate(reg,msg)` 可跳过 publicText 校验、规则文案硬编码 59。均为低风险，不影响本轮结论。

## 2026-12-21 · 错误码体系 v1.1：C 阶段完成（对象化错误载荷、结构化日志与公开清单）

- 方案同步：更新 [错误码与错误处理方案](docs/14-错误码与错误处理方案.md) 顶部状态、§1 C 段、§4.1、§10、§11（A–C 已完成）、§12 验收与 §13 检查单；[docs/02](docs/02-技术架构与数据规则.md) 改为 `{ code, traceId }` 命令载荷与结构化日志口径；[AGENTS.md](AGENTS.md) 错误码章节同步；新增注册表生成的 [错误码公开清单](docs/15-错误码公开清单.md)（59 码，含含义、建议操作与可重试），`--check`/`--sync` 增加该文件的 `renderPublicList` 校验与重写。
- 运行时：新增 [p1/core/src/error.rs](p1/core/src/error.rs) 的 `AppError { code, trace_id, command }`（Serialize 仅 `{code, traceId}`，traceId 为 32 位小写十六进制随机值，command 不序列化）、`CommandResult<T>`、`command_result` / `command_result_async` 与 `log_error`（失败时向 stderr 写一行不含内容的 JSON：time/level/code/traceId/command）。`main.rs` 48 个与 `private_preview.rs` 22 个可失败 `#[tauri::command]`（共 70 个）改返回 `CommandResult<T>`；4 个不可失败命令保持原签名。
- 前端清理：`errors.ts` 的 `normalizeError` 只接受已登记规范码字符串、`Error` 或 `{ code, traceId? }` 对象，未知码落 `app.unexpected` 且不回显原文；`error-catalog.ts` 删除 `legacyErrorCodes`（只剩 59 个规范码）；`messages.ts` 删除旧错误文案键；`SleepImport.vue`、`TcxPreview.vue`、`Desk.vue` 等改走 `presentError`；`errors.test.mjs` 与 `error-codes.test.mjs` 更新为对象载荷与 C 终态（新增公开清单校验）。
- 验证：`node p1/web/scripts/error-codes.mjs --check` 通过（59 codes / 21 domains / 53 legacy literals 已迁移 / 0 occurrences / 465 of 465 / 123 non-error literals / 27 files）；`p1/web` `npm test` 147/147 通过、`npm run build` 通过（`✓ built in 16.79s`）；`cargo test --locked --manifest-path p1/core/Cargo.toml` 60 + 21 通过、0 失败；`cargo build --locked --manifest-path p1/core/Cargo.toml` 通过。
- 剩余问题与下一步：未重跑桌面冒烟、视口/主题截图验收；错误码体系 v1.1 按方案 A–C 阶段收尾，无后续阶段。

## 2026-12-21 · 错误码体系 v1.1：B2 全量旧串迁移与前端分散映射收口

- 方案同步：更新 [错误码与错误处理方案](docs/14-错误码与错误处理方案.md) 顶部状态、§1 新增 B2 段、§4.1 前端说明、§10、§11 阶段表（B2 已完成、C 待开工）与 §12 测试说明；[docs/02](docs/02-技术架构与数据规则.md) 同步“后端 B1–B2 已全部返回规范码”。
- 后端：B2 完成剩余 47 个旧串、407 处逐调用点替换（25 个生产源文件 + 4 个测试文件），返回值改引 `error_codes::*` 规范码常量。余下 split 旧串按 §8 分流：`revisionConflict` 61 → `record.revisionConflict` / `record.stateConflict` / `operation.conflict`；`storage` 19 → `storage.failed` / `internal.unavailable`；`conflict` 5 → `profile.exists` / `file.alreadyExists` / `restore.conflict`；`ocrFailed` 5 → `report.ocrFailed` / `internal.unavailable`；`privateLocked` 2 与 `LOCKED` 45 处 → `private.credentialInvalid` / `private.grantExpired`；`invalid` 116 + `input` 83 → `input.invalid`，其余 renamed 旧串整词迁移。`--sync` 后 53 个旧串全部 `migrated: true`、`count: 0`，`migratedLegacyLiterals: 53`、`migratedLegacyLiteralOccurrences: 465`、`legacyLiteralOccurrences: 0`、`legacyLiteralBaseline: 465`、`filesScanned: 26`。
- 前端：25 个 `p1/web/src` 文件收口，各页改用 [errors.ts](p1/web/src/errors.ts) 的 `isLockedError` / `isErrorCode` / `presentError` / `errorMessageKey`，移除 `privateLocked`、`revisionConflict`、`storage`、`input` 等分散映射与直接比较；[PrivateSpaceV15.vue](p1/web/src/PrivateSpaceV15.vue) 的 `mapFailure` 改为 `normalizeError(e).code` 与规范码分支。
- 测试：`error-codes.test.mjs` 的 B1 基线断言更新为 B2 终态并覆盖迁移负例；`node p1/web/scripts/error-codes.mjs --check` 通过（59 codes / 21 domains / 53 legacy literals，53 migrated / 0 remaining / 465 of 465，108 non-error / 26 files）；`p1/web` `npm test` 148/148 通过、`npm run build` 通过（`✓ built in 21.77s`）；`cargo test --locked --manifest-path p1/core/Cargo.toml` 57 + 21 通过、0 失败（首轮 56+1 暴露 follow.rs `current()` 把 `voided` 布尔取反，已修复）；`cargo build --locked --manifest-path p1/core/Cargo.toml` 通过（7.60s）。
- 剩余问题与下一步：未重跑桌面冒烟、视口/主题截图验收；C 阶段待开工——`{code, traceId}` 对象化载荷、结构化日志与追踪号、移除旧字符串兼容层与 legacy 映射、清理旧文案键。

## 2026-12-21 · 错误码体系 v1.1：B1 契约落地、前端统一错误入口与首批旧串迁移

- 方案同步：更新 [错误码与错误处理方案](docs/14-错误码与错误处理方案.md) 的状态、§4.1 目标模型与当前实现、§5 旧串只减不增、§6 注册表新字段与 `--sync` 四产物、§10 文案不变量、§11 阶段表（A 完成、B1 完成、B2 下一步、C 后续）、§12 门禁与 §13 检查单；[docs/02](docs/02-技术架构与数据规则.md) 写入规则同步前端归一化与 C 阶段日志口径；[AGENTS.md](AGENTS.md) 错误码章节已在 A 阶段加入，本轮沿用。
- Rust 后端：新增生成物 [p1/core/src/error_codes.rs](p1/core/src/error_codes.rs)（59 个 `pub const` 规范码常量，`--sync` 生成、校验器逐字节核对）；命令签名仍为 `Result<T, &'static str>`，IPC 兼容。首批迁移 8 个旧串、58 处：`locked` 44 处 → `session.locked` 36 处会话守卫（另 `main.rs:436` 等值比较改引常量）、`private.previewUnavailable` 1 处（`private_preview.rs:41`）、`internal.unavailable` 6 处（`private_preview.rs` barrier 互斥锁中毒）；`password` 2 处 → `auth.passwordInvalid`；`badLogin` 5 处 → `auth.invalidCredentials`；`badName` 3 处 → `member.nameInvalid` 2 处 / `member.roleInvalid` 1 处；`userExists` 1 处 → `auth.usernameTaken`；`memberExists` 1 处 → `member.exists`；`conflict` 1 处（`accounts.rs:53`）→ `profile.exists`；`storage` 1 处（`accounts.rs:68`）→ `storage.failed`。`locked`/`password`/`badLogin`/`badName`/`userExists`/`memberExists` 6 个旧串全部迁移，`conflict` 余 5 处、`storage` 余 19 处；生产代码仍余 47 个旧串、407 处。
- 前端接入：新增手写 [p1/web/src/errors.ts](p1/web/src/errors.ts)（`normalizeError` 兼容规范码、裸旧串与 `{code,traceId?}` 对象，未登记一律 `app.unexpected`；`presentError` 按目录返回 `ui`/`retryable`/`messageKey`；`isLockedError`、`isErrorCode`、`errorMessageKey`）与生成目录 [p1/web/src/error-catalog.ts](p1/web/src/error-catalog.ts)（59 码 + 53 旧串过渡映射）。[Gate.vue](p1/web/src/Gate.vue) 不再用 `t(error)` 直接猜键，未知码显示通用文案；全前端 24 处 `'locked'` 直接比较清零，16 个页面改用 `isLockedError`；[PrivateSpaceV15.vue](p1/web/src/PrivateSpaceV15.vue) 改为规范码优先、兼容旧串，保留认证失败（`private.credentialInvalid` → `pvDenied`）与授权失效（`private.grantExpired`/`private.revoked`/`private.disabled` 清理模块）的区分；`messages.ts` 的 `errMemberNameInvalid` 文案改为“请填写有效的名称。/ Enter a valid name.”。
- 校验器与测试：扩展 [p1/web/scripts/error-codes.mjs](p1/web/scripts/error-codes.mjs) —— `legacy` 增加 `migrated`/`migratedCount`，`inventory` 增加 `legacyLiteralBaseline`（465）/`migratedLegacyLiterals`/`migratedLegacyLiteralOccurrences`；`--sync` 回填进度、重写 docs/14 生成表格，并生成 `error_codes.rs` 与 `error-catalog.ts`；已迁移旧串重现、未迁移旧串计数增加、迁移计数或基线不一致、生成物被手改均报错。同步更新 [error-codes.test.mjs](p1/web/tests/error-codes.test.mjs)、[clock.test.mjs](p1/web/tests/clock.test.mjs)（vm 夹具注入 `isLockedError`），新增 [errors.test.mjs](p1/web/tests/errors.test.mjs)（目录一致、归一化、53 旧串映射、对象载荷、呈现策略、文案键、无已迁移旧串直接比较）。
- 验证（本机 Windows x64，Node 24.22.3，合成数据与临时目录，未触碰真实档案）：`node p1/web/scripts/error-codes.mjs --check` 通过（59 codes / 21 domains / 53 legacy literals，已迁移 6 个 / 58 处，仍余 47 个 / 407 处，基线 465；108 非错误字面量 / 26 文件）；`p1/web` 的 `npm test` **148/148 通过**（原 137 + 新增 errors.test 8 项 + error-codes.test 新增 3 项）；`npm run build`（`vue-tsc --noEmit && vite build`）通过（`✓ built in 15.91s`，仅既有 >500 kB 分块提示）；`cargo test --locked --manifest-path p1/core/Cargo.toml` **57 + 21 通过，0 失败**（lib 24.25s，main 21 项；SQLCipher hmac 报错属错口令负例的预期日志）；`cargo build --locked --manifest-path p1/core/Cargo.toml` 通过（dev，6.02s）。
- 剩余问题与下一步：B1 未跑桌面冒烟与视口/主题截图验收（本轮界面改动集中在错误提示与锁屏分支，建议冒烟覆盖 Gate 登录/注册错误、私密空间认证失败与授权失效、会话过期回锁屏及中英文/浅深色呈现）。B2 开工顺序：① Rust 逐域替换剩余 47 个旧串 / 407 处（通用 `input` 83、`invalid` 116、`revisionConflict` 61、`storage` 余 19、`conflict` 余 5 → 导入/报告/OCR → 导出/私密/提醒；`privateLocked` 与常量 `LOCKED` 45 处按认证失败/授权失效分流）；② 前端各页分散映射（`PrivateSpace.vue`、`Desk.vue`、`Reports.vue`、`BodyMap.vue` 等）改用 `errors.ts` 并移除旧串直接比较；③ C 阶段引入 `{code, traceId}` 对象、结构化日志、清理旧文案键与 legacy 映射。

## 2026-12-21 · 错误码体系 v1.1：方案落盘、注册表与 A 阶段门禁开工

- 方案与规范：[错误码与错误处理方案](docs/14-错误码与错误处理方案.md)（v1.1）定稿：59 个规范码（21 个域，`域.原因`，含唯一兜底码 `app.unexpected`）、53 个旧串处置（`renamed` 44、`merged` 2、`split` 7）与前端呈现策略 `ui` 枚举；机器可读唯一源为 [docs/error-codes.json](docs/error-codes.json)。A 阶段只落规范、盘点、文案键与门禁，不改任何运行时、IPC、数据库、授权时长或日志行为；B/C 阶段顺序见 docs/14 §11。
- 全量盘点（基线 `b17f73a`）：`p1/core/src` 25 个生产文件共 53 个错误字面量 / 465 处（含唯一含空格旧串 `session notifications` 2 处），另有常量 `LOCKED = "privateLocked"` 45 处引用；108 个非错误标识字面量 / 297 处列入白名单。`locked`、`storage`、`conflict`、`revisionConflict`、`badName`、`ocrFailed`、`privateLocked` 一词多义按调用点拆分；`invalid`/`input` 合并到 `input.invalid`。
- 交付：新增 [p1/web/scripts/error-codes.mjs](p1/web/scripts/error-codes.mjs)（`--check` 只读校验、`--sync` 重扫并重写 docs/14 生成表格；零新依赖）、[p1/web/tests/error-codes.test.mjs](p1/web/tests/error-codes.test.mjs)（13 项，含负例与扫描器夹具）、[p1/web/src/messages.ts](p1/web/src/messages.ts) 追加 59 组 `err*` 中英文案键（纯新增未接入界面，原有重复键解析行为不变）。同步 [AGENTS.md](AGENTS.md) 新增“错误码与错误处理”章节与验证说明、[docs/02](docs/02-技术架构与数据规则.md) 日志句、[docs/11](docs/11-外部采集契约R0.md) 边界说明（R0/R1 原始码不并入桌面端注册表）。
- 验证（本机 Windows x64，Node 24.22.3，未触碰真实档案）：`node p1/web/scripts/error-codes.mjs --check` 通过（59 codes / 21 domains / 53 legacy literals / 465 occurrences / 108 non-error literals / 25 files）；`node --experimental-strip-types --test tests/*.test.mjs`（p1/web）137/137 通过（原 124 + 新增 13）；`vue-tsc --noEmit` 与 `vite build` 通过（仅既有大分块提示）。本轮无 Rust 代码变更，未重跑 cargo 测试与桌面冒烟；未做界面改动，未做视口/主题截图验收。
- 剩余问题与下一步：B 阶段待开工——① Rust 引入 `AppError { code, trace_id }` 与 `error_codes.rs` 常量，保持 IPC 兼容；② 按 docs/14 §8 将 7 个 `split` 旧串逐调用点映射、常量 `LOCKED` 45 处按认证/授权分流，并逐域替换其余旧串；③ 前端新增 `normalizeError`/`presentError`，替换 `Gate.vue:113` 的 `t(error)` 与 `PrivateSpaceV15.vue`、`PrivateSpace.vue` 等分散映射，未知码落 `app.unexpected`；④ 每批 `--sync`、`--check`、`npm test`、`npm run build`、cargo 测试与冒烟，中英文与浅深色呈现另验。

## 2026-12-21 · R0／R1 最终候选与独立修复集成（合入 main）

- 从最新 `origin/main`（`6782468`）建临时集成分支 `integrate/r01-audit-fixes-20261221`。R0/R1 仅纳入最终分支 `fix/mobile-ingest-r01-final-audit`（`6772306`，基于 `6782468` 的 10 个提交）；旧候选 `feat/mobile-ingest-contract-r0`、`feat/mobile-ingest-offline-r1`、`feat/mobile-ingest-session-r1` 只是最终分支的早期提交，未重复合并，未开启 R2。
- 从 `fix/healthdesk-audit-findings`（`b7a1cd0`，共享历史 `3f6d87c`、`cded63f`）仅按文件提取通用修复：活动概览键盘与日期钻取／返回焦点（`activity-overview.ts`、`ActivityOverview.vue`、`Desk.vue` 对应接入）；`aria-pressed` 与选中态对比度（`#1766DA` 渐变，`BodyMap.vue`、`v2.css`、`AGENTS.md`、`docs/10`）；窄窗侧栏滚动与搜索空态；`modal-focus.ts` 对 `<details>` 的处理；报告导入文本层判定与 OCR／PDF 导入安全（`ocr.ts`、`pdf.ts`、`reports.ts` 及相应测试）。未取其 `PROGRESS.md` 记录、参考库组件／数据／原生模块、`DailyEditor.vue` 及 `Reports.vue` 的参考库接线。
- 暂留未纳入：`feat/offline-medical-reference`（`977490a`，及共享 `3f6d87c`、`cded63f`）、`feat/windows-app-update-candidate`（`16adcbc`，含 `f827566`、`72d8d6d`、`530306e` 及共享历史）、`ci/windows-updater-acceptance-0dc8410`（`cb6e525`）。错误码体系仍是方案，未开工；未安装、未覆盖日用版、未触碰真实健康档案。
- 验证（本机 Windows x64，合成数据与临时目录）：`p0/verify_mobile_contract.py` 默认及 `TZ=Pacific/Auckland`、`TZ=America/Los_Angeles` 均通过（IANA 2026f；schema；10 个共存投影；26 个反例；18 个原始 JSON 向量 + 5 个字节边界；7 组／30 次状态尝试；临时 Python 3.14.11 环境安装 jsonschema 4.26.0、tzdata 2026.6）。`cargo test --locked --offline --manifest-path p0/mobile-ingest-r1/Cargo.toml` 27 项通过、0 失败、1 项子进程辅助用例由主用例驱动。`session/check.py` 新增原生会话用例 10/10；`--existing` 74 项通过、0 失败、1 项真实 OCR 引擎用例按工具设计过滤（SQLCipher 错口令日志属预期）。`cargo test --locked --offline --manifest-path p1/core/Cargo.toml` 57 + 21 项通过；`cargo build --locked --offline --manifest-path p1/core/Cargo.toml` 通过。
- 前端（`p1/web`，Node 24.22.3）：`node --experimental-strip-types --test tests/*.test.mjs` 124/124；`npm run build`（`vue-tsc --noEmit && vite build`）通过，仅大分块提示。`node p1/web/tests/v2-interaction-polish.browser.cjs`（合成 mock-IPC，Edge headless）在 1280×720 中文浅色及 853×480 英文深色减少动态下通过。`node design/v2/check.cjs` 853／1440 通过；`HEALTHDESK_SMOKE_MODE=v2 node p1/smoke.cjs .p0/target/debug/healthdesk.exe` 通过（调试构建、临时目录，未安装）。Windows 原生缩放未单独实测。
- 相对 `origin/main` 共 41 个文件，无二进制、安装包、临时产物或真实健康档案。下一步：经 PR 合入 main 后仅快进同步本地源码；医学参考库、Windows 更新候选、CI 演练与 R2 另行评审。

## 2026-12-21 · R0／R1 解析错误语义对齐

- 合法 JSON 的全零系数先归一为 0，超大指数也不改变其值，非零下溢仍拒绝。Python 先完成批次身份与源修订时间校验，再处理回执或测量投影，与 Rust 对齐；同时出现重复身份和测量偏移错误时先报 `DUPLICATE_ID`。Rust 分块读取和原始解析超限统一为 `TOO_LARGE`。
- 已更新[R0/R1 错误码与处理](docs/11-外部采集契约R0.md#错误码与处理)，仅定义隔离采集候选现有原始码，不改桌面端 IPC。Python 默认及替换宿主时区环境通过（10 个投影、26 个反例、18 个原始 JSON、5 个字节边界、7 组／30 次状态尝试）；独立 Rust 27 项、原生 Accounts/Vault 回归 73 项通过（仅过滤真实 OCR 引擎）。未验 Windows、未接 R2、未动日用版。

## 2026-12-21 · R0／R1 第二轮审查修复

- 仅隔离原型：将稳定档案 ID 与 SQLCipher 内的槽位绑定，重开时沿用原映射；拒绝不匹配的成员集合、缺失绑定的非空旧账本，不迁移真实档案。原生会话桥只用真实 Accounts/Vault 空闲时钟；前台正常活动后旧预览仍可提交，后台不续期，真正过期仍拒绝。
- Python 与 Rust 按无 BOM UTF-8 和 2 MiB 完整字节上限校验（含空白）。跨指标类型改动一律优先返回 `needs_review`，整批不写，增加相同、较低及未知修订号的共享状态用例。
- Linux 合成验收：Python 默认及替换宿主时区环境均通过（10 个投影、25 个反例、15 个原始 JSON、5 个字节边界、7 组／30 次状态尝试）；独立 Rust 27 项通过，崩溃子进程由主用例调用；原生 Accounts/Vault 隔离回归 73 项通过，0 失败，只过滤真实 OCR 引擎测试。未验 Windows 原生与 WebView2，不开启 R2，不改日用版或正式数据库。

## 2026-12-21 · R0／R1 收尾修复候选

- R0 与 R1 的合成入口统一按精确整数验证、拒绝无效 Unicode、规范化日期边界错误。两端固定 IANA `2026f`，不使用宿主区时库；覆盖温哥华新偏移、重复／缺失零时，并保留历史事实的原日期和投影。
- R1 仅对同成员、同来源且完整内容一致的已存批次重放旧回执；不会按新规则重算，也不放行新提交。派生时长用整数毫秒保存，显示分钟经 SQLCipher 回读不漂移；同一来源记录跨指标修订仅返回待核对。10 条合法合成观测可同档案共存；新增 Python／Rust 共享字节用例默认参加测试。
- v15 测试在发授权前冻结逻辑时钟，保留 299 秒可读、300 秒失效，确认票按精确 120 秒验收。只改 `v15_tests.rs`，未改正式授权时长或代码。真实档案、日用版，HTTP、Android、备份迁移均未动。
- 复验：`python3 -B p0/verify_mobile_contract.py` 默认及替换宿主环境均通过（10 个投影、25 个反例、15 个共享原始 JSON、7 组／27 次状态尝试）；`cargo test --locked --offline --manifest-path p0/mobile-ingest-r1/Cargo.toml` 26 项通过，子进程辅助用例由主测试调用；release 空壳构建与 Rust 格式检查通过。`python3 -B p0/mobile-ingest-r1/session/check.py --existing` 并行原生回归 68 项通过，0 失败，只过滤 1 项真实 OCR 引擎测试；覆盖新增原生会话用例和此前波动的 v15 计时用例。
- Windows/WebView2、系统锁屏和正式入口仍待隔离实机；不把 Linux 结果当成 Windows 或手机验收。不提前开启 R2。

## 2026-12-21 · 外部采集 R1：真实原生会话桥（独立验收候选）

- [原生会话验收与 Windows 点验说明](docs/13-外部采集R1原生会话验收.md)。隔离测试编译实际 Accounts/Vault 源码并创建两个合成成员；R1 预览、确认和回执通过原生解锁代次及两级无操作时钟重验，不依赖包中的成员字段，也不续期。
- 云端 Linux 首轮 RED 缺绑定时 6 项预期失败；加入会话桥后 6/6。包含既有原生模块的首轮回归 66 项通过，只过滤真实 OCR 引擎用例；复跑 65 项通过、既有 v15 超时用例一次报 `privateLocked`，同一未改主线用例单跑通过。新增 6 项两轮均通过。测试器临时副本仅替换无关 OCR 并挂入验收模块，跟日用版无关；SQLCipher 的错口令拒绝属预期。
- 尚未验 Windows/WebView2、系统锁屏/休眠和生产主动清除链路。日用版、p1、真实档案、迁移及同步不变。R2、手机和网络均未开启。

## 2026-12-21 · 外部采集 R1：合成档案离线确认与原生事务

- 基于 R0，完成[本机采集原型与复核说明](docs/12-外部采集R1离线验证.md)。仅合成样本、测试会话与临时 SQLCipher；严格解析、显式确认、历史与原回执同一事务。测试覆盖重放、跨成员、不续期、来源撤销和迟到结果。原工作区重置后按实际源码与用例恢复，本提交 SHA 与原本地候选不同。
- 20 项原生测试通过，1 项子进程辅助用例由主用例调用；命令 `cargo test --locked --offline --manifest-path p0/mobile-ingest-r1/Cargo.toml`；提交前、提交后未交付两个真实进程中断场景分别重开得到 0/0/0、1/1/1。前端基线 113/113 与构建为未改动 p1 的独立验证。
- 未改 p1、真实档案、日用版、网络或备份；未接手机、未开放任何入口。实际 Accounts/Vault 及 Windows 桌面生命周期另验，A1–A8 和 P5 排期不变。

## 2026-12-21 · 外部采集契约 R0（独立候选）
- 基于主线 `6782468`，新增[契约、验收证据与 R1 清单](docs/11-外部采集契约R0.md)。本轮仅冻结外部来源身份、批次与源修订、点值/睡眠区间/自然日步数的时间及单位语义，未接通设备、应用导入、网络、回写或档案持久化。
- 云端复跑 `python3 p0/verify_mobile_contract.py`：schema、7 个投影、21 个反例、6 组状态序列（24 次尝试）及重复 JSON 字段检查通过。仅用合成样本与内存预期，未运行 Rust/Windows 桌面或真实设备验收；p1、数据库、日用版未变。
- 云端工作区重置后，从原开发步骤恢复本改动；原本地提交 `623e34b` 不在此工作区，恢复提交不冒充旧提交。下一步为 R1 隔离离线入口验证。现有 A1–A8 验收结果及 F/P5 排期不变。

## 2026-12-20 · 体检参考区间与原文标记展示

- 体检报告核对列表逐行显示本次报告的参考区间、原文标记和「查看原报告」入口；核对表单沿用已有 `range`、`flag` 字段，可录入原文并用「原报告未提供」作人工确认。空值只显示「未记录」，不把未填写成已确认。未改数据库、未补历史数据、未引入标准值表，不自动判读，也不使用红绿健康判定。
- 体检趋势的读数详情显示当前读数的本次报告参考区间、原文标记及「查看原报告」链接，随读数和报告切换，不铺统一正常带；提示框同样带该读数两项。绘图区可聚焦，左右方向键切换读数、Enter 打开原报告，返回趋势后焦点回到同一读数。
- 前端 `npm test` 107/107、`npm run build` 通过并含 Vue 类型检查。`HEALTHDESK_SMOKE_MODE=reference-display node p1/smoke.cjs .p0/target/debug/healthdesk.exe` 通过：逐字形区间和标记、空值、未提供、单边区间、多读数键盘切换和返回原读数焦点；合成截图 p1/out/reference-display.png（历史路径：`p1/out/reference-display.png`，未在当前 Git 中保留）。`HEALTHDESK_SMOKE_MODE=v2` 回归通过。未改数据库结构。

## 2026-12-20 · 表头明确的报告参考区间提取

- 体检报告文本层与离线 OCR 候选从表头行识别可选的参考区间、原文标记列：仅同表头行存在唯一明确列时按该列原样带入，列缺失或重复时留空不猜，不跨列、跨行或从上次列、邻行借用。沿用既有 `range`、`flag` 字段和人工核对流程，未改数据库，未引入标准值表或自动判读。
- 新增合成样本覆盖「本次／上次并列」只用本次读数和本行参考字段，以及「不同医院同一指标区间不同」逐行保留；OCR 重复表头不会与原文标记串列。前端测试 113/113 通过。
- 验证：`node --experimental-strip-types --test tests/*.test.mjs` 113/113；`vue-tsc --noEmit` 与 `vite build` 通过（仍有大分块提示）。本轮未改界面，未重跑桌面 smoke。指南标准值库暂缓，未开始。

## 2026-12-20 · V2 本机安装

- 经用户授权，运行 p1/package.ps1 和 HealthDesk-P1-offline-x64.exe /S，安装至当前用户 Programs/HealthDesk-P1，创建桌面及开始菜单 HealthDesk V2 快捷方式。旧输出保存在 .p0/pre-v2-20261220。沿用项目调试构建。
- WebView2 判定 13 项、/VERIFYWEBVIEW2、6 个文件哈希比对和 HEALTHDESK_SMOKE_MODE=v2 的已安装程序隔离测试通过。未访问日用健康档案。缺少 WebView2 的断网首装仍待验证。

## 2026-12-20 · V2 桌面设计落地

- [设计与技术方案](docs/10-V2桌面设计与技术方案.md) 与 AGENTS.md 已同步。原型和正式活动概览的步数填充与轨道同宽。正式版统一登录、注册、选成员、锁屏、侧栏、趋势、人体、活动及功能页卡片。病程、就诊、用药增加时间线。运动和睡眠图表在窗口缩小时隔离旧 SVG 固有宽度。
- 人体采用本地可旋转虚线模型与尺寸标注。尺寸经原生会话按成员保存并随备份恢复，体重、心率与活动来自记录。旧版不识别新增尺寸表，含新尺寸的档案应使用新版备份和恢复。
- 原型 `node design/v2/check.cjs` 通过。p1/web 执行 `npm ci --ignore-scripts --no-audit --no-fund --prefer-offline`、`npm test`（105 项通过）、`npm run build`（通过，仍有大分块提示）。加载 .p0/p1-env.ps1 后执行 `cargo test --locked --offline --manifest-path p1/core/Cargo.toml`（57 项业务及 21 项提醒通过）和 `cargo build --locked --offline --manifest-path p1/core/Cargo.toml` 通过。
- Windows 调试版使用独立临时目录及合成档案，设置 HEALTHDESK_SMOKE_MODE 后运行 `node p1/smoke.cjs .p0/target/debug/healthdesk.exe`。v2、episode、encounter、medication、activity、sleep、routine、reduced-motion 通过。总览覆盖 1440×900 和 853×480、中英文、浅深色，检查七根步数柱宽度、尺寸保存回读及功能页导航。合成截图保存在本机 .p0/v2-review-UQAzlS（历史路径：`.p0/v2-review-UQAzlS/`，未在当前 Git 中保留）。
- 本轮未打包、部署或替换日用版。下一步单独验证 Windows 原生缩放、独立环境恢复和发布包。

## 品牌更新

### 2026-12-20 · 品牌标识与跨平台资产接入

- 保留既有私密空间开发改动，仅接入白底正红切面心、石墨深色图标及 Kaushan Script 字标。登录、锁定与工作台共用品牌组件并跟随既有主题；折叠侧栏只显示无底红心，保留可访问名称。
- 当前 Windows 应用及托盘继续共用默认多尺寸 ICO，安装器指定相同图标；深浅备选及 Android、Web/PWA 资产、母版和 OFL 已纳入项目。详见 [品牌资产](design/brand/README.md) 与 [AGENTS.md](AGENTS.md)。未启用独立网页版服务或发布移动端。
- 品牌定向回归 3/3、前端全量 98/98、前端构建和 git diff --check 通过；Edge 登录入口覆盖深浅色 × 中英文 × 1440×900/853×480 共 8 组，未登录、未访问健康档案。Windows 原生编译和隔离 NSIS 候选打包通过，WebView2 版本判定 13 项通过；直接从候选应用 EXE 与安装器 PE 提取并核对红心图标。没有运行安装器。未安装候选包，未更新日用版。

### 2026-12-20 · 品牌接入后的 UI 与通知图标修复

- 窗宽跨过 1200 px 时，侧栏默认状态随宽度更新；手动折叠或展开优先。959 px 以下独立展示导航，设置不再混入模块列表；页头保留无底红心，模块标注当前页，支持 Escape 和焦点回归。
- 日常与体检趋势共用提示框配色，PDF/打印仍保持原有白底。Windows 提醒横幅请求使用应用资源中的红心图标，资源失效回退系统信息图标；保留原免打扰、匿名文案、托盘和点击逻辑。
- 前端全量 101/101、构建、原生 49+21 项及 git diff --check 通过；Edge 合成空档案在浅深色 × 中英文验证 1440↔1100 px、853 px 精简导航、手动状态与键盘焦点。Windows 编译产物含应用图标资源，原生测试覆盖图标选用与回退；实际系统横幅外观尚未点验。未部署。

### 2026-12-20 · 紧凑窗口菜单与设置弹层
- 菜单与设置复用短窗内滚布局，居中且限制在视口内；从菜单进设置时把键盘焦点移到语言选项，Esc 返回原菜单按钮。品牌图、健康逻辑及日用版不变。
- 前端 npm test 102/102、npm run build 通过（保留既有体积警告）。用合成空档案在 Edge 验证 700×400、853×480、1440×900 × 浅深色 × 中英文共 12 组；不是 Windows 原生 DPI 或系统横幅验收。

### 2026-12-20 · 工作台弹窗键盘与窄窗回归
- 导航、设置和备份共用 P2Dialog：弹层居中且内容内滚，补齐读屏标题及模态语义；Tab/Shift+Tab 不跳到背后，设置和备份分别聚焦语言选项及首个口令框，Esc 回到原入口。未改备份业务或日用版。
- npm test 102/102、npm run build 通过；合成档案 Edge 复测 700×400、853×480、1440×900 × 浅深色 × 中英文 12 组，包括主题切换与键盘来回操作。本轮未跑原生 DPI 或实际备份写入。

### 2026-12-20 · 缩窗和通知设置的键盘焦点
- 设置或备份弹窗关闭时优先还原入口；缩窗隐藏入口后回退到可见的导航按钮。从通知中心打开设置直接聚焦常驻的提醒设置标题，不等待读取，也不在读取完成后抢焦点。
- npm test 104/104 与 npm run build 通过；Edge 合成空档案覆盖浅深色 × 中英文，复验 1440→700 缩放、关闭方式和 500ms 慢加载。日用版未更新。
- 快速录入的 Tab 焦点问题已在下节修复；其他仍直接使用 Drawer / Dialog 的入口尚未逐一实测。

### 2026-12-20 · 快速录入抽屉键盘修复
- 补齐抽屉读屏标题和模态语义，与弹窗共用 Tab 焦点循环。展开后聚焦指标，Esc／取消／保存关闭后归还原按钮；不改录入规则。
- 前端 105/105、构建通过；Edge 合成档案覆盖 700×400、853×480、1440×900 × 浅深色 × 中英文 12 组，验证选日期和模拟保存。另抽查导航、设置与备份无焦点回退；未操作真实档案，未更新日用版。

### 2026-12-20 · 复查抽屉与弹窗开场焦点
- 复查计划列表与新增抽屉打开后交接键盘焦点、补读屏名称；Tab/Shift+Tab 留在抽屉，关闭后还原入口，跳到关联记录时不抢新页面焦点。自定义指标等工作台弹窗复用 P2Dialog。
- P2Dialog 在渲染完成时初始化读屏语义与焦点，动画开始阶段拦住会跳到背景的 Tab；睡眠与运动新增弹窗不再等动画结束才接收键盘。只改 UI，不改录入与数据规则。
- 前端 105/105、隔离构建与 `node p1/web/tests/modal-keyboard.browser.cjs` 通过：合成档案下 3 种尺寸 × 深浅色 × 中英文 12 组，验证打开后立即按 Tab、反向循环、Esc 及焦点归还。抽查复查日期选择和快速录入模拟保存。未验 Windows 原生 DPI，未操作真实档案，未更新日用版。

## 后续工程路线图

2026-12-20 更新。**P3-1 私密空间正在开发**，已在隔离版跑通静态 PNG 原件、同模块双向关联和合成恢复；v15 原生隔离层已补齐双模块独立空间、锁定引用清单、重复操作保护和一次性授权导出，并通过 7 项合成测试；受限 v15 Tauri 命令与隔离桌面 `private-v15` 复验已接通（含 A3-08、A3-09 撤权中断）。A1–A8 均未整体验收，A1–A3 仍未整体通过。下一项按 [A1–A3 执行进度](docs/09-A1-A3合成验收用例.md#8-执行进度2026-12-20)补未覆盖用例和压测观察值，再出数据字典、权限矩阵、会话状态机和 A1–A8 验收表四份定稿材料，不先铺新模块。下文按建议实施顺序列出后续工程，历史记录中的“下一步”仅反映当时进度。编号对应[验收矩阵的 33 项需求](docs/03-实施与验收矩阵.md#需求追踪)，范围依据[产品与交互](docs/01-产品与交互设计.md)和[架构与数据规则](docs/02-技术架构与数据规则.md)。未勾选表示尚未整体验收，部分能力已有实现。可选扩展不阻塞离线桌面版，不预设发布日期。

### 近期执行顺序

[详细工程路线与验收脚本](docs/08-后续工程与交付路线.md)按依赖拆成六条线路。A 为当前主线，B、C 为后续产品功能，D 穿插本地质量和桌面验收。E、F 分别规划可选联网和多端能力。下列任务与详细路线共用编号，完成后在此勾选；[A1–A3 合成验收用例](docs/09-A1-A3合成验收用例.md)已作为执行与覆盖记录基准。

- [ ] **A1 原件模型与样本**　先准备两名成员、两个模块、同名异内容及异名同内容的合成原件。明确归属、重复、换件、历史引用和作废恢复规则。
- [ ] **A2 原生加密存取**　用一个合成原件跑通确认保存、授权读取、重锁拒绝、锁定备份与新成员恢复。验证摘要与字节一致，测量内存和备份开销。
- [ ] **A3 模块授权**　A1 后可与 A2 并行。替换验证版固定模块标识，验证两个模块分别启用、授权与撤销，操作用途不可互换。
- [ ] **A4 原件预览**　A2、A3 后接入隔离桌面。验证取消、损坏、超限、重锁和迟到预览清除。
- [ ] **A5 双向关联**　可与 A4 并行。按两端权限展示，验证历史定位、撤权隐藏和作废恢复。
- [ ] **A6 恢复联测**　跨账号核对原件、历史、关联与默认锁定状态，注入缺件、损坏、空间不足和三处进程中断。
- [ ] **A7 单独授权导出**　逐项授权、预览与二次确认，重锁、修订、切换成员后旧许可失效。用 A6 恢复副本复验。
- [ ] **A8 实机与开放评审**　核对物理锁屏、休眠、实际超时、原生缩放、迁移和恢复材料。按结果决定常规版开放范围。

**第一轮交付范围**　[A1–A3 合成验收用例](docs/09-A1-A3合成验收用例.md)已有评审稿，并已记录 v15 原生层首轮覆盖及受限 Tauri 命令、隔离桌面首轮复验；待补未覆盖项后，再出数据字典、权限矩阵、会话状态机和 A1–A8 验收表四份定稿材料；不先铺新模块。继续使用合成资料和隔离档案。既有 PDF 专项与重新打包继续暂缓。

### 已确认的执行决议 · 2026-12-20

- **样板与业务顺序**：生活安全卡先跑通闭环；家庭药箱是首个正式业务模块，其余模块不先铺开。A8 前只保留隔离测试入口，P4/P5 后排。
- **授权**：只读固定 5 分钟，不自动续期；写入和导出单独确认。导出许可一次性，发放时校验一次，最终发布文件前再校验所选记录版本、成员和授权状态。撤权后不仅拒绝新请求，正在进行的预览或导出也不能交付结果。
- **存储**：先用成员 SQLCipher 库内独立密文对象；PNG 单件 1 MiB、2048×2048 像素、每空间 128 件、16 MiB 上限保持。10 秒和内存数字只作压测目标，不是硬门槛。JPEG 在药箱上线前补，不阻塞底座。
- **删除与发布**：首版只作废、恢复，不承诺彻底删除，界面文案要说清楚。
- **恢复验收分开记**：锁定恢复 L 只验证备份完整性、对象清单和引用，不能声称已验证每个原件的明文；用独立凭据重新解锁后，再逐件比对原始字节和历史关联（U）。L 与 U 分别记录，只有两者都通过，A2 恢复用例才整体通过。

### 当前基线

- [x] P1 已接通本机账号与成员、日常测量、报告核对、趋势、日历、复查、修订、就诊摘要、范围导出和加密备份恢复。发布验收仍有余项。
- [x] P2 已接通日常与病程主流程、三类提醒、TCX 和多来源睡眠 CSV 的预览、人工确认、主记录选择与撤销。[七天跨模块回归](docs/07-P2七天跨模块回归.md)、[三处进程中断及档案隔离](p1/core/src/recovery_tests.rs)、[WebView2 合成备注检查](p1/smoke.cjs)已通过。普通成员隔离不代表已具备成员内私密空间。
- [x] 用户已确认 Windows 托盘与横幅点击、物理锁屏、休眠唤醒、时区与调钟、无 WebView2 的干净环境断网首装、便携恢复和真实 TCX／睡眠 CSV 核对通过。详见下方 2026-12-20 人工验收记录。后续发布候选包单独留证。

### P3 专项与生活

先完成 P3-1；已确认生活安全卡先跑通闭环、家庭药箱为首个正式业务模块，其余专项顺序见定稿。生活模板和人体图可提前设计，正式接入按 P3-6、P3-7 推进。

**P3-1 私密空间（19、20、23）**

- [x] **第一步（原生合成记录验证）**　在全新临时目录建立两个成员，为其中一人创建一条合成私密记录。明确独立凭据、遗失恢复和旧档案迁移规则。由原生层按成员、模块和用途校验授权，独立封装密钥。普通登录、错误凭据和另一成员均无法读取，单独解锁后才能回查。
- [x] **会话失效（隔离桌面）**　通过主动重锁、模拟超时与锁屏事件、失焦、切换成员、退出和重启检查。原生测试覆盖旧授权和未完成的导出许可，桌面测试覆盖清除视图及迟到响应。
- [ ] **会话失效（实机）**　在私密内容及密钥核对页分别实测 Windows 物理锁屏、休眠恢复和实际等待超时。
- [x] **单条合成记录隔离和恢复**　普通总览、历史、通知、日历和就诊摘要对照通过。原成员及恢复副本的普通 JSON／CSV 不含私密标记，恢复后独立解锁通过。
- [x] **多记录和修订历史（隔离验证）**　同一成员多条合成私密记录可分别新增、修订、作废、恢复并回查原因。原生验证旧版迁移、跨模块拒绝和冲突保护，桌面验证多版本随加密备份恢复。
- [ ] **防止间接泄露**　私密模块默认关闭。关闭时总览、日历、搜索建议、筛选、计数、最近项目、双向关联、缩略图、通知与恢复预览均不透露名称或记录。日历标记另行授权。检查日志、浏览器存储、临时文件与普通导出。
- [ ] **备份与恢复**　加密备份包含私密原件、历史和恢复材料，外层清单不暴露内容。恢复到新成员后仍锁定，不继承授权或联网设置。重新授权后逐项核对记录、修订和关联。错密钥、损坏、中断均保留原档。可读导出默认排除私密内容，单独授权后再确认范围。

**P3-2 至 P3-7 功能交付**

实施顺序：生活安全卡先跑闭环，家庭药箱是首个正式业务模块；下表按原需求编号列范围，不代表开工顺序。

| 顺序 | 工程与需求编号 | 首次交付和验收条件 |
|---|---|---|
| P3-2 | 女性健康 · 11 | 经期、周期、症状、用药与摘要关联。验证单日、持续中、跨月跨年和漏记，结束日计入，周期分母可回查。备孕、孕期、产后及围绝经期另行评估。 |
| P3-3 | 性健康 · 10、26 | 中性事件记录、匿名标签、保护与同意、不适、检测、复查及预防用药关联。未检测、待出、不明、阴性分列。关闭后无名称、条数和关联入口。 |
| P3-4 | 家庭药箱 · 25 | 药品与保健品归属、批次、开封、到期、存放、出入库、盘点更正和过期处理。同药两批独立核算，记录实际用药时不自动扣库存。 |
| P3-5 | 生活安全卡 · 30 | 联系人、过敏信息引用和急救备注。区分不良反应与确认的过敏信息。解锁后主动打开，锁屏、搜索、AI 和普通导出不可见，单独授权后可导出。 |
| P3-6a | 生活指标 · 28 | 按需启用数量、时长、状态、事件模板，支持手填和文件核对。用饮水、久坐、情绪和旅行等样例验证真实零、未知与缺测的区别。 |
| P3-6b | 口腔 · 31 | 清洁时刻、工具开封与更换、症状、洁牙、就诊、复查可回查。关联药箱时同时检查两端权限。 |
| P3-6c | 饮食 · 32 | 餐次、时间、标签、可选份量、来源、备注和模板。验证跨午夜、份量缺省和手动关联，只展示上下文，不推断因果。 |
| P3-7 | 人体总览 · 27 | 将已审阅的双总览交互接入正式档案。部位点选和键盘操作均可回查来源、编辑关联、隐藏及恢复。无风险着色，关联失权后立即隐藏。 |

**每项交付时验收**　同步完成权限、日历归属、来源回查、修订与审计、删除恢复、导出筛选、旧库迁移和完整备份恢复。用普通记录与私密记录互相引用验证两端权限。每个模块通过隔离和恢复检查后再标记完成。

### P0–P2 遗留工程与桌面发布

这些工作可随 P3 分批处理。重新打包与既有 PDF 专项复测继续暂缓，恢复安排后再执行。未验证的版式和设备明确标注支持范围。

- [ ] **本地安全与恢复（01、19、20、23）**　补齐本机密钥分层、口令变更、恢复材料和旧版本迁移。检查注册或建库失败的临时文件、长时间自动锁定、OCR／PDF 缓存、崩溃转储和导出暂存。评估旧版 WebView2 缓存处理方案，不自动清理日用资料。
- [ ] **日常记录与导入（06、13–16）**　核对同组多次、测量场景和单位可比性。补齐 CSV／XLSX 批次撤销、后续修订冲突预览、合并与拆分回退，验证同值独立读数不被误删。按样本评估映射模板、混合指标和单位换算。
- [ ] **运动、睡眠与作息（07、08、13、15）**　补旅行计划时区、跨时区录入、夏令时缺失和重复时刻。按设备样本选择 FIT、GPX 适配顺序。沿用预览、人工确认、重复核对和撤销，确认前不统计。日步数与运动步数不叠加，轨迹默认隐藏并独立授权。
- [ ] **报告与 OCR（05、14–17）**　获授权后用多院脱敏样本覆盖文本、扫描、混合页、跨页表、旋转、多行、比较符和往年列。统计字段正确数、漏行、错列、人工改动和耗时。验证原页定位、趋势分组回退、复查关联与整批回滚。低置信或不支持的版式保留人工核对，未确认不得入库统计。
- [ ] **桌面体验（03、04、12、27）**　修复跨 1200 px 侧栏状态和自选卡缓存 4–6 张限制。复测首用、空范围、缺测、失败恢复、六卡、键盘焦点和减少动效。按[UI 规范](docs/04-UI视觉与交互规范.md)覆盖中英文、浅深色、1440×900、1280×720、853×480，另记 Windows 原生 100%／125%／150% 缩放结果。
- [ ] **跨模块回归（02、09、12、16、17、21）**　沿用七天样例扩展病程、症状、就诊、医嘱、实际用药、反应、复查及新增模块。核对跨日、主记录变化、删除恢复后的趋势、日历、摘要与提醒。验证提醒默认关闭、总开关、锁屏文案和点击不改记录。
- [ ] **发布候选版（01、02、22）**　评估前端大包与 Lucide 弃用提示。核对 OCR 模型、DirectML、WebView2 离线依赖与分发许可。在发布构建和安装包上测断网安装、启动、OCR 耗时、升级迁移、备份恢复及回退。按构建版本记录证据、已知限制与阻断项，验收前不替换日用版。

### P4 可选联网与解释

先完成 P4-1。天气与 AI 可独立启停，AI 先本地再云端。离线核心不依赖这些扩展。

- [ ] **P4-1 授权与发送清单（02、19、24）**　默认关闭，逐项展示用途、接收方、地址、字段、原文和授权范围。以合成数据验证关闭时无探测、未授权无请求、撤销后停止发送，日志不含正文和密钥。
- [ ] **P4-2 天气（29）**　优先手选城市，粗略定位可撤销。标明预报发布时间、对应日期及缓存过期状态。降雨、温差与穿衣参考分开控制，空气质量等按来源扩展。天气不改写健康记录。
- [ ] **P4-3 本地 AI（18、19）**　仅处理用户选定的单份报告或可比历年指标。程序计算差值与缺测，模型只引用选中证据。验证离线运行、引用可点回、错误引用和报告内指令被拦截。无法核实时回退到事实表，不写回原记录。
- [ ] **P4-4 云端自带密钥 BYOK（18、19、24）**　逐次预览厂商、模型和实际发送内容，默认排除原件、私密及生活细节。密钥由系统保护，不回显、不入日志、导出、同步或备份。先用测试密钥与模拟服务验收，再单列获授权的真实模型测试。

### P5 多端、同步与设备

- [ ] **P5-1 双桌面模拟（14–16、19、33）**　先验证按成员、模块、日期和类型限权配对。客户端加密，服务端仅保存密文及必要索引。评审设备身份、密钥分发与轮换、元数据范围及跨权限引用。
- [ ] **P5-2 同步与冲突（14、16、33）**　实现本地事务入队、幂等重放、增量拉取与确认。模拟断网、丢回包、并发编辑、删除碰撞和合并拆分冲突。预览两端版本及统计影响，人工确认并可回滚，禁止静默覆盖。
- [ ] **P5-3 云账户与独立云备份（19、20、23、33）**　云备份和同步分开开关，保留独立离线备份。验收会话管理、解绑撤权、过期设备重连、换机恢复、导出后注销、服务端密文清理及本地保留选择。说明已复制离线内容的撤回限制。
- [ ] **P5-4 真实手机（21、33）**　先验证平台权限、后台限制、通知和配对，再确定移动框架。首版只读、轻记录、手动同步。真机双端复测离线编辑、冲突、恢复、解绑和撤权。
- [ ] **P5-5 官方设备数据源（07、13、33）**　按实际设备和授权样本逐个适配。验证授权范围、来源和算法版本、增量重传、重复核对、主记录切换和撤权。逐设备记录兼容性，文件导入与官方接口分别验收。

### 工程交接与验收记录

- 每轮在本文件更新对应条目、日期、完成范围、验证命令与结果、证据路径、剩余问题及下一项。原型、单元测试、隔离桌面实测、用户人工验收和正式发布分开记录。
- 代码变更按 [协作指南](AGENTS.md)执行前端 `npm ci`、`npm test`、`npm run build`，再执行原生 `cargo test --locked --manifest-path p1/core/Cargo.toml` 和 `cargo build --locked --manifest-path p1/core/Cargo.toml`，按影响范围补桌面场景。使用全新临时目录与合成数据，真实资料须另获授权。
- 全阶段保持核心离线可用，保留原始精度、单位、日期、场景与来源。禁止诊断、风险或综合健康评分、剂量计算和用药推荐。出现未确认数据进入统计、跨成员泄露、恢复覆盖原档或未授权外发时，阻断对应功能发布。
- 2026-12-20 本轮仅整理规划。按矩阵 01–33 核对覆盖范围，检查本地文档链接及 `git diff --check -- PROGRESS.md`。未改动应用逻辑，未重跑应用测试。

## 2026-12-20 · P3-1 v15 受限桌面接入与 A3-08/A3-09 隔离复验

- **受限 Tauri 命令与 v15 隔离界面**　[private_preview.rs](p1/core/src/private_preview.rs) 增加 `private15_status/authorize/view/original/prepare_write/confirm_write/prepare_export/confirm_export/revoke/disable/enable` 与仅调试构建启用的测试屏障；[PrivateSpaceV15.vue](p1/web/src/PrivateSpaceV15.vue) 由 `preview_v15_enabled` 控制，仅在 `HEALTHDESK_SMOKE_MODE=private-v15` 的隔离调试入口显示。两模块各自口令/恢复码授权、独立撤销、添加记录、附加 PNG 原件、预览、一次性导出、停用和重新授权；预览使用 data URL（CSP 禁 `blob:`）。常规版仍走旧单模块路径，未开放。
- **A3-08、A3-09 隔离桌面复验**　`private-v15` smoke 用 3 秒屏障停在 phase 1 后撤权：迟到预览不交付、无图片无预览框，迟到导出无成功提示、导出 JSON 数和 `.part` 数不变，界面显示“导出未完成：授权已失效，未交付文件。”；`hd-session-lock` 中断预览后锁屏无敏感内容，重开输入口令后两模块均为“未授权”，再分别用口令和恢复码解锁成功。还覆盖恢复码确认错误/正确、两模块独立、第二条记录、PNG 原始字节比对、导出字节一致、四组逻辑视口（1440×900/853×480 × 中英文浅深）、第二成员无入口及 175 个隔离文件扫描。
- **验证**　前端 `npm test` 105/105、`npm run build` 通过（保留 Vite 大分块提示）；原生 `cargo test --locked --manifest-path p1/core/Cargo.toml` 56 + 21 通过，`cargo build --locked --manifest-path p1/core/Cargo.toml` 通过；`HEALTHDESK_SMOKE_MODE=private-v15 node p1/smoke.cjs p1/out/private-v15-preview/healthdesk.exe` 通过。截图见 zh-light-1440x900（历史路径：`p1/out/private-v15-zh-light-1440x900.png`，未在当前 Git 中保留）、zh-dark-853x480（历史路径：`p1/out/private-v15-zh-dark-853x480.png`，未在当前 Git 中保留）、en-light-853x480（历史路径：`p1/out/private-v15-en-light-853x480.png`，未在当前 Git 中保留）、en-dark-1440x900（历史路径：`p1/out/private-v15-en-dark-1440x900.png`，未在当前 Git 中保留）；日志为 `p1/out/pv-smoke.out`、`p1/out/cargo-test.log`。
- **边界与下一项**　A1–A3 仍未整体通过：未做 v15 `SQLITE_FULL`、错误备份/截断专项、全目录 WAL/日志扫描、A1-03 精确样本、A1-07 旧档迁移、A3-11 三态基线及 A2-M01 分项压测；本次逻辑视口不等于 Windows 原生 DPI，也未做物理锁屏、休眠和实际 5 分钟等待。下一项按[执行进度](docs/09-A1-A3合成验收用例.md#8-执行进度2026-12-20)补这些缺口，再出四份定稿材料。

## 2026-12-20 · P3-1 v15 多模块原生隔离与 A1–A3 首轮覆盖

- **A1、A2、A3 原生合成层部分覆盖**　[多模块存取与授权](p1/core/src/private_space/access.rs)和[锁定清单与校验](p1/core/src/private_space.rs)新增 v15 隔离格式：安全卡与药箱各自独立盐、口令/恢复封装、数据密钥、历史、密文对象、引用清单、停用状态和操作记录；旧 v12–v14 不自动迁移，桌面仍用原单模块路径。见 [7 个 v15 合成测试](p1/core/src/v15_tests.rs)与[逐项执行进度](docs/09-A1-A3合成验收用例.md#8-执行进度2026-12-20)。
- **授权、幂等与容量**　只读授权按模块固定 5 分钟且不续期；写入和导出分别申请后在 120 秒内单独确认，导出许可一次性并绑定记录戳和清单。同一模块操作 ID 同请求重放返回首次结果，异请求返回 `operationConflict`；同记录当前附件按原始摘要拒绝重复。验证 1 MiB、2048 像素、128 件、16 MiB 密文的上下边界，拒绝后快照不变，解除不释放配额。
- **锁定引用与撤权中断**　锁定状态可无凭据核对每模块校验和、对象/引用集合、摘要与停用状态，拒绝缺 ref、对象缺失/篡改、未知模块和未来版本；恢复成员默认锁定，独立解锁后逐件比对字节、历史和归属（L、U 分开记录）。导出写入 `.part`，首条后撤权或发布前过期、重锁、切换成员屏障、停用均删除临时文件且不发布，重新认证后同操作可重试；新增界面取消反馈、真实桌面切换与预览迟到仍待接入验证。
- **验证**　原生 `cargo test --locked --offline --manifest-path p1/core/Cargo.toml` 56 + 21 通过（含 7 个 v15 测试），`cargo build --locked --offline --manifest-path p1/core/Cargo.toml` 通过；前端未改，未重跑前端测试或桌面脚本。未接 Tauri 命令/界面，未做 v15 `SQLITE_FULL`、A2-M01 分项压测、A3-08 迟到预览和 A3-11 三态基线；A1–A3 均不勾选整体通过。
- **下一项**　先接受限 Tauri 命令与隔离桌面并补 A3-08/A3-09 复验，再补 v15 存储失败、错误备份、完整明文扫描、A1-03/A1-07 和 A3-11 缺口；结果齐后再出四份定稿材料，不先铺新模块，未操作真实健康资料。

## 2026-12-20 · P3-1 私密原件、关联与恢复首轮隔离验证

- **A1、A2 部分覆盖**　[原件存取](p1/core/src/private_space/files.rs)和[历史](p1/core/src/private_space/history.rs)接通成员库 v14。仅静态 PNG，单件 1 MiB、2048×2048，每空间 128 件、16 MiB 密文，计入历史件。首次添加或关联才升级。拒绝路径、空件、截断、超长和同记录当前附件改名重传，同名异内容独立保存。解除保留历史，作废期间拒读。一次性库限制页数触发写入失败后状态不变，解除限制可重试。见[原生合成测试](p1/core/src/private_tests.rs)。
- **A4、A5 部分覆盖**　[隔离界面](p1/web/src/PrivateSpace.vue)逐次核验凭据后预览。私密记录可关联同模块记录或本成员有效日常测量，反向查询只在私密视图提供。作废隐藏、恢复重现，普通快照和导出不增加关联提示。当前只开放隔离调试样板，未上线正式模块。
- **A2-09-L 锁定恢复部分覆盖**　核对版本、空间校验和、对象 ID 和密文摘要，缺件或密文被改写时拒绝发布。恢复到新成员后仍锁定，备份口令不能打开私密内容。锁定时尚不能独立核对历史内逐条引用，L 不勾选。
- **A2-09-U 合成样本比对通过**　用独立凭据解锁后，核对两件同名异内容 PNG 的原始字节、摘要、完整历史、归属与关联。未据此判定 A2 整体验收通过。
- **A6 部分覆盖**　[跨账号和中断测试](p1/core/src/recovery_tests.rs)在全新目录恢复并回查合成原件，覆盖写入中、校验后、登记后三处进程退出。尚未注入恢复时磁盘空间不足。
- **性能观察**　调试版单次跨账号测试中，合成 PNG 140218 字节，添加和关联 113 ms，备份 237568 字节、475 ms，恢复 763 ms，整个测试进程工作集峰值约 29.9 MiB。尚未测满容量或增量内存，不能代替 A2-M01。
- **自动化**　前端 `npm ci --ignore-scripts --no-audit --no-fund --prefer-offline`、`npm test` 105/105、`npm run build` 通过，保留 Vite 大分块提示。根目录 `cargo test --locked --offline --manifest-path p1/core/Cargo.toml` 49 + 21 通过，强化双件比对后再跑 `--lib` 49/49，`cargo build --locked --offline --manifest-path p1/core/Cargo.toml` 通过。
- **隔离桌面**　分别设置 `HEALTHDESK_SMOKE_MODE` 为 `private-space`、`privacy`、`p2-week` 运行 `node p1/smoke.cjs p1/out/ps-preview/healthdesk.exe`，三组通过。[桌面脚本](p1/smoke.cjs)覆盖取消、确认、预览、双向查询、重锁、恢复、普通 JSON/CSV 隔离及 1440×900、853×480 逻辑视口中英文与深浅色共 8 组。两轮隔离目录扫描分别检查 203、172 个文件，未命中所测明文标记。P2 双成员和恢复副本、16 次日历往返通过。未覆盖 Windows 原生缩放、真实锁屏休眠及完整 5 分钟等待。
- **下一项**　先对照[评审稿](docs/09-A1-A3合成验收用例.md)补齐双模块归属、操作 ID 重放、配额边界、锁定引用清单。A3 分模块启停、固定时钟和交付前撤权中断待验，A5 固定历史版本与 A7 单独授权导出待做。未操作真实健康资料，未发布、安装或替换日用版。

## 2026-12-20 · 规划决议与 A1–A3 合成验收用例

- 用户确认五项决议：生活安全卡先跑闭环、家庭药箱为首个正式业务模块；只读固定 5 分钟不续期，写入和导出单独确认，一次性导出许可发放时校验一次、最终发布前再校验成员/所选记录版本/授权状态，撤权后正在进行的预览或导出不得交付结果；先用库内独立密文对象，PNG 上限不动，10 秒和内存数字只作压测目标，JPEG 在药箱上线前补；首版只作废恢复、不承诺彻底删除且界面说明；A8 前只保留隔离测试入口，P4/P5 后排。
- 恢复验收拆成两个独立通过条件：**L 锁定恢复**只验证备份完整性、对象清单和引用，不得声称原件明文已验证；**U 独立解锁后比对**才逐件核对原始字节和历史关联。L 与 U 分别记录，只有两者都通过，A2 恢复用例才整体通过。
- 新增 [A1–A3 合成验收用例](docs/09-A1-A3合成验收用例.md)，覆盖 A1 模型、A2 原生存取与锁定/解锁恢复、A3 模块授权与撤权中断；同步更新[详细路线](docs/08-后续工程与交付路线.md)的执行决议、B 线顺序、A2/A3/A6/A7 完成判据和存储取舍。用例尚未执行，不是通过报告。
- 本轮只改规划文档，未改代码、未跑应用测试；运行 Markdown 本地链接检查、尾随空白检查及 `git diff --check -- PROGRESS.md`，全部通过（两份新路线文档尚未纳入 Git 跟踪）。

## 2026-12-20 · 后续工程路线细化

- 补充[工程依赖、并行顺序、交付判据和原件验收脚本](docs/08-后续工程与交付路线.md)，保留已验收结论与原有阶段编号。当前仅规划，A1–A8 尚未验收。
- 按验收矩阵核对 01–33 及 P3–P5，使用 Python 检查 Markdown 本地文件、锚点、任务编号与依赖，运行 `git diff --check`。本轮只改文档，未重跑应用测试。原件存储方案与容量待 A2 实测，未确定常规版开放时间。

## 2026-12-20 · P3-1 私密多记录、修订历史与旧档迁移

- [原生历史](p1/core/src/private_space/history.rs)与[隔离界面](p1/web/src/PrivateSpace.vue)支持独立记录标识、新增、修订、作废、恢复，保留每次变更的内容、原因与原生时间。写入重新验证私密凭据，旧版本冲突、重复作废、直接修改已作废记录或无原因变更均不提交。
- [迁移测试](p1/core/src/private_tests.rs)使用合成 v12 单条档案。查看、备份、错误凭据和无效变更保持 v12。首次成功变更原子升级至 v13，原文和标识不变，旧记录不补造时间。升级前后两份备份分别恢复，核对完整历史。旧应用无法读取 v13，界面在保存前提示先备份。迁移由原生测试覆盖，旧档升级提示尚未单独做桌面实测。
- Windows x64 执行 `npm ci --ignore-scripts --no-audit --no-fund --prefer-offline`、`npm test`（95 项）、`npm run build`、`cargo test --locked --offline --manifest-path p1/core/Cargo.toml`（48+20 项）和 `cargo build --locked --offline --manifest-path p1/core/Cargo.toml` 通过。仍有大包和 Lucide 弃用提示。
- [桌面验证](p1/smoke.cjs)分别设置 `HEALTHDESK_SMOKE_MODE` 为 `private-space`、`privacy` 和 `p2-week`，执行 `node p1/smoke.cjs p1/out/ps-preview/healthdesk.exe` 通过。私密场景覆盖两条记录、第二条的四个版本、错误凭据拒绝、重启、恢复副本两种解锁方式、普通 JSON／CSV 隔离和 8 组逻辑布局。首次通过时扫描 208 个隔离文件，未检出合成正文、旧版内容、变更原因或凭据的明文标记。
- 仅隔离调试模式开放。验证版整组历史按 16 KiB 填充，序列化上限 4 MiB，尚未做大规模性能验收。未接触真实资料或替换日用版。下一项先用合成原件验证加密保存、双向关联权限、重锁后清除与备份恢复，再接独立授权导出。物理锁屏、实际超时及原生缩放仍待验收。

## 2026-12-20 · P3-1 私密记录间接泄露与加密恢复联测

- [恢复中断测试](p1/core/src/recovery_tests.rs)复现已登记的暂存副本虽通过数据库完整性检查，但私密记录已损坏，重启时仍会进入成员列表。修复前损坏场景显示 2 名成员，预期仅原成员 1 名。[暂存恢复](p1/core/src/staging.rs)现在发布前检查私密密文结构及校验和，损坏时保留暂存文件，原成员可用，修复副本后可重试。此检查用于识别意外损坏，内容认证仍在独立解锁时执行。
- 原生测试覆盖含私密记录的写入中、核对后、登记后三处进程中断，原库和备份字节不变。另在新临时目录用不同账号恢复便携备份，旧会话与旧授权失效，备份口令不能解锁私密记录，独立恢复密钥可回读。私密记录创建和解锁不改变普通导出快照摘要。
- [隔离桌面脚本](p1/smoke.cjs)使用同一条普通血压记录对照私密记录创建前后及恢复副本的总览、历史、通知筛选、日历事件和就诊摘要。原成员与副本分别实际导出 JSON、CSV，均只有 1 条普通读数，包含主动勾选的普通备注，未检出私密标记。恢复列表只显示随机文件名，错误备份口令被拒绝。新成员默认锁定，原私密口令和恢复密钥分别可读回相同内容。
- `HEALTHDESK_SMOKE_MODE=private-space` 和 `p2-week` 分别运行 `node p1/smoke.cjs p1/out/ps-preview/healthdesk.exe` 通过。私密用例包含 8 组逻辑布局，未观察到外部页面请求或控制台命中。检查浏览器存储及退出后的 208 个隔离文件，未检出私密测试记录、私密口令或恢复密钥的 UTF-8／UTF-16LE 明文。仅覆盖所测路径，未访问日用资料。
- Windows x64 前端 `npm ci --ignore-scripts --no-audit --no-fund --prefer-offline`、`npm test`（95 项）、`npm run build` 通过，仍有 Lucide 弃用与大包提示。原生 `cargo test --locked --offline --manifest-path p1/core/Cargo.toml`（47+20 项）、`cargo build --locked --offline --manifest-path p1/core/Cargo.toml` 通过。未修改日用版。
- 范围仍为单条不可修改的合成私密记录。后续优先补多记录、修订历史和迁移恢复，再验证私密原件、双向引用、搜索与缩略图隔离及单独授权导出。私密页 Windows 物理锁屏、实际超时和原生缩放仍待专项验收。

## 2026-12-20 · P3-1 私密空间隔离桌面与重锁

- [设置入口](p1/web/src/Desk.vue)及[私密对话框](p1/web/src/PrivateSpace.vue)仅在隔离验证模式启用。[原生命令](p1/core/src/private_preview.rs)同时检查调试构建、临时测试标识及指定模式。普通启动不提供入口。仅使用一条不可修改的合成测试记录，未更换日用版。
- 创建先暂存密文，隐藏恢复密钥后要求完整回填，核对成功才写入。修正无填充 Base64 密钥解码的缓冲区长度，保留 32 字节结果校验。支持私密口令或恢复密钥查看，原生读取后随即撤销授权。主动锁定、失焦、页面隐藏、关闭、切档案和查看满 5 分钟清除视图。已接入 Windows 会话锁定通知。
- Windows x64 前端 `npm ci --ignore-scripts --no-audit --no-fund --prefer-offline`、`npm test`（95 项）、`npm run build` 通过。原生 `cargo test --locked --offline --manifest-path p1/core/Cargo.toml`（47+20 项）、`cargo build --locked --offline --manifest-path p1/core/Cargo.toml` 通过。[创建验证](p1/core/src/private_tests.rs)覆盖错密钥、取消和重开后不能沿用未确认草稿，原档保持 v11。
- [桌面脚本](p1/smoke.cjs)分别设置 `HEALTHDESK_SMOKE_MODE` 为 `private-space`、`privacy`、`p2-week`，执行 `node p1/smoke.cjs p1/out/ps-preview/healthdesk.exe` 均通过。私密用例覆盖重启、错误口令、两种解锁、键盘、失焦、迟到响应、模拟超时与锁屏事件、第二成员及 1440×900／853×480 中英文浅深色共 8 组逻辑布局。退出后检查 195 个隔离文件，未检出合成记录、口令和恢复密钥的 UTF-8／UTF-16LE 明文。
- 仅模拟页面时钟和锁屏事件，未验证本模块的物理锁屏、休眠、实际等待 5 分钟或 Windows 原生缩放。下一项检查普通页面与导出中的间接泄露，并在桌面将含私密记录的加密备份恢复为新成员，验证授权不迁移、独立解锁后内容一致。

## 2026-12-20 · P3-1 私密空间首轮原生验证

- [原生模块](p1/core/src/private_space.rs)和[档案复制](p1/core/src/lib.rs)支持一条不可变的私密合成记录。主动创建才从 v11 升到 v12，旧应用不能打开 v12。口令与独立恢复密钥分别封装数据密钥，二者都遗失则无法恢复。具体约束见[架构文档](docs/02-技术架构与数据规则.md#p3-1-原生验证边界2026-12-20)。
- [新增两项原生测试](p1/core/src/private_tests.rs)覆盖双成员、跨模块拒绝、错凭据、重锁、普通账号重新登录后的授权隔离、超时与未提交导出许可失效、普通快照排除、锁定备份、恢复副本重新授权、损坏拒绝和原档保留。固定 5 分钟仅为验证参数，当前在下次原生访问时检查，测试通过调整计时起点模拟超时。
- Windows x64 前端运行 `npm ci --ignore-scripts --no-audit --no-fund --prefer-offline`、`npm test`（95 项）、`npm run build` 通过，仍有大包和 Lucide 弃用提示。原生 `cargo test --locked --offline --manifest-path p1/core/Cargo.toml`（46+19 项）、`cargo build --locked --offline --manifest-path p1/core/Cargo.toml` 通过。
- 隔离调试版分别设置 `HEALTHDESK_SMOKE_MODE` 为 `privacy`、`p2-week` 运行 `node p1/smoke.cjs p1/out/p3-preview/healthdesk.exe`，普通页面隐私及七天跨模块回归通过。未提供私密 IPC 或界面，桌面结果仅覆盖原有能力。未使用真实健康资料，未部署。
- 下一项接入隔离桌面验证，先验证恢复密钥保管确认、独立解锁与主动重锁，再覆盖定时清除、系统锁屏、切换成员、迟到响应和浏览器残留。多记录、修订历史、私密原件、授权导出与完整迁移仍待完成。

## 2026-12-20 · P2 WebView2 表单隐私复测

- 页面锁定、切换成员后已清空，但隔离测试在 WebView2 的 `Web Data` 中发现合成备注。已在 [Windows 窗口初始化](p1/core/src/main.rs)关闭自动填充和密码自动保存，设置失败时退出。未部署，未读取或清理日用版旧缓存。
- [桌面测试](p1/smoke.cjs)新增 `privacy` 模式。全新合成档案中先确认备注可见，再锁定、解锁、切换成员，检查页面、控件、浏览器存储和控制台，未发现备注泄露或外部页面请求。结束进程后扫描两个测试目录的 174 个文件，未检出 UTF-8 或 UTF-16LE 明文标记。此项仅覆盖本次输入和测试目录。
- Windows 调试构建通过。运行 `cargo test --locked --offline --manifest-path p1/core/Cargo.toml`（44+19 项通过）及 `cargo build --locked --offline --manifest-path p1/core/Cargo.toml`。分别设置 `HEALTHDESK_SMOKE_MODE` 为 `privacy` 和 `p2-week`，运行 `node p1/smoke.cjs p1/out/recovery-preview/healthdesk.exe` 均通过，覆盖双成员和恢复副本、提醒隔离及 16 组日历返回检查。
- 下一项按[验收矩阵](docs/03-实施与验收矩阵.md)进入 P3，先用合成记录验证私密空间独立解锁、重新锁定、普通界面与导出隔离、恢复后仍锁定。

## 2026-12-20 · P2 复查提醒 Windows 验收

- 用隔离标识 `dev.healthdesk.acceptance.20261220` 的验收副本（`.p0/reminder-native-qa-dec20/HealthDesk-Acceptance-20261220.exe`）和全新合成档案实测，未改日用版。启用复查提醒后关窗：窗口隐藏、进程仍响应；点击任务栏隐藏图标面板中的 HealthDesk 托盘按钮，窗口恢复且页面内容完整（`after-tray-restore-clean.png`）。探查脚本调用 `window.close()` 后的白屏在干净重跑中不复现，属脚本影响。
- 原生改时区触发已通过：Windows 从 China Standard Time 切到 Tokyo Standard Time 后，原定 14:45 的未尝试复查提醒按新本地墙钟重算，在 14:45:13 +09:00 出现 1 项；切回原时区后仍只有这一项，不重发（`timezone-after-fired.png`）。系统时区已恢复；2026-12-20 14:16 用户确认夏令时实际切换等改时区与调钟验收人工验证通过。
- 用户 2026-12-20 14:00 人工验证通过「托盘与真实到期横幅点击」并列为已完成：Windows 真实到期横幅可见并可点击，点击后回到解锁页，解锁后定位到对应提醒。此前 13:35:01 的 Shell 受理信号（`NotifyIconGeneratedAumid_4488084781741336953` 的 LastNotificationAddedTime、SHQueryUserNotificationState=5）等自动证据未捕获横幅，现以用户人工验证为准。
- 用户 2026-12-20 14:16 确认以下 7 项验证类待办均人工验证通过并列为已完成：Windows 物理锁屏验收、休眠唤醒验收、改时区与调钟验收、无 WebView2 的干净 Windows 断网首装、便携备份恢复到新档案、睡眠 CSV 真实样本核对、TCX 真实样本核对。

## 2026-12-20 · 后续验收（用户人工验证通过）

下列项目已按用户 2026-12-20 14:16 的确认列为人工验证通过，不阻断开发、审查或提交推送。

- [x] Windows 原生人工验收：用户 2026-12-20 14:00 已人工验证「托盘与真实到期横幅点击」通过（可见、可点击、解锁后定位对应提醒）；用户 2026-12-20 14:16 确认 Windows 物理锁屏、休眠唤醒、改时区与调钟验收人工验证通过。
- [x] 干净 Windows 环境：用户 2026-12-20 14:16 确认无 WebView2 的干净 Windows 断网首装及首次启动、便携备份恢复到新档案（原档未覆盖、成员隔离、恢复后提醒默认关闭）人工验证通过；睡眠 CSV、TCX 真实样本核对人工验证通过。

## 2026-12-20 · P2 TCX 同批重复提示

- TCX 确认前按原生的两条来源规则标出本批已选重复项，提示每组只保留一条；跳过重复项后恢复确认。不把仅时间重叠或不同设备的活动误判为重复，也不替用户自动跳过。原生整批校验不变。
- Windows 前端 95 项、前端及原生调试构建通过。隔离 WebView2 的 TCX 用例实测同批两条重复被标出且不能确认，跳过其中一条后可入档；原有主来源切换、撤销、键盘和布局回归通过。未部署。
- 2026-12-20 复核：逐条对照 p1/core/src/activity/tcx.rs 的两条去重键（hash+index、device+id+sport+laps），确认纯时间重叠不算同批重复；预览标出冲突组并禁止确认，其余项选「跳过」后恢复确认。复跑 p1/web npm test 95/95、npm run build 通过；根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml 44+19 项通过、cargo build 通过；HEALTHDESK_SMOKE_MODE=tcx node p1/smoke.cjs p1/out/tcx-dup-preview/healthdesk.exe 通过。当时 Windows 真机锁屏、休眠、时区、无 WebView2 首装和真实设备样本未验；后补的改时区与托盘结果见上条。

## 2026-12-20 · P2 恢复中断与档案隔离复审

- Windows 隔离测试复跑：前端 93 项、Rust 63 项、WebView2 七天跨模块用例通过。原生覆盖恢复写入中、已核对、成员登记后三处进程中断；原档案和备份字节不变，坏副本不发布，可正常进入原档案。
- 新注册账号仅凭便携备份恢复到独立成员，验证旧会话与旧导出许可失效、不同成员资料不混入导出、恢复成员默认关闭提醒。使用合成资料，未验证另一台干净 Windows 的安装恢复流程。
- TCX 同批遇到相同活动时，若保留多个会被原生整批拒绝，不会部分写入；预览提前拦截已补（见上）。未更新日用版。

## 2026-12-20 · P2 七天跨模块回归与今日日历返回修复

- [七天回归报告](docs/07-P2七天跨模块回归.md)及[可复跑用例](p1/p2-week.cjs)覆盖两个合成成员与全新恢复副本。通过桌面原生命令写入并核对七天血压、双算法睡眠、跨日双设备运动、作息、同病两次发作、症状、就诊、用药与独立反应、复查结果修订作废恢复。原件字节、事件链、32 行全类别摘要、范围与隐私授权、旧令牌拒绝、同名报告隔离、错口令及恢复后提醒关闭均通过。统计与摘要使用实际会话数据调用前端函数核验。
- 修复从历史总览打开今日日历后顶部返回丢失截止日、日历筛选和键盘焦点的问题。「查看当日总览」继续按所选日跳转。修前实测 12 月 13 日返回成 12 月 20 日；修后双总览 16 组返回通过。减少动态，1440×900、853×480 逻辑视口，中英文、浅深色。截图 p1/out/p2-return-zh-CN-light.png 和 p1/out/p2-return-en-US-dark.png。
- 按文末环境在 p1/web 执行 npm ci --ignore-scripts --no-audit --no-fund --prefer-offline、npm test（93/93）、npm run build 通过。根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml（39+19）及 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过。HEALTHDESK_SMOKE_MODE 分别设为 p2-week、calendar-agenda，运行 node p1/smoke.cjs p1/out/week-preview/healthdesk.exe 均通过，原总览 16 组和日历 24 组通过。仍有 Lucide 弃用、Vite 主包体积和测试依赖 url.parse 提示。
- 仍按既有安排暂缓打包、PDF 专项与 Windows 人工验收。未更换日用版。七天业务回归通过，尚未达到发布验收门槛。下一步建议验证恢复中断和独立隐私隔离。

## 2026-12-20 · P2 多来源睡眠导入与主来源选择

- 「睡眠 → 睡眠来源与导入」支持多文件预览、重叠核对、逐条选择独立记录、附加来源或跳过，整批确认后才进入统计。按设备、算法版本和外部 ID 识别重复，同一设备不同算法可并存。切换主来源、作废与恢复后，七天回顾、作息偏差及有效天数、日历和就诊摘要使用同一有效记录。独立午睡不计作息偏差，保留手工记录重叠拦截。
- 未指定设备格式，先使用[合成 UTF-8 CSV 样本](p1/web/tests/fixtures/sleep.csv)。[时间与数据规则](docs/02-技术架构与数据规则.md)要求端点显式偏移且精确到分钟；可附 IANA 地区名供前端核验。按实际经过分钟计算，归醒来当地日。[原生事件与测试](p1/core/src/sleep/sources.rs)覆盖版本、去重、事务、主来源、锁定、作废恢复、恢复到新档案后撤销及冲突保护。旧版不支持读取新事件。
- 按文末环境在 p1/web 运行 npm ci --ignore-scripts --no-audit --no-fund --prefer-offline、npm test（93/93）、npm run build 通过。根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml（39+19）和 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过。[前端回归](p1/web/tests/sleepCsv.test.mjs)含双设备、算法差异、夏令时缺失与重复时刻、跨时区、主来源切换及回退。仍有 Lucide 弃用和主包体积提示。
- [WebView2 隔离桌面测试](p1/smoke.cjs)以 HEALTHDESK_SMOKE_MODE=sleep-sources、sleep、routine 分别运行 node p1/smoke.cjs p1/out/sleep-preview/healthdesk.exe。首轮发现重启后使用旧页面定位器、作息用例过早判断日期面板，修正脚本并复测通过。验证待核对不入档、主来源选择、改名重传、重启、撤销、成员隔离和锁定。减少动态下导入窗口通过 1440×900 与 853×480 逻辑视口 × 中英文 × 浅深色 8 组。截图 p1/out/sleep-import-853-zh-light.png、p1/out/sleep-primary-1440-en-dark.png。
- 仅使用合成资料，未接厂商专有格式，未测原生 DPI 或更改系统时区，未打包或替换日用版。手工录入重复钟点选择、结构化自评和旅行计划时区仍待补。下一步按阶段盘点做双成员连续七天的 P2 跨模块回归与新档案恢复核对。

## 2026-12-20 · P2 TCX 确认入档、统计主来源和撤销

- 「运动 → 导入 TCX」已接通逐条核对和整批确认。独立活动进入统计，重叠活动可附加到已有记录或同批独立活动，也可跳过。文件改名重传按内容摘要与活动序号识别，另比对设备名、外部标识、类型和原始分圈。未确认、无法解析、跳过的项目均不入档。已作废来源仍拦截重复，已撤销来源可以重新导入。
- [原生实现与测试](p1/core/src/activity/tcx.rs)复用加密运动事件链，校验当前成员、版本、来源与统计时段，整批事务写入。主来源切换、批次撤销可回查，撤销前列出后续修订、作废恢复及后批关联冲突，冲突时整批不写。验证切换后恢复到新档案、恢复后撤销、重导、重复批次回滚、锁定拒绝、变更冲突、原始分圈与统计值不一致时拒绝。
- [数据规则](docs/02-技术架构与数据规则.md)和[前端测试](p1/web/tests/tcx.test.mjs)记录统计口径与跨周回归。保留原始分圈，统计时段按文件固定偏移、末圈时长估算，含圈间间歇，起点取所在分钟，时长四舍五入且至少 1 分钟，距离合计到整米。日历、周汇总、就诊摘要只计算主来源，普通摘要不带文件名及轨迹。旧版本不支持读取新增 TCX 事件。
- 按文末环境在 p1/web 执行 npm ci --ignore-scripts --no-audit --no-fund --prefer-offline、npm test（88/88）、npm run build 通过。根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml（37+19）和 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过。保留现有 Lucide 弃用与 Vite 主包体积提示。
- [桌面回归](p1/smoke.cjs)使用新建的隔离合成档案，HEALTHDESK_SMOKE_MODE 分别设为 tcx、activity，运行 node p1/smoke.cjs p1/out/tcx-preview/healthdesk.exe 均通过。实测双设备附加、主来源切换、改名重传、撤销审计、手工记录切换与回退、切换成员和锁定，原运动回归通过。预览在减少动态下检查 1440×900 和 853×480 逻辑视口 × 浅深色 × 中英文 8 组；主来源窗口另见 p1/out/tcx-primary-853-en-dark.png。
- 仅合成样本，未改日用版、未打包，真实设备兼容性、原生 DPI 和跨时区分圈仍待验证。下一步按阶段盘点推进多来源睡眠与主记录选择。

## 2026-12-20 · P2 运动页 TCX 预览与人工核对

- 按[阶段盘点首轮范围](docs/06-P2阶段盘点与优先级.md)新增「运动 → 导入 TCX 预览」。[解析与比对](p1/web/src/tcx.ts)读取活动、来源设备名、外部 ID、原始分圈、偏移和单位，缺测不补零，跨日按文件偏移拆分。仅提取摘要，不展示、持久化或导出轨迹坐标。支持 UTF-8、TCX v2 或无命名空间，单文件 8 MiB，预览最多 100 项，每项最多 500 圈、跨度 7 天。末圈起点加时长估算结束，计算精度为毫秒；跨偏移或重叠分圈需核对原文件。
- [核对窗口](p1/web/src/TcxPreview.vue)按文件内容识别本次预览内重传，提示同设备名和标识的重复或变化，按绝对时段比对其他候选及当前成员有效运动。等距离不单独判重，不自动合并。可逐条标记独立活动或跳过。仅内存预览，关闭、锁定和切换成员清空，无入档命令，不进入统计。
- [合成样本](p1/web/tests/fixtures/week.tcx)和[单元测试](p1/web/tests/tcx.test.mjs)覆盖跨周、分圈、缺测、异常时间和重复判断。按文末本机环境在 p1/web 执行 npm ci --ignore-scripts --no-audit --no-fund --prefer-offline、npm test（85/85）、npm run build 通过；根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml（35+19）与 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过。仍有 Lucide 弃用、主包体积提示。
- 隔离调试构建，设置 HEALTHDESK_SMOKE_MODE=tcx 后运行 node p1/smoke.cjs p1/out/tcx-preview/healthdesk.exe 通过。实际 WebView2 验证重传、损坏 XML、已有记录重叠、坐标隐藏、人工标记、周统计不变、切换成员、锁定、Esc 返回焦点。减少动态下 1440×900、853×480 逻辑视口 × 中英文 × 浅深色共 8 组；本机截图 p1/out/tcx-1440-zh-light.png、p1/out/tcx-853-en-dark.png。相同命令切换 HEALTHDESK_SMOKE_MODE=activity 后，原运动页、日历、修订、作废恢复、授权导出和重启回归也通过。
- 未使用真实设备数据，未测原生 DPI，未重新打包或替换日用版。下一步接通人工确认入档、跨批次去重、统计主记录选择、撤销及恢复审计。

## 2026-12-20 · P2 阶段盘点

- [P2 阶段盘点与优先级](docs/06-P2阶段盘点与优先级.md) 按验收矩阵核对功能、源码、历史实测和待办。手工记录、病程关联、提醒及日历已接通。矩阵 07 的多设备去重和睡眠来源选择仍有开发缺口，P2 尚未完成阶段验收。
- 本轮用合成数据重跑前端 59 项、原生业务 18 项、桌面提醒队列 19 项，合计 96 项通过。完整命令见盘点文末。未重跑桌面界面、安装或系统通知，未修改程序或替换日用版。
- 下一项建议先做运动文件导入预览与重复核对。按设备样本选格式，没有现成样本时建议先用合成 TCX。保留来源、时区、单位，确认前不计入统计。后续补主记录选择、可撤销导入、多来源睡眠和跨模块恢复回归。

## 2026-12-20 · P2 双总览今日安排展开与回查（基线 f24a2aa）

- 保留最近动态内的今日安排、剩余数量、下一条时间及今日日历入口。多条时可展开全部，按实际提示时间逐条回查来源，同刻不同规则分别显示，延后项标记「已延后」。列表限制高度，Esc 收起并将焦点送回展开按钮。沿用原有本地排程，未更改投递和入档逻辑。
- 根目录 node --test p1/web/tests/agenda*.test.mjs p1/web/tests/calendar.test.mjs 对应的 11 项测试通过。p1/web 的 npm run build、根目录 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过，前端仍有主包体积提示。
- HEALTHDESK_SMOKE_MODE=calendar-agenda 运行 node p1/smoke.cjs p1/out/today-preview/HealthDesk.exe 通过。合成档案验证同刻两条用药规则、回车定位、Esc 焦点返回、今天日历跳转。减少动态模式下检查双总览 × 浅深色 × 中英文 × 1440×900 和 853×480 逻辑视口共 16 种组合，日历原 24 种布局也通过。截图见 p1/out/today-trend-1440-zh-light.png 和 p1/out/today-body-853-en-dark.png。
- 未打包、部署、推送或替换日用版。真实 Windows 横幅、锁屏、休眠和原生缩放仍待人工验收。下一步建议检查从今日日历返回总览时的日期、筛选和焦点恢复。

## 2026-12-20 · Windows 隔离回归与修复 v13（基线 80d42a0，含 v12）

- 确认是历史问题而非提醒改动引入：同一台 Windows 上基线与 v12 在 252 个 UTF-16 单位的档案库路径均无法从快速记录保存；短路径正常。SQLite 单独探针对比：251 可写；252 普通路径首次写入报 SQLITE_CANTOPEN (14)，Win32 错误 3；320 普通路径连打开也失败。仅换 VFS 不解决。
- 在共用的加密数据库打开入口，仅 Windows 对已创建/已校验文件取得扩展绝对路径，并使用保留文件锁的 win32-longpath VFS。未改变系统长路径策略、库格式、密钥处理、事务或非 Windows 行为。
- Windows 新增常驻回归：251/252/320/512 长度（含中文目录），新增记录、彻底重开读回、加密备份和恢复。修前因 storage 失败，修后通过。另在实际 Tauri/WebView2 的“快速记录”入口，200/251/252/320（中文）四档均保存血压合成值 121/77，重启进程后从首页读回。
- 修正两处桌面测试错误：旧测试错误地以 IPC Promise 本身当作真值，导致真实待办尚未到时立即断言。改为 Node 侧等待 IPC 返回的布尔值，有 115 秒硬超时；不缩短业务时间、不更改产品锁定策略。
- Windows 本机：v12 前端 81/81 与构建通过，Rust 53/53；六个提醒相关桌面场景均验证（作息、日历使用原脚本，提醒/用药/通知中心/暂缓改用等待真实布尔值的临时脚本）。v13 未更改前端；Rust 54/54、离线锁定构建通过，并用最终脚本重跑提醒、用药两组。日历 24 种布局是逻辑视口组合，不是实际 DPI 切换。
- 官方桌面冒烟仅使用合成测试档案，系统横幅是 dry-run。另以隔离标识的测试构建通过 Windows 的真实横幅显示回调；这只证明 Windows 显示了预览，不能替代系统横幅真人点击、Windows 物理锁屏或日用版验收。与 v9–v12 累计改动一起合入主线；本轮不更换日用程序。

## 2026-12-20 · 累计提醒 v12（由 v13 合入）

- 提醒设置保存前后废弃已发出的旧读取，设置界面只采纳最新请求且不低于当前已确认版本的结果。旧请求的失败也不会覆盖保存成功状态。真实写入失败仍重新读取已存设置并给出提示。
- 新增四项乱序回归：迟到快照不覆盖保存、迟到错误不显示、读取反序完成、当前读取返回过低版本。云端 81 项前端测试、Vue 类型检查及构建通过。此增量未改原生代码。后续 Windows 证据与未验收项见上方 v13。

## 2026-12-20 · 累计提醒 v11（由 v13 合入）

- 总开关、仅应用内提醒、复查/作息/用药类别、用药规则开关、复查时刻与作息模式，在保存未确认时改回重新读取的已存状态；读取也失败时保留上次已确认值。中英文明确提示本次保存未确认，不把误勾选当作隐私设置生效。
- 使用实际 Vue 渲染和合成保存失败验证总开关和隐私开关的回滚；同时验证其他提醒控件、正常保存和「已写入但回执丢失」的重新读取行为。77 项前端测试、Vue 类型检查及 Vite 构建通过。此增量未改 Rust 或数据库。后续 Windows 证据见上方 v13。

## 2026-12-20 · 累计提醒 v10（由 v13 合入）

- 改钟后的自动重试在原生账户锁内先检查提醒队列是否仍待重建。手动重排、其他成功重排、关闭提醒或退出已经处理的状态不会被旧定时器再次重排。若出现新的真实改钟或排程故障，仍允许有界重试。
- 当前会话的最新日程请求成功加载后，首页和设置清掉旧的提醒同步失败标记；新的失败仍会显示，不拿旧请求的成功结果覆盖新状态。
- 云端前端 67 项、Vue 类型检查与 Vite 构建通过；Rust 隔离命令测试 2 项、原生队列和实际投递窗口在台北、纽约各 20 项通过。后续 Windows 原生构建和通知证据见上方 v13；真实系统改钟和休眠恢复仍待专测。

## 2026-12-20 · 累计提醒 v9（由 v13 合入）

- 复查和作息计划先完成原有业务校验与写入，再读取提醒设置并重建队列；提醒设置读取失败只暂停未来投递、保留待查看，并显示已保存但提醒未同步的提示。计划写入失败不改排程。
- 系统时区或时钟改变后首次重排失败时，在同一有效会话内按 2、10、30 秒间隔至多重试三次；成功、锁定、换档或新时钟事件会终止旧重试。不补发已错过的提醒；锁定时不读取健康库。
- 65 项前端测试、Vue 类型检查和 Vite 构建通过。提取生产入口注入提醒读取失败的 4 项隔离控制流测试通过；生产队列与投递窗口在台北、纽约各 19 项通过；Rust 语法和桌面 smoke 语法检查通过。后续 Windows 原生构建和横幅显示证据见上方 v13；真实系统改时区、休眠与横幅实点仍待专测。

## 状态口径

已实现指代码或设计文件存在。已验证须有对应的命令或运行证据。待实机、待样本和待产品验收分别列明。阶段状态不以主观百分比计算。

## 里程碑

| 阶段 | 当前状态 | 证据及范围 |
|---|---|---|
| 产品规划 | 已形成 v0.1 文档 | docs/01–03，含 33 项需求和阶段门槛 |
| UI v1.2 | 用户已认可方向 | [设计规范](docs/04-UI视觉与交互规范.md)，15 个场景、60 张图，双总览为平级主视图 |
| P0 | 本机验证收尾 | [技术验证报告](docs/05-P0技术验证报告.md)，多院脱敏报告与原生缩放仍待专项验收 |
| P1 | 本地主流程已接通 | [存储层](p1/core/src/lib.rs) 与 [正式前端](p1/web/src)，发布候选版待验收 |
| P2 | 主流程及七天回归通过 | [七天回归](docs/07-P2七天跨模块回归.md)含 TCX 和多来源睡眠。早期[阶段盘点](docs/06-P2阶段盘点与优先级.md)保留作历史基线 |
| P3–P5 | P3-1 多记录和历史恢复已验证 | [后续工程路线图](#后续工程路线图)列出专项与生活、可选联网与解释、多端与设备 |

## 本轮工作

- 2026-12-18　基于合成数据完成设计审阅，三条原型链路通过浏览器测试。原生实现另验。
- 2026-12-19　建立项目协作和进度文件。重新验证 P0，启动 P1 双总览与本地记录闭环。

### P2 提醒排程与收件箱统一回归 · 2026-12-20

- 重排失败只暂停未来投递与旧延后，暂时读不到来源不等于来源失效。保留同档案已收到的待查看项；明确关闭的类别立即隐藏，成功重排后才按可核实的来源清理撤销或改期项。下次重排不会把已收到项再发一次。
- 待查看项按原本地日期和来源身份校验，不需要用当前时区换算出同一个毫秒值。换时区后若用户主动再次延后，日程显示真正的延后时间；新产生的排程仍严格校验时刻。当地不存在的夏令时刻不生成未来通知，也不借此清历史。
- WebView 的被动轮询只比较时区名称，正常夏令时偏移变化不清空排程。显式原生改钟处理保留；原生 Windows 对自动切换、手动改钟、长时间睡眠后再解锁的行为仍需实机区分。
- v7 先复现了读失败删除待查看项、同区夏令时被当成换区，v8 回归通过。其中前端 61 项、Vue 类型检查与构建通过；生产队列/时间规则隔离测试上海和纽约各 26 项通过；真实存储模块及 SQLCipher 在 Linux 两时区各 33 项通过（独立编译，未包含 OCR/Tauri/Windows Shell）。桌面 smoke 仅语法检查，没有跑安装版或横幅实点。随后并入 v13；未更新日用版。

### P2 提醒三项复修 · 2026-12-20

- 复查时刻修改保存成功后，取消旧复查延后；保留原收件箱条目、日期和来源，不触发第二次同日提醒。原条目不能再用旧时间延后；用药与作息的延后不受影响。设置冲突或未保存不取消。
- 复查提醒身份按档案、计划和到期本地日计算。恢复档案继续默认关闭提醒；用户明确开启后，同一进程里的原档案不会压掉副本的提醒。未变更数据库结构。
- Windows 拒绝横幅时，只有对应批次的收件箱条目显示提示。不会自动重发或写健康记录；Windows 接受请求不等于用户看到了横幅。
- 云端前端 60 项（含实际通知中心的中英文渲染）、类型检查、Vite 构建和桌面 smoke 语法检查通过。抽取生产队列与复查身份逻辑的 Rust 用例在上海、纽约各 18 项通过；未运行 Windows 完整 Rust 测试、WebView2 或原生横幅。随后并入 v13；未更新日用版。原生验收先用合成档案验证同进程备份恢复、已延后后改时刻、后台 Shell 拒绝与从托盘恢复。美国夏令时切换的长期锁定行为未纳入本补丁。

### P2 自动锁定计时修正 · 2026-12-20

- 15 分钟无操作锁定用单调计时防止系统时钟回拨延长解锁；设备休眠导致页面计时停滞时，墙钟的正向经过时间仍可触发锁定。窗口重获焦点、页面恢复和可见性改变时立即检查，过期的输入不再延长会话。
- 云端 59 项前端测试、类型检查与构建通过。合成 DOM 挂载实际 App.vue，固定时钟回拨的 15 分钟边界在基线失败、修正后通过，同时通过模拟休眠后恢复检查。该次未运行 Windows 实机恢复或物理锁屏验收。随后并入 v13，未更新日用版。

### P2 提醒复审修正 · 2026-12-20

- 原生队列暂停不能再伪装成正常空日程。首页、日历和通知中心共用独立重试；修改已保存但重排失败时，不继续使用旧未来队列。复查与作息保存结果与调度状态分开，切入档案不因重排失败丢掉已建立的会话。
- 生成日程时记录队列代际，发布时再次核对；改钟前算出的旧结果不能覆盖暂停状态。已投递事项保存原本地日（仅在内存，IPC 不返回该字段），改时区后按逻辑身份重新核对并定位来源，未来项按新本地时间重建。
- 键盘从「稍后提醒」按钮或选项按 Esc 只收起选项；跨夜就寝进入作息页后，即使保存变更后再返回，也恢复来源日、筛选和原行焦点。
- 云端前端 56/56、类型检查与构建通过；用提取的实际队列和日期逻辑在上海、纽约各跑 21 项 Rust 用例，覆盖旧代拒绝和已投递提醒保留。桌面冒烟脚本通过语法检查，该次未跑 Windows IPC、系统通知与实机跨时区；后续 Windows 证据见 v13。

### P2 首页今日安排 · 2026-12-20

- 在总览「最近动态」内补一张紧凑的今日安排卡，不改变首页主图表及指标卡。统计今天本地时区的未到点事项，稍后提醒按新时间计算，已到点待查看与剩余事项分开。下一条支持回查来源；日历快捷入口打开今日视图。提醒关闭、无剩余和读取失败分别显示，失败可重试。
- 云端前端 56/56、Vue 类型检查和 Vite 构建通过；合成 DOM 验证卡片三条入口、推迟后的显示时间、空状态、不可用及中英文切换。新增 Windows 桌面冒烟步骤未执行，未推送或部署。

### P2 提醒审查整改 · 2026-12-20

- 锁定提示仅返回布尔状态；待查看明细始终要求当前成员会话。仅在应用内提醒时，锁定页仍不显示待查看提示。
- 跨日同步按作息提醒原定日期核验待查看项，未来 28 天排程不承担未确认事项的清理。同一轮检查把仍在通知窗口内的事项分别放入待查看，只发一条中性横幅。作息变更若已保存但重排失败，界面提供独立重试，不重新保存计划。
- 原生通知入口切回收件箱并清除类别筛选；修复复查详情挡住关联就诊、Esc 误关通知中心、作息返回日历的原行焦点及日程读失败后不再刷新。
- 系统时间或时区改变时，先暂停旧排程并取消旧延时，保留待查看项和关窗留托盘设置；解锁后按新本地时间重排，不重播已处理项。夏令时缺失的钟点不补发，重复的钟点按两个 UTC 时间戳取先到的一次，避免因时区库返回顺序而晚一小时。
- 保存提醒设置期间暂停投递。设置写盘失败时恢复旧排程；写盘成功但重排失败时返回已保存版本，停止旧排程并只保留已核验的待查看事项，按保存后的隐私和分类开关展示。可以独立重试刷新，不会重写规则。
- 云端验证：前端 55/55，Vue 类型检查及 Vite 构建通过；通知入口的合成 DOM 回归在基线失败、修复后通过。提取生产队列和本地时间计算源码运行隔离 Rust 用例，上海和纽约各 19/19，包括设置保存、重排失效、隐私模式、跨日和夏令时。该验证不覆盖 Windows IPC、系统横幅、托盘或实机休眠；Windows 原生测试和桌面冒烟待运行。未推送、部署或替换日用版。

### P2 健康日历接入提醒日程 · 2026-12-20

- 月、周、日视图共用通知中心的真实排程，按本地提示日及延后后的时间显示。复查按计划编号和日期合并，避免重复计数。用药提醒与实际用药记录分列，跨夜就寝标明醒来日期。预计提醒可定位规则或计划，不确认提醒，不新增健康记录。
- 日历区分「计划与提醒」和「记录与历史」，以分组标题、浅底虚线和空心菱形标出预计事项。新增「已排程提醒」来源筛选，可叠加复查计划、用药或作息类别。日历使用全部有效队列，未将通知中心的七日筛选应用于整月。用药及作息仍最多预排 28 天。
- 开发期自动检查使用合成数据。根目录 node --test p1/web/tests/calendar.test.mjs p1/web/tests/agenda.test.mjs p1/web/tests/routine.test.mjs p1/web/tests/medication.test.mjs 通过 17/17，包括复查合并、失效排程、同刻多条、延后排序、用药分流和跨夜定位。
- p1/web 的 npm run build 及根目录 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过，前端主包体积提示仍在。HEALTHDESK_SMOKE_MODE=calendar-agenda 运行 node p1/smoke.cjs p1/out/calendar-agenda/HealthDesk.exe 通过，模拟系统通知，验证三个来源跳转、日期与筛选保留、实际记录分组和复查去重。修复紧凑英文版时间换行后复测月周日 × 1440×900、853×480 × 浅深色 × 中英文共 24 种布局。截图见 p1/out/calendar-agenda-1440-zh-light.png、p1/out/calendar-agenda-853-en-dark.png。
- 未打包、部署、推送或替换日用版。真实 Windows 通知、系统锁屏、休眠、时区切换及原生缩放人工验收仍暂缓。下一步建议在总览最近动态补充当日剩余提醒和日历入口。

### P2 提醒日程预览 · 2026-12-20

- 通知中心保留收件箱，新增今天、明天、未来七天三个范围。七天包含今天，按本地日历分组，支持复查、用药、作息筛选。预览读取本机当前有效的未来队列，按实际提示时间显示，延后项只显示一次。同刻不同事项分别保留，点开定位原计划，不标为已查看。
- 复查列表与详情、用药规则、作息计划显示排程内下次预计提醒。作息按生效版本分开显示就寝和起床。计划页不受七天筛选限制，用药和作息仍使用滚动 28 日本地队列。关闭或未排程的项目不显示预计时间。解锁后在原生端批量核对来源，修改计划、延后、到点、跨日及系统重新排程后刷新。预览不写健康记录，不延长会话。
- 自动检查通过。根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib alerts::tests（7/7）、--bin healthdesk desktop_alert::tests（11/11），node --test p1/web/tests/agenda.test.mjs（3/3），含延后排序、同刻、跨年、排程查询不消耗提醒和来源隔离。p1/web 的 npm run build 与根目录 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过，前端仍有主包体积提示。
- 独立合成档案的 HEALTHDESK_SMOKE_MODE=routine-alert 与 center 运行 node p1/smoke.cjs p1/out/agenda-preview/HealthDesk.exe 通过。验证就寝与起床的下次提醒、延后复查、同刻用药规则、七天共 13 条、按类筛选、点击明日提醒定位、减少动态模式下两种逻辑视口及中英文浅深色八种组合。截图见 p1/out/agenda-1440-zh-light.png、p1/out/agenda-853-en-dark.png、p1/out/agenda-routine.png。
- 补充系统时间变化后的刷新后，HEALTHDESK_SMOKE_MODE=center 运行 node p1/smoke.cjs p1/out/agenda-ui/HealthDesk.exe 复测通过。锁定时失效令牌无法读取日程，取消延后复查后七天剩余 12 条，模拟系统时钟变化后收到排程刷新事件，关闭用药分类后预览清空。
- 系统横幅为模拟发送，真实 Windows 横幅、锁屏、时区切换、休眠和原生缩放仍待人工验收。未打包、部署、推送或替换日用版。建议下一步将提醒日程接入健康日历，区分预计提醒与实际记录。

### P2 从通知中心定位来源 · 2026-12-20

- 在待查看和已延后两组中点击提醒主体或「查看来源」，与「知道了」「取消本次提醒」分开。复查打开对应计划详情，用药进入偏好设置并定位具体规则，作息打开对应醒来日并标明工作日或周末目标。作息定位日期独立于总览原日期。查看操作不改变确认、延后、服药或睡眠记录。
- 原生端按当前会话与队列标识重新核对有效来源。仅在解锁后返回计划编号、用药规则编号或醒来日，系统通知和匿名队列不增加原始资料。已改期或失效的来源不回退到其他记录。
- 根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib alerts::tests（7/7）及 --bin healthdesk desktop_alert::tests（10/10）通过。p1/web 运行 npm run build，根目录运行 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 均通过，前端仍有主包体积提示。
- 使用独立合成档案及模拟系统通知。HEALTHDESK_SMOKE_MODE=routine-alert 运行 node p1/smoke.cjs p1/out/links-preview/HealthDesk.exe，通过就寝、已延后起床的定位及无睡眠写入检查。复查抽屉曾出现 Esc 关闭后台通知中心的问题，改为详情优先响应 Esc 并恢复触发按钮焦点。HEALTHDESK_SMOKE_MODE=center 运行 node p1/smoke.cjs p1/out/links-key/HealthDesk.exe 复测通过，覆盖已延后复查、焦点返回、两条同刻用药规则分别滚动定位、查看不确认、隐私锁定与解锁、批量确认和减少动态模式下 1440×900、853×480 浅深色中英文八种组合。截图见 p1/out/links-follow.png、p1/out/links-dose.png、p1/out/links-bed.png、p1/out/links-853-en-dark.png。
- 本轮未打包、部署、推送或替换日用版。真实 Windows 横幅、锁屏、休眠、时区变化和原生缩放继续待人工验收。建议下一步补充从复查计划、用药规则和作息计划查看下一次预计提醒时间。

### P2 通知中心与通知隐私 · 2026-12-20

- 顶栏铃铛显示待查看数量，可展开或收起通知中心。按全部、复查、用药、作息筛选，待查看与已延后分组，已延后按下次提示时间排序。切换分类清空选择。批量确认只提交勾选的待查看项，原生端校验成员会话和整批状态，重复、失效或已延后的标识会使整批失败。新到达的提醒不会被一并确认，不写健康记录。
- 偏好设置新增按档案保存的「仅在应用内提醒」。默认沿用中性横幅。开启后不发送 Windows 横幅、禁用试发、档案锁定页不提示，解锁后可查看。通知列表仍仅保留在当前运行的队列中，切换档案或彻底退出会清空。
- 开发期自动检查通过。根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib alerts::tests（6/6）、--bin healthdesk desktop_alert::tests（10/10），p1/web 的 npm run build 及根目录 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过，前端主包仍有体积提示。
- HEALTHDESK_SMOKE_MODE=center 运行 node p1/smoke.cjs p1/out/center-preview/HealthDesk.exe，首次连接测试窗口失败，新隔离合成档案重试通过。模拟系统通知，验证混合批次、分类切换、延后、隐私锁定与解锁、批量保留延后项、减少动态及 1440×900 和 853×480 浅深色中英文八种组合。截图见 p1/out/center-1440-zh-light.png、p1/out/center-853-en-dark.png。
- 未替换日用版，未打包、部署或推送。真实 Windows 横幅、系统锁屏、休眠与原生缩放人工验收继续暂缓。下一步建议在解锁后从通知中心直接定位关联的复查计划、用药提醒规则或作息计划。

### P2 作息提醒 · 2026-12-20

- 偏好设置中新增默认关闭的作息提醒。开启总开关及作息分类后可选就寝和起床、仅就寝、仅起床。兼容旧版设置，按成员保存。沿用匿名系统通知、待查看和逐条稍后提醒，不创建睡眠记录。
- 原生端根据已保存的作息计划生成今天起 28 个本地日的提醒。按醒来日匹配工作日或周末，跨夜就寝安排在前一天。同一生效日取最后保存的计划，暂停日跳过，选择实际睡眠来源不会改计划。保存计划或切换模式后重新排程，失效项连同延时一起撤销。解锁或解锁状态跨日时刷新，持续锁定不延长排程。通知窗口采用原定时间起 15 分钟且不跨本地日，与规律性分析的允许偏差独立。
- 开发期自动检查通过。p1/web 运行 node --test tests/routine.test.mjs（4/4）、npm run build。根目录运行 cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib alerts::tests（6/6）及 --bin healthdesk desktop_alert::tests（8/8）、cargo build --locked --offline --manifest-path p1/core/Cargo.toml。前端主包体积提示仍在。
- HEALTHDESK_SMOKE_MODE=routine-alert 运行 node p1/smoke.cjs p1/out/routine-alert-ui/HealthDesk.exe 通过。独立合成档案，模拟系统横幅，验证默认关闭、空计划提示、到点就寝及起床、两种延后、改计划和切换模式撤销延时、无睡眠写入。修正英文单选项断行后复跑，减少动态模式下 1440×900 和 853×480 逻辑视口浅深色中英文共八种组合通过。截图见 p1/out/routine-alert-1440-zh-light.png 和 p1/out/routine-alert-853-en-dark.png。
- 真实 Windows 横幅、系统锁屏、休眠恢复、时区变化和原生缩放仍待人工验收。未打包、部署、推送或替换日用版。下一步建议整理通知中心，按类别区分待查看和已延后事项。

### P2 逐条稍后提醒 · 2026-12-20

- 解锁后在待查看项选择稍后提醒，可选 1、5、10、30、60 分钟中仍符合时限的选项。显示下次提示时间，可取消本次提醒。同批其他事项独立保留，不改复查日期、服药记录或库存。
- 延时仅驻留本次运行的匿名队列，锁定同一档案后仍有效，退出程序、切换档案或关闭对应提醒即取消。按原定时间计算通知窗口，用药 15 分钟、复查 2 小时，均不跨本地日。唤醒时超窗仅回到待查看，不弹通知。时区或时钟突变时取消延时。软件时限不用于判断服药时间。
- 自动检查通过。根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib alerts::tests（4/4）和 --bin healthdesk desktop_alert::tests（8/8），覆盖同批隔离、合并到点、重复请求、超时和跨日。p1/web 的 npm run build 及根目录 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过，仍有前端主包体积提示。
- HEALTHDESK_SMOKE_MODE=snooze 运行 node p1/smoke.cjs p1/out/snooze-preview/HealthDesk.exe。首轮发现解锁后名称重复加载导致短暂消失，改为等待提醒设置就绪再解析。复测通过，使用独立合成档案和模拟系统通知，验证锁定时拒绝无效会话操作、同批三条中一条延后一分钟后归位、关闭分类及总开关取消排程、不生成服药记录。减少动态模式下检查 1440×900 和 853×480 逻辑视口浅深色中英文共八种组合，截图见 p1/out/snooze-1440-zh-light.png、p1/out/snooze-853-en-dark.png。
- 真实 Windows 横幅、锁屏、休眠恢复、时区变化及原生缩放人工验收继续暂缓。未打包、部署、推送或替换日用版。下一项为作息提醒。

### P2 本地用药提醒 · 2026-12-20

- 在偏好设置的提醒设置中手动添加名称、每天的本地时间、开始日和可选结束日。支持修改、逐条启停和删除。总开关及用药分类默认关闭。规则复用现有加密档案和备份，不从处方推断，不写服药记录或药箱流水。
- Rust 从已保存的规则生成从今天开始的 28 个本地日，含首尾日期，解锁、修改和解锁状态下跨日刷新。持续锁定期间只运行已有匿名计划，超过计划范围需重新解锁。用药仅在同一本地日到点后 15 分钟内可发通知，复查维持 2 小时。两者均为软件通知窗口。跳过不存在的钟点，重复钟点取第一次。同一时刻共用一次中性系统提示，每个不同事项独立进入待查看。点击不解锁，只有有效成员会话才能解析用药提醒名称。
- 开发期自动检查通过。根目录运行 cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib alerts::tests（4/4）和 --bin healthdesk desktop_alert::tests（6/6）。p1/web 运行 npm run build，根目录运行 cargo build --locked --offline --manifest-path p1/core/Cargo.toml，主包体积警告仍在。HEALTHDESK_SMOKE_MODE=dose 运行 node p1/smoke.cjs p1/out/dose-preview/HealthDesk.exe，使用全新合成档案和模拟系统通知。检查两条用药和一条复查同刻到期、锁定隐藏名称、密码解锁、单项确认、关闭分类保留复查、总关清空、不生成用药记录。1440×900、853×480 逻辑视口覆盖浅深色中英文。证据见 p1/out/dose-1440-zh-light.png、p1/out/dose-853-en-dark.png。
- 按用户安排暂缓新增用药提醒在真实 Windows 横幅、系统锁屏、休眠恢复、时区切换和原生缩放下的人工验收。既有复查实测与本轮自动检查分开记录。本轮未打包、部署或推送，未替换日用版。作息提醒另行安排。

### P2 复查提醒：通知不解锁档案 · 2026-12-20

- 通知点击只恢复窗口、刷新中性提示，并聚焦密码框。锁定时释放已打开的账户库和档案库；Rust 用账户密码重新打开原档案，才签发新会话。错密码不解锁、不清提醒，确认提醒不写健康记录。
- Windows 本机隔离测试通过：前端单测 49/49、类型检查与构建；Rust 25/25 + 5/5；以 `HEALTHDESK_SMOKE_MODE=reminder` 测试解锁页、错密码、正确密码及提醒保留。用的是合成档案和模拟通知点击回调，不代替 Windows 系统横幅实点。未安装、未覆盖日用版。

### P2 复查提醒完整闭环 · 2026-12-20

- 按用户确认的首版口径重做 Rust 提醒调度层：从已提交的复查计划生成候选，以计划与有效到期日生成稳定匿名键，按 Windows 本地墙钟计算每天一个时点。到点后 2 小时内且不跨本地日才有效；锁屏、休眠恢复最多取一条，已尝试不重发。改时区或调钟只保留未尝试的未来项，春季跳过时刻不补，秋季重复时刻取第一次。
- 同档案锁定清会话和解密密钥，但保留已排程的匿名队列；退出账号、切换档案、开始重新登录、关闭提醒或托盘退出都会撤销旧队列。后台读取待查看和确认不续期。设置页提供总开关、复查开关与试发，默认全关；解锁后显示待查看项，确认只清待查看、不改健康记录。托盘提供打开和退出，关闭窗口在提醒启用时收进托盘；备份恢复的副本默认不再发系统通知。
- 验证：p1/web `npm test` 49/49、`npm run build` 通过；`cargo test --locked --offline --manifest-path p1/core/Cargo.toml` 24/24 加 5/5、同参数 `cargo build --locked --offline` 通过。设 `HEALTHDESK_SMOKE_MODE=reminder` 运行 `node p1/smoke.cjs p1/out/reminder-preview/HealthDesk.exe` 通过：默认关→设复查提醒时间→到点一条→待查看→确认清空→同档案锁定仍得匿名队列→待查看→确认；旧版点击解锁行为已由上节修正。截图见 p1/out/reminder-settings-1440-zh-light.png、p1/out/reminder-pending-1440-zh-light.png、p1/out/reminder-locked-1440-zh-light.png。
- 未实机验证：真实 Windows 系统通知与托盘点击、系统锁屏、休眠、改时区或调钟、原生高 DPI。smoke 以 HEALTHDESK_TEST_ID 走 dry-run。本轮只做复查提醒，用药和作息提醒留待后续。

### P2 高 DPI 原生 UI 回归 · 2026-12-19

- 已发布代码 da9a434 的隔离候选安装后，在原生 Windows 150%（144 DPI）和 1280×720 外框复现：六个 P2 页 × 浅/深色 × 中/英共 24 个新建或编辑弹窗均有初始焦点留在背景、Tab 离开弹窗及窗底越界；页面本身未发现横向溢出。
- 修正：六页复用 P2Dialog。弹窗在客户区居中、上下保留 12 CSS px，长表单仅内部滚动；打开即进入弹窗，Tab/Shift+Tab 在弹窗内循环，Esc 后回到原按钮。
- 最终本机调试二进制用合成数据：原生 150% 客户区 1258×664（WebView 839×443）、125% WebView 仿真约 1006×531，各 24/24 通过，涵盖页面横向溢出、弹窗边界、正反向 Tab、可滚动到保存按钮、Esc 和焦点恢复；六项桌面业务回归、49 项前端测试、类型检查和构建通过。
- 125% 为 WebView 仿真，未修改宿主机显示设置；125% 原生和无 WebView2 的断网首装仍待验证。未重打、替换隔离安装包或日用版，未提交推送。

### P2 Windows 整体回归与隔离安装候选 · 2026-12-19

- 整体桌面回归覆盖原有登录/档案隔离、备份恢复、体检报告/OCR、批量导入、复查、摘要及日历 24 种布局。睡眠、运动、作息、病程、就诊与用药六项 Windows 专项在同一最终应用构建全部通过。前端 49 项、Rust 24 项、TypeScript 检查和前端构建通过。
- 紧凑日历回归测到运动标记旋转后占 11.31 CSS px，超过原有 11 px 上限。标记基准边长改为 7 px 后实测为 9.90 CSS px，保留菱形和颜色，未放宽回归断言。
- 安装器只将 HKLM 32 位视图或 HKCU 中有效且大于 0.0.0.0 的 WebView2 版本视为已安装。机器项为零或非法不会遮住有效用户项。验证脚本调用安装器只读自检，共享同一判定。模拟用例从旧分支误判变为 13 项全通过，不写注册表。
- 用 `p1/package.ps1 -OutputDirectory <空隔离目录>` 生成未签名的 `HealthDesk-P2-candidate-x64.exe`（343,020,674 字节），SHA-256 `5C66CDF39157099A1B593416857BB5CB0D708AE9F507BB7A7DCE6753209E902E`。内置运行时安装器通过 Microsoft 签名校验。本机已有 WebView2 159.0.4402.55，按存在路径测试：空目录首次安装 0、重复安装 11、6 个安装文件哈希与包载荷一致。对已安装程序以独立合成档案复验 `ocr-coverage`、`ocr-unit`、`medication` 全通过；合成矩阵及校验值留在测试目录，不随源码分发。
- 未覆盖日用版。干净 Windows 断网且缺少 WebView2 的首装路径，以及 P2 新页面原生 150% DPI，尚未验收；本轮窄窗专项使用逻辑视口。

### P2 实际用药与不良反应 · 2026-12-19

- 侧栏及紧凑菜单增加「用药与反应」。逐次记录药名、实际时间、剂量和频次原文、起止日、是否按医嘱、停药原因及备注。反应独立保存，可关联多次服用。关联既有就诊医嘱、病程、症状并双向回查。就诊修订后原医嘱链接提示核对，不自动替换。作废用药不删除反应，支持修订、恢复及版本历史。
- 日历按实际服用和观察时刻展示，不按频次生成事件。就诊摘要及范围导出默认排除两类记录，支持分别选入和可选字段逐项授权。成员库升级至 v10，旧版客户端无法打开升级后的成员库。
- p1/web 运行 npm test 49/49、npm run build 通过，主包体积警告仍在。根目录运行 cargo test --locked --offline --manifest-path p1/core/Cargo.toml 22/22 和同参数 cargo build 通过。p1/core/src/medication.rs 覆盖时间范围、操作幂等、会话与成员隔离、加密备份恢复。p1/web/tests/medication.test.mjs 覆盖重复服用、反应独立性、版本关联和摘要授权。
- 设置 HEALTHDESK_SMOKE_MODE=medication 后运行 node p1/smoke.cjs p1/out/medication-preview/HealthDesk.exe。隔离合成档案通过三类双向回查、修订、作废恢复、日历键盘回查、摘要单独选入反应和授权频次、重启后精度及关联回查。1440×900 和 853×480 逻辑视口中英文浅深色八组通过，示例见 p1/out/medication-1440-zh-light.png 与 p1/out/medication-853-en-dark.png。
- 首版只保存用户实际记录，疗程背景随单次记录保存，不推定已服用、不扣库存、不判定因果。下一步建议做 Windows 本地提醒。Windows 原生 150% 缩放、无 WebView2 断网首装仍待验收，暂缓重新打包和 PDF 专项桌面复测。

### P2 就诊记录与报告关联 · 2026-12-19

- 记录就诊日期、机构、科室、医生、原因、诊断原文、医嘱、复诊安排和备注。按成员关联已有病程、具体症状、报告原件与复查计划，支持多对多和双向回查，失效链接单独标记。就诊修订、作废、恢复保留版本，不改变原报告核对或复查状态。
- 日历和总览可打开就诊记录。摘要和范围导出默认不选入就诊，医生、诊断、医嘱、复诊安排和备注逐项授权，仅输出所选记录间的关联编号。成员库升级至 v9，旧客户端不能打开升级后的库。
- p1/web 执行 npm test 45/45、npm run build 通过，主包体积警告仍在。根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml 21/21，同参数 cargo build 通过。跨成员拒绝、幂等及加密备份恢复见 p1/core/src/encounter.rs，关联失效恢复、摘要授权及日历见 p1/web/tests/encounter.test.mjs。
- 设置 HEALTHDESK_SMOKE_MODE=encounter 后运行 node p1/smoke.cjs p1/out/encounter-preview/HealthDesk.exe，隔离合成成员通过四类双向回查、修订、作废恢复、总览、日历、摘要单独授权诊断、重启保留。1440×900 和 853×480 逻辑视口中英文浅深色八组通过，示例见 p1/out/encounter-1440-zh-light.png 与 p1/out/encounter-853-en-dark.png。新建单页合成 PDF 仅用于原件关联，未重跑既有报告与 OCR 专项桌面链路。
- 复诊安排只保存原文，计划仍由用户创建。下一步建议做实际用药与不良反应记录。Windows 原生 150% 缩放、无 WebView2 断网首装待验收，暂缓重新打包。

### P2 病程与症状时间轴 · 2026-12-19

- 每次发作独立建档，区分自述与就诊来源。症状按当地日期、时间排序，保留程度、备注、时区和 UTC 时刻。仅用户确认结束才统计天数，含首尾自然日。病程与症状分别支持修订、作废、恢复及版本回查。成员库升级到 v8，旧客户端不能打开升级后的成员库，备份恢复包含完整操作历史。
- 双总览显示病程计数。健康日历跨日投影、周月去重并回查原时间轴。就诊摘要和范围导出按需选入，病程按日期交集、症状按观察日期筛选，备注单独授权。
- p1/web 运行 npm test 42/42、npm run build 通过，仍有主包体积警告。根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml 20/20，同参数 cargo build 通过。跨年、同名复发、范围筛选、作废恢复、夏令时测试见 p1/web/tests/episode.test.mjs，成员令牌、日期边界及加密备份见 p1/core/src/episode.rs。
- 设置 HEALTHDESK_SMOKE_MODE=episode 后运行 node p1/smoke.cjs p1/out/episode-preview/HealthDesk.exe，通过隔离合成档案的时间轴排序、症状修订、作废恢复、确认结束、总览、键盘日历回查、摘要选入及备注默认隐藏、重启后回查。1440×900 和 853×480 逻辑视口中英文浅深色共八组通过，示例见 p1/out/episode-1440-zh-light.png 与 p1/out/episode-853-en-dark.png。
- 首版每条症状观察属于一次发作，就诊来源由用户标注。下一步建议做就诊事件及报告关联。Windows 原生 150% 缩放和无 WebView2 断网首装仍待验收，按用户安排暂缓重打包和 PDF 专项复测。

### P2 作息计划与规律性分析 · 2026-12-19

- 工作日和周末分别设置目标入睡、起床及允许偏差，按醒来日选择生效版本。支持暂停和查看版本历史。七天回顾分别显示窗口内天数、有效天数、缺测、无计划和待选择。点击日期查看两个时刻的偏差，可回查或补录睡眠。同日多条主睡眠时手选，排除午睡。
- 双总览共用作息摘要。健康日历可按作息筛选，查看目标、状态并打开对应日期。摘要及范围导出需主动选入作息。成员库升级至 v7，计划与主睡眠选择纳入加密备份，旧版程序不能直接读取升级后的成员库。
- p1/web 下 npm test 37/37、npm run build 通过，主包体积警告仍在。根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml 19/19，同参数 cargo build 通过。跨夜、版本生效、缺测、主睡眠选择与修订回放见 p1/web/tests/routine.test.mjs，令牌、版本冲突和备份恢复见 p1/core/src/routine.rs。
- 设置 HEALTHDESK_SMOKE_MODE=routine 后运行 node p1/smoke.cjs p1/out/routine-preview/HealthDesk.exe，隔离合成档案通过计划设置、补录、修订后重算、总览与日历回查、减少动态下键盘操作、摘要选入、同日多条主睡眠选择及重启保留。1440×900 和 853×480 逻辑视口浅深色中英文共八组通过。示例见 p1/out/routine-1440-zh-light.png 和 p1/out/routine-853-en-dark.png。
- 旅行计划时区选择、原生 Windows 150% 缩放、无 WebView2 断网首装待验收。按用户安排暂缓重新打包及 PDF 专项桌面复测。下一项建议推进病程与症状记录。

### P2 手工运动记录与周汇总 · 2026-12-19

- 支持步行、跑步、骑行、游泳、力量训练和其他运动，记录起止时间、强度、公里数、运动步数和备注。支持重叠提示、修订、作废、恢复、历史、成员库 v6 迁移及加密备份恢复。
- 总览最近动态进入周汇总，选择周图日期进入当天运动日历，可打开完整记录。周一开周，截至所选日，跨日只拆分钟，次数、距离和运动步数按开始日统计。运动步数不并入全天步数。摘要和导出需主动选入运动。
- p1/web 下 npm test 33/33、npm run build 通过，主包体积警告仍在。根目录 cargo test --locked --offline --manifest-path p1/core/Cargo.toml 18/18，同参数 cargo build 通过。跨周、午夜、夏令时及修订回放见 p1/web/tests/activity.test.mjs，加密备份验证见 p1/core/src/activity.rs。
- 设置 HEALTHDESK_SMOKE_MODE=activity 后运行 node p1/smoke.cjs p1/out/activity-preview/HealthDesk.exe，隔离合成档案通过录入、重叠拦截、总览、减少动态下键盘打开日历、修订、作废、恢复、摘要选入与重启回查。1440×900 和 853×480 逻辑视口浅深色中英文共八组通过，示例见 p1/out/activity-1440-zh-light.png 和 p1/out/activity-853-en-dark.png。
- 下一步建议做作息目标与偏差回顾。设备导入与去重、跨时区录入、夏令时重复时段选择、Windows 实机缩放仍待后续。无 WebView2 断网首装继续待验收，按用户安排未重新打包或复跑 PDF 专项桌面链路。

### P2 手工睡眠记录 · 2026-12-19

- 通过侧栏「睡眠」或窄窗菜单录入主睡眠、午睡，选择入睡和醒来日期及时间。保留本地时间、时区和偏移，按实际时刻差计算时长，跨夜归醒来日。七天视图分列主睡眠与午睡，未录入的日期显示空值。有效区间重叠时提示核对原记录。
- 睡眠支持修订、作废、恢复和版本历史。健康日历按醒来日展示，可打开原记录。已记录的档案在总览显示睡眠入口。就诊摘要和范围导出可主动选入睡眠，默认不勾选。
- 成员库升级至 v5，备份恢复含睡眠事件。前端测试覆盖跨夜、夏令时计算与周统计，原生测试覆盖重叠、版本、锁定、旧库迁移和加密备份恢复。设备数据、运动、作息与夏令时重复时段的手动偏移选择留待后续。
- 前端在 p1/web 执行 npm test（30/30）和 npm run build，根目录执行 cargo test --locked --offline --manifest-path p1/core/Cargo.toml（17/17）和对应 cargo build，均通过。用 HEALTHDESK_SMOKE_MODE=sleep 运行 p1/smoke.cjs p1/out/sleep-preview/HealthDesk.exe，通过睡眠跨夜、重叠提示、日历回查、修订、作废、恢复、导出勾选及重启。检查 1440×900 和 853×480 逻辑视口下的浅深色与中英文共 8 组。示例见 p1/out/sleep-1440-zh-light.png。
- 无 WebView2 的干净 Windows 断网首装继续待验收。本轮使用独立调试目录和合成档案，按用户安排暂缓重新打包与合成文本、扫描 PDF 专项复测。

### P1 报告核对界面与连续键盘核对 · 2026-12-19

- 报告核对区加清晰的已处理进度和状态标签。处理状态与 OCR 置信度、单位疑点分开呈现，单位与低置信度可同时显示；原文定位与未确认草稿不改。
- 确认或跳过后只将键盘焦点移到下一条待核对行（到末尾可回到之前尚未处理的行），不会自动打开、保存下一条，也不会切走原 PDF 页。焦点不在可见处时只按需要滚动，不跳回顶部；全部处理后把焦点交还核对标题。
- 隔离测试版原生 Windows 144 DPI（150%），外框 1280×720、客户区 1258×664，合成报告点验浅深色 × 中英文、键盘确认、宽窗双栏及原页锚点保持。29 项前端测试、类型检查和调试构建通过。测试入口 HEALTHDESK_SMOKE_MODE=review-polish。没有覆盖日用版、打包或推送。

### P1 体检 OCR 指标与单位核对 · 2026-12-19

- OCR 行分开提示「单位待核对」和「指标与单位待核对」，后者只覆盖明确匹配的小型目录（空腹血糖、血脂、血红蛋白、HbA1c、明确标为血清的肌酐）。未知项目不套配对规则。提示非诊断或阻断，数值、原始单位、原报告及是否确认不自动改动；「查看原报告」回到当前候选的原页定位框。
- 合法替代单位作为核对条件，不做换算。目录参照 [South Tees HbA1c 双单位](https://www.southtees.nhs.uk/services/pathology/tests/haemoglobin-a1c-hba1c/)、[NIDDK 空腹血糖](https://www.niddk.nih.gov/health-information/professionals/clinical-tools-patient-management/diabetes/diabetes-prediabetes)、[法国医保血检单位示例](https://www.ameli.fr/assure/sante/examen/analyse/lire-resultats-prise-sang)、[NHS 生化手册](https://esneftpathology.nhs.uk/wp-content/uploads/2022/02/Pathology-Handbook-Clinical-Biochemistry-4.pdf#page=34)、[Mayo 血脂实验室目录](https://www.mayocliniclabs.com/test-catalog/Overview/616696)。仅参考单位，不引入参考区间或阈值。
- 29 项前端测试、类型检查、构建通过。Windows 合成扫描页专项验证识别出的 HbA1c + mmol/L 被提示，合法单位和自定义项目不误报，窄窗可键盘跳回原页，暂改单位不换算数值且不污染已存候选。专项入口 HEALTHDESK_SMOKE_MODE=ocr-unit，HD_OCR_UNIT_FIXTURE 指向合成单位测试 PDF。未推送或覆盖日用版。

### P1 轻度倾斜扫描页单次重试 · 2026-12-19

- 正常识别不变。原解析零候选、唯一且高置信的项目／本次／上次／单位四列支持约 2°–6° 校正时，仅将临时 OCR 图像转正并识别一次。两次表头相对次序必须一致，候选数值必须在原图对应位置逐字一致；日期冲突留空。锚点使用原始识别框，原 PDF 不改，所有候选仍待人工核对，无候选保留页级提示。
- 第一组 10 页矩阵：原 +4° 第 5 页 0→10 条、9 条项目／本次值／单位／日期全对；血红蛋白单位 7/6 vs g/L 仍提示核对。整组 70→79 / 90，其他页逐条不变。Windows 专项验证第 5 页跳回原框、第 9 页可手动标记且重启保留提示。
- 第二组 8 页采用新字体、列距和指标读数：4 个符合条件页（正负倾斜、互换列、缩小压缩）共找回 39/40 条，33 条全对；5 条单位误读、1 条项目名转成异体字，另 1 条未恢复。未见本次／上次串列，缺表头、重复本次表头、9° 大倾斜均仍提示无候选；直页未改变。用隔离调试环境和合成报告，不代表真实医院准确率。
- 27 项前端单测、类型检查、前端与 Windows 调试构建通过。只改本地开发版，不推送、未覆盖安装包。未更换 OCR 引擎，也不擅自修正识别单位。

### P1 OCR 轻度倾斜 A/B 对照 · 2026-12-19

- 同一份 10 页合成扫描 PDF，在 Windows 隔离调试版复跑；不访问真实体检报告。第 5 页（+4°）原始 OCR 有 54 行，项目／本次／上次／单位四个表头都清楚；四列中心相差约 41 个归一化纵坐标单位，超过原表头匹配容差，旧解析因此没有候选，不是检测不到文字。
- 方案 A：只校正参与行列聚类的坐标，保留原 PDF 的框。第 5 页 0→10 条，6 条项目／数值／单位／日期全对；4 条单位仍误读，均触发提醒。矩阵全对 70→76 / 90，其余 9 页逐条不变，缺本次表头页不放行。额外做了负向斜率坐标模拟，缺失或重复本次表头拒绝校正。
- 方案 B：用同一表头斜率将第 5 页图像逆转约 3.99°，再跑 Windows PP-OCRv5 Mobile 一次。第 5 页 10 条中 9 条全对，血红蛋白 141 的单位仍误读为 7/6，已触发单位核对；未发现本次／上次串列、数值或日期错误，也没有把不等号变成普通数。用 B 替换第 5 页基线，矩阵全对 70→79 / 90。额外原生识别约 1.95 秒；逆映射的框与原图同值 OCR 框最小 IoU 0.78，仅是坐标实验，不等于 UI 原页点验。
- 建议下一阶段用独立正负倾斜、互换列和低清样本做盲测；若通过，只在原解析零候选、四个明确表头唯一且倾斜可信时重试一次。仍只生成待核对结果，保留原值、原单位、逐页提示及原报告定位。当前仅做实验，未改产品识别流程、未推送或安装。

### P1 逐页 OCR 提示 · 2026-12-19

- 对尝试 OCR 的扫描页分别标注「无候选」「识别失败」，可直接跳回原页，用现有「标记结果」手动补录。无候选不等于原页没有指标，不会把未确认结果自动入档。提示随报告的本地元数据保存；旧报告仍可打开，不补猜历史处理结果。
- 复跑十页合成扫描矩阵：旧版对第 5、9 页静默；新版保留原有 80 条候选，并标明这两页无候选。OCR 模型、解析规则和已有数据未改。专项入口：设 HEALTHDESK_SMOKE_MODE=ocr-coverage，HD_OCR_MATRIX 指向十页合成 PDF，再运行 p1/smoke.cjs。
- 25 项前端单测、16 项 Rust 单测、类型检查、构建和 Windows 全量合成冒烟通过。本轮只改本地开发版，不推送、不更新安装包。后续可独立对比轻度倾斜校正，先确认 4° 的召回改善且不会引入串列、数值或单位错误。

### P1 中文体检扫描 OCR 合成矩阵 · 2026-12-19

- Windows 调试版端到端导入 10 页纯合成光栅 PDF，覆盖正常、互换本次／上次列、列偏移、2°/4° 倾斜、低清、低对比、盖章、缺本次表头与采样日期歧义。批次约 21.7 秒；未换 OCR 引擎、未使用真实报告。
- 90 条普通数值目标中 70 条项目/本次值/单位/日期全对；80 条候选中 79 条项目匹配，匹配行未发现串列、错数或漏小数点。9 个单位误识别和 1 个项目错读均被提示；4° 样本整页漏识别 10 条。歧义采样日留空，缺明确表头不提取，不等号没有被当作普通数入档。
- 所有候选保持待确认；抽验确认一行后仅一条进入趋势，并能返回原报告锚点。逐页未识别提示见上节，轻度倾斜校正待对照验证，真实医院脱敏样本仍待授权。干净 Windows 断网首装尚未验收。

### P1 体检原文键盘框选 · 2026-12-19

- 原文页「标记结果」将焦点移入 PDF。方向键移动定位点，Shift 加速，两次 Enter 或空格选择两个角，Esc 放弃并返回工具按钮。零面积或过小的选区不生成草稿。选区用原页比例存储，换缩放不改变锚点；完成框选后才切到手填草稿，不自动确认、不改变 OCR 或鼠标拖框逻辑。
- Windows 窄窗合成 PDF 专测先在旧版复现焦点未进入 PDF，再验证取消、零面积、150% PDF 缩放、手工确认及从日历打开同一原文框。专测模式 HEALTHDESK_SMOKE_MODE=keyboard-mark。25 项前端单测、类型检查和构建、Windows 完整合成桌面回归通过（含原鼠标拖框入档）。未推送、未覆盖安装包。

### P1 桌面视觉整改 · 2026-12-19

- 首页顺序改为主趋势 → 关注指标 → 最近动态、待核对和复查 → 体检趋势。报告待核对是单独入口，不混作测量记录。只有一个采样日时主趋势收高保留实际点、单位和来源，不画补值。正文、TDesign 控件与图表使用同一字体变量；通用间距 16 px、控件 36/40 px，关键来源与 OCR 标签 13 px。
- 窄窗报告的原文／核对切换固定可见，保留键盘焦点和原文定位。短窗月格收紧，当日清单改随页面滚动。中英和浅深两主题保留，报告原件不用深色反转。
- 25 项前端单测、类型检查、生产前端和 Windows 调试构建通过。合成档案的布局专测、减少动态和 Windows 全量回归通过。原生 150% 的 1280×720 外框（839×443 WebView）复验报告与日历无横向溢出；125% 仍为布局模拟。UI 专测模式 HEALTHDESK_SMOKE_MODE=ui-polish。此轮未推送、未更新候选安装包；没有干净 Windows 环境时不把本机试装计作离线首装验收。

### P1 减少动态效果与候选安装包 · 2026-12-19

- Windows WebView2 调试版使用合成档案、在测试窗口模拟系统「减少动态效果」偏好，不变更 Windows 全局设置。总览指标、快速记录抽屉、保存状态和报告锚点没有活动动画；保存提示与原文高亮保留，可用键盘切换原文并确认正确行。普通动态偏好下仍能读到原报告高亮动画。专测入口：HEALTHDESK_SMOKE_MODE=reduced-motion 后运行 p1/smoke.cjs。
- 基于 GitHub f1dc2c5 加本机报告键盘焦点修复，单独生成未签名候选安装包，SHA-256：082863CC272845758C82DAA42AD91A4413777ABDE4F4A88B737224C0BC7D6675。安装包内的 WebView2 独立运行时为已验证的 Microsoft 签名文件。在已装 WebView2 的主机隔离目录验证首次安装退出 0、重复安装退出 11、六个安装文件哈希一致；使用安装后的程序复跑上述专测通过。未覆盖旧包、未发布。干净断网且无 WebView2 的 Windows 首装仍待独立环境。

### P1 Windows 高 DPI 与报告键盘核对 · 2026-12-19

- 在已装 WebView2 的本机以合成档案实测，Win32 返回窗口 DPI 144（150%）；未改全局缩放。独立窗口外框 1280×720，客户区 1258×664，WebView 可用视口约 839×443。原报告、列表和日历没有页面横向溢出，日历去原报告并返回后保留选定记录的焦点。
- 在旧构建的原生 150% 下复现：键盘打开报告核对行后，焦点未跟到原文区。修复后，打开核对行聚焦原文区，切回核对返回原选中行；双栏不抢焦点，切换按钮有可读选中状态。25 项前端测试、类型检查、构建、DPI 定向与 Windows 全量合成回归均通过。
- 125% 只在约 1006×531 的 WebView 逻辑视口验证报告双栏与日历，不等于 Windows 原生 125%。键盘框选原文已在随后增量完成，见本页。无 WebView2 的干净断网首装仍待实测；未覆盖安装包。

### P1 健康日历与截止日联动 · 2026-12-19

- 月 / 周 / 日视图按日期汇集有效日常测量、已确认体检和复查，支持类型及来源筛选、方向键翻日、PageUp / PageDown 翻页，以及返回原报告页内锚点。总览体检趋势按采样日遵守选定截止日。按指标、单位和测量场景保存当前选项，切换日期或从日历返回总览时不因过滤后的列表顺序而跳到其他指标。
- 合成 A/B/C/D 用例先复现指标跳选，再通过。前端 25/25、类型检查、Vite 构建、离线 Rust 调试构建及独立 Windows WebView2 完整回归通过。回归包含 24 种月 / 周 / 日视图、逻辑尺寸、语言和主题组合，以及键盘、筛选、作废、报告锚点和截止日联动。
- GitHub 基线 94c1efd 的 17:41 安装包在已装 WebView2 的本机通过隔离安装、重复安装拦截和六个安装文件哈希核对；后续指标选择修复已在单独诊断构建上验过，未覆盖旧包。报告返回的键盘焦点已修复。合成报告闯关用例在旧测试版中因未恢复焦点而超时，修复后通过；独立 Windows 调试构建再次跑完全部桌面回归。本轮未覆盖安装包。干净断网无 WebView2、Windows 系统 DPI 和图例数量断言仍待补验；参见 P0 技术验证报告末尾的 P1 离线验收清单。

### P1 就诊摘要与范围导出 · 2026-12-19

- [就诊摘要](p1/web/src/Visit.vue) 从侧栏进入，窄窗在菜单中打开。默认截至总览选定日期，近 90 天，按日常指标、已确认体检和复查筛选。A4 预览显示就诊问题、时间线、来源和首末读数对照。默认最多 10 条并显示未纳入数量，可换选，超出一页禁止打印。
- [筛选逻辑](p1/web/src/visit.ts) 和 [原生导出](p1/core/src/export.rs) 支持按选择生成 CSV 和 JSON。姓名默认隐藏，备注和复查原因逐条授权。原件、文件名和就诊问题不进入明细。两次确认之间若数据变化、授权过期或成员会话失效，须重新核对。文件为明文，不可替代加密备份。详见 [数据规则](docs/02-技术架构与数据规则.md)。
- p1/web 运行 npm ci --prefer-offline --no-audit --no-fund --ignore-scripts、npm test（21/21）与 npm run build 通过。根目录运行 cargo test --locked --offline --manifest-path p1/core/Cargo.toml（16/16）及 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过。覆盖日期边界、可比场景、版本筛选、单次许可、改动失效、锁定拒绝和 CSV 公式转义。仍有主包大小和 Lucide 弃用提示。
- [桌面合成测试](p1/smoke.cjs) 检查两种语言和主题、1440×900 与 853×480 逻辑视口，实际读回明文文件。打印测试拦截系统打印请求，并独立使用 Chromium 打印样式生成单页 PDF。未操作真实打印机，未验证 Windows 系统另存 PDF、硬件页边距和原生缩放。样例截图位于 p1/out/visit-1440-zh-light.png 与 p1/out/visit-853-en-dark.png。

- ./p1/package.ps1 -Verify 通过。已装 WebView2 的 Windows x64 本机验证空目录安装、拒绝重复安装、文件一致性与安装后完整回归。额外导入 12 行合成血压，核实纸面 10 条上限、换选和逐条授权备注。调试版 p1/out/HealthDesk-P1-offline-x64.exe 的 SHA-256 为 C420B34BF4FF23BA2A98DC4361839FB9279BE1A0DAF54800BA0A3FD7769895CF，以下校验值仅对应历史构建。

### P1 复查计划与提醒 · 2026-12-19

- 入口为「健康总览 → 最近动态 → 新建复查」。趋势和人体两种视图共用提醒，按本机今天计算，展示需复核与最早到期的三条。点击复查计划查看全部待办和已处理历史。日历选择截止日，延期保留原日期与原因，忽略可恢复。
- [复查界面](p1/web/src/FollowUps.vue) 和 [状态计算](p1/web/src/follow.ts) 支持回查原始记录、主动选择新结果并确认完成。新结果被修订、作废或恢复后须重新核对。[原生事务](p1/core/src/follow.rs) 校验成员会话、结果版本与状态变更。成员库升级至 v4，旧版客户端无法读取升级后的库，建议升级前备份。详见 [数据规则](docs/02-技术架构与数据规则.md)。
- 前端在 p1/web 运行 npm ci --prefer-offline --no-audit --no-fund --ignore-scripts、npm test（19/19）与 npm run build 通过。原生 cargo test --locked --offline --manifest-path p1/core/Cargo.toml（15/15）和 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过。校验未确认报告不可关联、成员隔离、版本冲突、幂等重试、迁移及加密恢复。
- [桌面合成测试](p1/smoke.cjs) 覆盖今日到期、日历延期、忽略、重新开启、人工完成、作废后的复核提醒。1440×900、853×480 逻辑视口各检查中英文与浅深色四种组合。截图见 p1/out/follow-1440-zh-light.png、p1/out/follow-detail-853-en-dark.png。
- ./p1/package.ps1 -Verify 通过。已安装 WebView2 的 Windows x64 环境下，空目录安装、阻止重复安装、文件校验与安装后完整回归通过。人体总览重新开启需复核计划，只列出已确认 OCR 行，完成后从历史跳回 PDF 原文并核对值 318。当前调试版 p1/out/HealthDesk-P1-offline-x64.exe 的 SHA-256 为 ED0BAE13FB237DFD5B4B164597700F9CF98C8D32C57B873BE1D4F55572521987，下方校验值仅对应历史构建。
- 当前为应用内单次提醒，系统通知按矩阵归入 P2。每个计划可关联一个原始记录和一个完成结果，用户判断指标相关性。独立日历聚合、就诊摘要和范围导出仍待接入。尚未验收原生缩放与跨日长时间运行。

### P1 日常记录 CSV / XLSX 批量导入 · 2026-12-19

- 入口为「健康记录 → 批量导入」。支持血压、心率、体重、血糖、体温，每批一个成员、一种指标和场景。选择工作表、表头、日期格式后可调整自动映射的列，预览异常原因与重复行，取消不需要的行，核对后再保存。原文件保持不变。
- [导入界面](p1/web/src/SheetImport.vue)、[表格解析](p1/web/src/sheets.ts)、[日期与读数校验](p1/web/src/importRows.ts)、[原生事务](p1/core/src/lib.rs) 与 [数据规则](docs/02-技术架构与数据规则.md)。来源可回查到文件名、工作表和行列。逐条修订、作废、恢复及成员备份沿用现有流程。
- 前端在 p1/web 使用 npm ci --prefer-offline --no-audit --no-fund --ignore-scripts、npm test（17/17）与 npm run build 通过。原生 cargo test --locked --offline --manifest-path p1/core/Cargo.toml（14/14）及 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过。含 CSV 2000 行边界、日期系统、精度、事务回滚、重试、锁定和备份恢复。
- 桌面合成测试 [sheetFlow](p1/smoke.cjs) 覆盖自定义列名、单位不符、重复、来源、换表、换表头、日期序号及公式拒绝。对于 1440×900、853×480 两种逻辑视口，各检查中英文与浅深色四种组合。截图位于 p1/out/sheet-1440-zh-light.png 与 p1/out/sheet-853-en-dark.png 等。另用临时 XlsxWriter 3.3.7 生成共享字符串、1904 日期系统的体重表，3 行取消 1 行，桌面核实仅保存另 2 行。
- ./p1/package.ps1 -Verify 通过。Windows x64 已装 WebView2 的本机环境，空目录安装、重复安装阻止、文件哈希比对、安装后完整桌面回归均通过。调试版离线安装包 p1/out/HealthDesk-P1-offline-x64.exe，SHA-256 为 ADA78CC30415C153B0BF5A3BBEC0EE7A0BEF1EFEF90BFEF9A6155B22DF3DBD6C。下方此前的包校验值只对应当时构建。
- 首版仅支持 UTF-8 CSV 和未加密 XLSX，4 MiB 以内，每表最多 80 列、含表头 2001 行。日期时间分列，使用本机时区，精确到分钟。暂不支持单位换算、整批撤销、保存映射模板或混合指标导入。只验证了合成文件，未做 Windows 原生缩放或真实设备导出兼容性验收。

### P1 离线 OCR 安装与附件复核 · 2026-12-19

- [安装包脚本](p1/package.ps1) 配合 [NSIS](p1/offline.nsi) 使用。先按下方命令完成构建，再在同一 PowerShell 会话运行 ./p1/package.ps1 -Verify。需要 NSIS、VS x64 CRT 可再发行文件及本机缓存的微软签名 WebView2 独立安装程序 .p0/webview.exe。安装到空目录，交互安装创建开始菜单快捷方式。应用内嵌模型、字典和 ONNX Runtime，安装包另含 DirectML.dll 和四个 VC++ DLL。
- 用户提供的 Linux 云端合成对测用已知单元格匹配，v5 整行 266/288，数值 287/288，21 处单位错误，一处 11 误读为 1。v6 单位复读的结果不外推至 v5。本机使用自动找列，不沿用标注框，未复跑 24 页基准。
- 收紧日期判断及拆分符号的处理。无采样日期时保留 OCR 原值和单位并阻止确认，用户可补录或跳过。校验模型缓存内容，识别失败时保留原件和手工标记提示。

- Windows x64 开发安装包（历史路径：`p1/out/HealthDesk-P1-offline-x64.exe`，未在当前 Git 中保留） SHA-256 为 CC3CCE0531D6338A6FA8CCB983CC074E36BE4D5297A020CC785E1F4D6BD43CCB。已装 WebView2 的本机新目录安装返回 0，重复安装返回 11，安装后可执行文件和 DLL 哈希匹配。未签名，未在干净断网系统验证。安装包与本机截图均位于被忽略的输出目录。
- 附件 p1.png 原样嵌入单页 PDF，安装后的程序自动识别「上次在左、本次在右」样本，12 行中生成 10 条待核对候选。逐行对照项目、本次值和单位，9 条完全一致，1 条 U/L 误读成 1/n，显示低置信度 58%。另 2 条带不等号不生成候选，保留原件。日期留空，尝试直接确认被阻止，趋势仍为空。附件实测截图（历史路径：`p1/out/ocr-attachment.png`，未在当前 Git 中保留）。

### P1 第六个增量 · 离线 OCR 报告识别

2026-12-19　导入 PDF 时保留现有 PDF.js 文字层提取；仅当某页文字层读取失败、有效字符少于 12 个或缺少数字或文字才把该页渲染为 PNG 交给原生端 OCR。首版采用 [ocr.rs](p1/core/src/ocr.rs) 中的 rapidocr-core 0.3.1 + PP-OCRv5 Mobile 检测/识别（与试跑一致的 736 限边、0.3/0.5 阈值、1.6 unclip 与 4 线程 CPU 设置）和 RapidOCR 同款 PP-OCRv4 Mobile 方向分类器；ONNX Runtime 1.31 由 ort 预编译库静态链接，模型与字典用 `include_bytes!` 编入程序，首次识别释放到应用数据目录 `ocr-models`，运行时不联网。调试版 exe 需与 `DirectML.dll` 同目录（预编译 ONNX Runtime 的导入依赖，实际使用 CPUExecutionProvider）。[取模型脚本](p1/fetch-ocr-models.ps1) 按 SHA-256 下载四个文件到被忽略的 `p1/core/models/`，源码不含模型权重。

- [ocr.ts](p1/web/src/ocr.ts) 只依据明确表头（检验项目/项目、本次结果、上次结果、单位；允许换列与轻微倾斜）分列，按文字行位置归并成行，采样日期仅在有明确采样标签和唯一对应日期时采用；数值或单位缺失、本次列出现多个数字时跳过该行。保留识别到的原值与单位（仅去首尾空白），不换算、不猜测；带不等号的数值（如 <1、>4.23）沿用现有规则不生成候选，可手工标记。候选置信度取项目、本次值、单位三格识别分数的最小值，低于 0.90 标为低置信度；识别单位不在常见单位清单时标「单位待核对」（不改写原文）。
- [Reports.vue](p1/web/src/Reports.vue) 导入时显示扫描页识别进度；OCR 只产生待核对候选（与文字层候选合并，最多 500 条），人工确认前不进入趋势；核对列表与表单显示 OCR 置信度、低置信度、单位待核对与未识别到采样日期的提示，点击候选仍沿用原文锚点定位。OCR 失败时仍保存原件并提示手工标记。原生 [ocr_page](p1/core/src/main.rs) 命令在识别前后校验成员会话令牌，锁定或切换后迟到结果失效；OCR 服务不读取档案库。
- 测试：前端 [ocr.test.mjs](p1/web/tests/ocr.test.mjs) 覆盖换列/倾斜表头、原值单位保留、日期歧义、低置信度与单位待核对、文字层判定；原生 `ocr_reads_synthetic_scan_and_keeps_coordinates` 对 [合成低对比度扫描表](p0/fixtures/ocr-table.png) 跑通真实 OCR 并校验坐标与低置信度。本机对 [ocr-table.pdf](p0/fixtures/ocr-table.pdf)（1 页 12 行低对比度合成表）实测：Rust OCR + 前端聚合得到 10 条候选，8 条与标注完全一致，2 条单位误识别被低置信度/单位提示标出（1/n、1/6），2 条带不等号的行按现有规则跳过；只说明本样本，不构成准确率结论。
- 验证：前端单测 13/13；`npm run build`（vue-tsc --noEmit + vite build）通过，仍有主包超过 500 kB 提示；`cargo test --locked --offline --manifest-path p1/core/Cargo.toml` 原生 13/13（含无日期待核对、跳过、确认阻断与备份回读）；`cargo build --locked --offline` 产出约 73.6 MB 调试版 exe（含模型与静态 ONNX Runtime），复制 `HealthDesk-P1.exe` 与 `DirectML.dll` 到 p1/out。[桌面回归](p1/smoke.cjs) 通过（约 90 秒）：原有场景保留，新增导入 sample.pdf 得 3 条候选（文字层 1 + 扫描页 OCR 2）；导入低对比度扫描 PDF 后 ≥10 条待核对、0 条已确认，低置信度提示与原文定位，人工确认一条后仅该条进入趋势。见 低置信度提示（历史路径：`p1/out/ocr-low.png`，未在当前 Git 中保留） 与 确认后（历史路径：`p1/out/ocr-review.png`，未在当前 Git 中保留）。
- 局限：自动找表头/列只验证了本仓库合成版式，未用多院真实版式、扫描倾斜/旋转或红章阴影样本验收；多行单元格、跨页表与旋转文字未支持（可手工标记）；未在发布构建或 Windows 断网新环境测 OCR 耗时与安装；P1 尚无正式安装包，`DirectML.dll` 目前随 exe 同目录分发。下一步用获授权脱敏样本评估，再推进 CSV/XLSX、复查、就诊摘要与按范围导出。

### P1 修订补充 · 体检趋势分组回退与修订冲突刷新

2026-12-19　[体检趋势](p1/web/src/LabTrends.vue) 在所选分组因修订或作废而消失时回退到第一个可用分组，分组下拉不再被隐藏。报告修订[原生校验](p1/core/src/reports.rs) 在写入前区分状态冲突与字段问题：版本落后、操作标识冲突、未确认或已跳过行、对已作废结果修订或重复作废返回 `revisionConflict`；数值、日期、单位、原文页码或定位框不合法仍返回 `pdfInput`。日常记录与体检报告在冲突后自动调用新增的 `refresh_session` 重新读取当前成员数据、载入最新版本并重置编辑表单，不再要求重新登录；提示改为「这条记录已有更新，已载入最新版本。请核对后重试。」。

- [reports.ts](p1/web/src/reports.ts) 新增 `groupIndex` 并在 [reports.test.mjs](p1/web/tests/reports.test.mjs) 覆盖作废最后分组后的回退；[tests.rs](p1/core/src/tests.rs) 新增 `revision_errors_separate_state_from_input` 与 `refresh_replays_latest_state_for_the_active_session`，覆盖两类错误码、失败不写历史、刷新只接受当前会话令牌。
- 本轮未重装前端依赖（依赖未变）。`node --experimental-strip-types --test tests/*.test.mjs` 前端 7/7；`npm run build`（vue-tsc --noEmit + vite build）通过，仍有主包超过 500 kB 提示；`cargo test --locked --offline --manifest-path p1/core/Cargo.toml` 原生 11/11；`cargo build --locked --offline` 后复制调试版 `HealthDesk-P1.exe`（14:33 构建）。
- [桌面回归](p1/smoke.cjs) 通过，并新增双实例场景：第二实例使用同一合成测试目录和独立 WebView2 目录，经真实界面先修订日常记录，再修订体检结果；第一实例的旧草稿提交后分别自动显示 v5 / 118·76 与 v5 / 5.15。见 冲突刷新截图（历史路径：`p1/out/conflict-refreshed.png`，未在当前 Git 中保留）。体检趋势分组回退目前只有纯函数单测，未做桌面实测。

### P1 第五个增量 · 日常记录修订与恢复

2026-12-19　从最近动态、健康记录或趋势读数打开[记录详情](p1/web/src/DailyEditor.vue)。血压、心率、体重、血糖、体温均可修订数值、日期、时刻、适用的测量场景和备注。变更须注明原因。作废后从趋势、人体视图和最近动态移除，在「健康记录 → 已作废」打开并恢复最后有效版本。列表遵循截止日期和指标筛选。

- [原生服务](p1/core/src/daily.rs) 使用 v3 加密库，原始测量不变，按顺序追加版本。按记录校验预期版本、操作标识与状态。旧版成员库首次打开后升级，旧备份只读导入。旧程序不支持 v3，请先保留备份。修改日期或时刻时按当前设备时区计算偏移，未修改时保留原时区。
- [前端测试](p1/web/tests/changes.test.mjs) 覆盖同日重复记录、测量场景变化及小数精度。原生测试覆盖五类记录共 15 次变更、错误版本拒绝和加密备份恢复。

- 按下方命令完成依赖重装和两端构建，补充用例后重跑前端 6/6，原生 9/9。[桌面回归](p1/smoke.cjs) 通过血压修订、趋势与人体和最近动态联动、作废后空状态、从健康记录恢复及备份回读四个版本。另通过 16 组登录注册、16 组总览与 8 组报告检查。日常记录详情实测为中文合成血压，见 常规窗口（历史路径：`p1/out/daily-history.png`，未在当前 Git 中保留） 和 紧凑窗口（历史路径：`p1/out/daily-restored.png`，未在当前 Git 中保留），未覆盖全部指标的界面组合或系统原生缩放。

### P1 第四个增量 · 体检结果修订与恢复

2026-12-19　在[体检档案](p1/web/src/Reports.vue)点选已确认行，选择修订或作废，填写原因并确认。修订时逐字段展示前后值。作废结果退出趋势，可从档案列表打开原报告，选中作废行并恢复最后有效版本。版本历史保留原始确认、后续操作、时间、原因和各版读数，原 PDF、页码与矩形保持不变。

- [原生实现](p1/core/src/reports.rs) 在同一事务中校验预期版本、操作标识和状态转换，拒绝覆盖新版本、篡改原文定位或修订未确认行。旧报告按无修订历史读取。[趋势与核对页](p1/web/src/reports.ts) 共用当前版本，按最新有效日期、项目、单位与场景分组。
- 按下方复测命令重装依赖，前端 5/5、原生 8/8、类型检查及两端构建通过。[桌面回归](p1/smoke.cjs) 在合成数据上验证确认、修订、作废后移除趋势、恢复、跨成员隔离和备份回读。16 组登录注册、16 组总览、8 组恢复后报告检查通过，最后 8 组均验证四版历史和修订原因。见本机 版本历史截图（历史路径：`p1/out/versions-853-zh-light.png`，未在当前 Git 中保留）。
- 范围仅限已确认的体检结果。未保存的修订草稿离开页面后不保留。日常快速记录的修订、合并拆分和批次撤销尚待实现。自动化仍使用模拟逻辑视口。

### P1 第三个增量 · 本机账号与家庭成员

2026-12-19　启动 桌面开发版（历史路径：`p1/out/HealthDesk-P1.exe`，未在当前 Git 中保留） 先显示「登录 / 注册」。注册使用用户名和至少 10 个字符的密码，自动建立本人。进入成员列表后选择本人或添加家庭成员；工作台顶栏的成员姓名可返回列表。锁定或退出后需重新登录。

- [账号入口](p1/web/src/Gate.vue) 与[原生账号服务](p1/core/src/accounts.rs) 分离账号和成员。一个账号可以管理多位家人，个人记录、报告、趋势分开。快速记录、报告归属核实和备份均显示当前成员。成员管理令牌与健康数据会话分开，切换时旧会话失效。
- 本机数据在应用数据目录 accounts 下按账号区分。备份只包含当前成员，各成员须分别备份。登录后在「导入旧档案或恢复备份」选择来源，输入原口令并填写新成员称呼。旧数据只读复制，新成员不覆盖本人。跨机恢复时先注册本机账号，把原名 .hdb 放入其备份目录，刷新后导入。
- 暂无云端注册、密码找回、家庭成员独立登录或细粒度授权。当前账号持有人可以查看和管理全部所属成员。旧版共享目录的文件编号对已登录用户可见，内容需原口令。开发版仍仅推荐使用合成数据。
- 复测命令见下方。前端依赖重装、4/4 单测、类型检查、Vite 与 Rust 调试构建通过，原生 7/7 通过。[账号测试](p1/core/src/account_tests.rs) 覆盖重复注册、密码错误、跨账号拒绝、本人和家人隔离、过期令牌、重新登录、旧档案只读复制。

- [桌面回归](p1/smoke.cjs) 通过注册、进入本人、保存测量和报告、添加子女、验证空白记录、切回本人、备份、锁定、重启登录、刷新备份列表保留称呼、恢复到第三位成员。WebView2 验证登录与注册 16 组、双总览 16 组、恢复后的报告 8 组，使用 1440×900 和 853×480 逻辑视口、浅深色及中英文。合成截图见本机 p1/out/start.png、register.png、family.png。Windows 系统缩放仍待单独验证。

### P1 第二个增量 · 体检档案

2026-12-19　[体检档案](p1/web/src/Reports.vue) 支持核实所属档案、导入 PDF、逐页查看、缩放和点行定位。宽窗双栏，窄窗切换原文与核对。确认或跳过后保留行序，记录初始候选、最终决定和时间。未提交编辑仅在当前报告界面暂存，离开或锁定后清除。

- [文字表提取](p1/web/src/reports.ts) 仅适配带明确采样日期及项目、本次、上次、单位列的简单中文表格。上次值不入库。扫描件和未识别版式可保存原件，在原文点选或拖框手录。P1 尚未集成 OCR，不支持带不等号的数值入趋势。
- [体检趋势](p1/web/src/LabTrends.vue) 独立显示全部已确认采样日，按项目、单位及标本／方法／场景分组。点散点或下方读数返回报告页。重复原件按内容摘要拒绝，同日同项目另作提示。
- [原生存储](p1/core/src/reports.rs) 当前将 PDF 存为 SQLCipher 库内 BLOB，每份最多 8 MiB、40 页、500 行。校验原件摘要，备份使用一致快照，恢复时核对原文与元数据。旧档案首次解锁升级到 v2，旧备份只读恢复到新档案。旧版程序无法打开升级后的档案。大文件流式对象库、独立查看器权限隔离、完整修订和撤销仍待实现。
- 本轮按下方命令重新安装前端依赖，前端 4/4、Rust 5/5、类型检查及两端构建通过。新增[规则测试](p1/web/tests/reports.test.mjs)和[原生测试](p1/core/src/tests.rs)，覆盖分列、候选隔离、页内矩形、无效日期、重复确认、跨档案隔离、原件恢复及旧版兼容。
- [桌面测试](p1/smoke.cjs) 使用[合成 PDF](p0/fixtures/sample.pdf) 实测第一页本次 5.2 与上次 4.9 分离、未确认不入趋势、重复点行保留编辑、第二页拖框和日历补录、从读数回查两页、重启与备份恢复。WebView2 逻辑视口 1440×900、853×480 × 中英文 × 浅深色，共 16 组双总览和 8 组恢复后核对页通过。截图在本机 p1/out 下的 review.png、scan.png、source-compact.png 和 review-*.png。尚未实测 Windows 原生缩放。

### P1 首个开发版本

本机入口为 `p1/out/HealthDesk-P1.exe`，需要 WebView2。这是未签名的调试构建，仅使用合成数据试用。此增量原采用档案口令入口。现行入口和旧数据导入方式见上方第三个增量。

- 支持血压、心率、体重、血糖和体温快速记录。趋势保留原始精度，按场景分开，同日显示最新一条并可查其余读数，单点和缺测不补线。
- 趋势总览和人体总览平级切换，支持日历选截止日、7/30/90 天、4–5 张自选卡、部位关联、最近动态和明细。修复空状态切回有记录部位时图表容器被清空的问题。
- SQLCipher 档案隔离、锁定与超时检查、加密备份和恢复已有实现。前端仅保存界面偏好。数据库访问走原生命令。

### 2026-12-19 首个增量验证结果

| 层次 | 实测范围与结果 |
|---|---|
| P0 | Rust 2/2 通过。原合成 PDF 的 21 个字段与 3 个框一致。已有运行时的安装及重复安装检查通过，见[安装记录](p0/evidence/installed.json) |
| P1 前端 | 依赖重装、2/2 单测、Vue 类型检查及 Vite 构建通过。覆盖闰日、缺测、同日多次、场景与精度 |
| P1 原生 | Rust 3/3 通过，调试构建成功。包含锁定后旧令牌、错误口令、批量回滚、篡改和截断拒绝、原档案保留。负例会输出预期的 SQLCipher 校验错误 |
| P1 桌面 | [WebView2 自动化](p1/smoke.cjs) 在隔离临时目录通过空档案、快速保存、人体部位切换、加密备份、锁定、进程重启、查看原记录和恢复至第二个档案 |
| 布局 | 1440×900 与 853×480 逻辑视口 × 浅深色 × 中英文 × 双总览共 16 组，检查页面横向溢出、图表和读数，合成截图在本地 p1/out。修正英文日期混入中文月份，复测日期框及日历语言通过。此处未改变 Windows 系统缩放 |

### 复测方法

仓库根目录 PowerShell。本机工具缓存和环境脚本在忽略目录 `.p0` 下，使用 Node 24、Rust stable、MSVC、Perl 和已缓存依赖。其他机器按 [AGENTS.md](AGENTS.md) 配置工具链，用 npm 替代本机 npm-cli.js，并为桌面测试提供 playwright-core。

```powershell
. ./.p0/p1-env.ps1
cargo test --locked --offline --manifest-path p0/core/Cargo.toml --lib
powershell.exe -NoProfile -ExecutionPolicy Bypass -File p0/verify-install.ps1
powershell.exe -NoProfile -ExecutionPolicy Bypass -File p1/fetch-ocr-models.ps1
Set-Location p1/web
node ../../.p0/npm/package/bin/npm-cli.js ci --ignore-scripts --no-audit --no-fund --prefer-offline
node ../../.p0/npm/package/bin/npm-cli.js test
node ../../.p0/npm/package/bin/npm-cli.js run build
Set-Location ../..
cargo test --locked --offline --manifest-path p1/core/Cargo.toml
cargo build --locked --offline --manifest-path p1/core/Cargo.toml
New-Item -ItemType Directory -Force p1/out
Copy-Item .p0/target/debug/healthdesk.exe p1/out/HealthDesk-P1.exe
Copy-Item .p0/target/debug/DirectML.dll p1/out/DirectML.dll
node p1/smoke.cjs
```

### 剩余问题和下一步

1. [P2 七天跨模块回归](docs/07-P2七天跨模块回归.md)、恢复中断及档案隔离验证已完成。用户已确认干净 Windows 断网首装、便携恢复及上述原生人工验收通过。P3-1 下一项为 A1 原件模型与样本，接续 A2 原生加密存取。详见[近期执行顺序](#近期执行顺序)。
2. 按架构文档完善密钥分层和长时间自动锁屏实测。构建提示前端主包超过 500 kB，Lucide 依赖有弃用提示，待优化和迁移。
3. 原生缩放、键盘、减少动效及多院授权脱敏报告待专项验收。暂缓重新打包及既有 PDF 专项复测。未通过发行门槛。
4. 审查中记录的其余小项待处理：窗口跨越 1200 px 时侧栏折叠状态不更新、自选卡本地缓存未限制 4–6 张、注册或建库失败可能遗留临时文件。体检趋势分组回退待补桌面场景。
5. OCR 尚未在发布构建、Windows 断网新环境或正式安装包中验证耗时与分发；`DirectML.dll` 与调试版 exe 同目录。多行单元格、跨页表、旋转文字与带不等号结果仍需手工处理。

### 2026-12-20 · V2 独立交互原型（待审阅）

- [离线入口](design/v2/index.html) · [首屏截图](design/v2/preview.png)。参考 BoardUI 医疗档案页面，使用本地品牌、Lucide 和合成家庭档案，提供六卡总览、日期联动、提醒和记录表格。仅页面内存演示，未接入正式版。
- 在根目录运行 `$env:HD_PLAYWRIGHT=(Resolve-Path .p0/design-tools/playwright/package).Path; node design/v2/check.cjs`，Edge 1440×900、853×480 通过，覆盖浅深色、中英文、窄窗减少动态、周月切换、日期、提醒、筛选、新增和成员隔离。截图输出至独立临时目录。
- 等待视觉审阅。深色主题及部分动效为独立设计，未验证 Windows 原生缩放，未执行正式版构建或验收。

### 2026-12-20 · V2 总览和侧栏交互审阅

- [离线原型](design/v2/index.html) 以[趋势总览](design/v2/preview.png)为默认页，增加[人体总览](design/v2/body-preview.png)，保留活动概览。按桌面导航组织健康记录、体检档案、日历、睡眠、作息、病程、就诊、[用药与反应](design/v2/medication-preview.png)、运动和就诊摘要，附通知、偏好与备份演示。
- 根目录运行 `$env:HD_PLAYWRIGHT=(Resolve-Path .p0/design-tools/playwright/package).Path; node design/v2/check.cjs`，Edge 1440×900、853×480（减少动态）均通过。逐页检查中文浅色和英文深色，活动概览另测中文深色、英文浅色，覆盖数据点、部位、作废恢复、候选确认、日历跳转、作息与摘要预览等。无外部请求或脚本错误。
- 仅合成数据和内存交互，导入、备份和恢复为模拟，部分表单使用预设选项。下一步按审阅意见调整卡片和流程。未改动正式代码，未做 Windows 原生 DPI 或发布验收。

### 2026-12-20 · V2 三维人体及个人信息排版

- [独立原型](design/v2/index.html) 移除面包屑及头像，将[档案姓名](design/v2/activity-preview.png)放大并左对齐。按合成成员展示[女性模型](design/v2/body-preview.png)和[男性模型](design/v2/male-preview.png)，支持拖动、键盘及三方向旋转。体重、体温取最近读数，平均心率使用所选 7/30/90 天全部心率记录算术平均值，显示样本数。
- 根目录设置 $env:HD_PLAYWRIGHT=(Resolve-Path .p0/design-tools/playwright/package).Path 后运行 node design/v2/check.cjs，Edge 853×480 和 1440×900 回归通过。微调英文标签间距后另设 $env:HD_NARROW_ONLY=1 复测窄窗及标签不重叠断言通过。
- 两个模型均为示意外形，不依据个人体型重建。仅设计原型，待审阅，未运行 Windows 原生缩放或正式版验收。

### 2026-12-20 · 人体总览尺寸与标注原型

- [人体标距](design/v2/body-preview.png)、[男性示例](design/v2/male-preview.png)、[编辑尺寸后侧面](design/v2/side-preview.png)、[健康指标](design/v2/indicators-preview.png)。细化三维体表、服装及光照。按成员性别、身高、最近体重和独立合成围度调整模型。分开显示尺寸与健康指标，随转角更新标记和连线。
- 根目录设置 $env:HD_PLAYWRIGHT=(Resolve-Path .p0/design-tools/playwright/package).Path 后执行 node design/v2/check.cjs，Edge 853×480 减少动态和 1440×900 通过。新增尺寸编辑、轮廓改变、成员隔离、旋转和标签边界检查。
- 尺寸与比例仅作视觉演示，极端输入限制外形缩放，不具备人体测量精度。等待设计审阅，未动正式版或真实档案，未测 Windows 原生缩放。

### 2026-12-20 · V2 人体虚线视图
- [人体标距](design/v2/body-preview.png)和[指标视图](design/v2/indicators-preview.png)改用透明三维虚线，移除实体着色。保留旋转、成员体型和动态标注。
- 设置 $env:HD_PLAYWRIGHT=(Resolve-Path .p0/design-tools/playwright/package).Path 后执行 node design/v2/check.cjs，Edge 853×480 和 1440×900 均通过。待视觉审阅，仅原型，未测原生缩放。

## 2026-12-26 · Q-C 第二批专项修补与 Windows 补验（候选）
- Q4 就诊确认和动态焦点、Q6 病程回拨排序、Q7 无写入 auth 省一次尾读、Q8 实际 OCR 二进制门禁，合并源 171b32d。Windows 前端399/399、构建、27/27 工程契约（CRLF 仅测试修复）、12 套 Chromium（云6、本机6）、实际原生窗口/病程/睡眠/运动/D5 5/5。详见 [第二批专项](docs/quality/qa-second-batch.md)。
- Q7 同机旧新性能各一轮 10 次启动/30 次检索与详情，返回焦点 P50 117.63→116.13ms（非明显改善），真实客户区890×482，证据保留；Q-B 十页 OCR 90/90（13需核）与 NSIS 版本探针补记。未宣布全部48高层验收、生产开放或最终9.5。main/日用版未改变。

## 源码开源许可 Apache-2.0（2026-12-26）

项目所有者确认原创源码 Apache-2.0（当前自身仅小规模非商业测试）。标准 [LICENSE](LICENSE)、[NOTICE](NOTICE)、[第三方许可索引](THIRD-PARTY-NOTICES.md) 与 [分发审查](docs/35-开源许可与分发审查.md) 分别保留适用范围、原许可证及尚待审批事项。不得将源码许可延伸为品牌/第三方数据、医学参考资料、真实档案、凭据、供应商或运行时分发授权。新增依赖需核验版本许可证和原始通知；实际发行时补全精确成分/许可包，未审批不标正式发布。只改许可文档，不影响冻结产品源码。

## 2026-12-26 主线资料归档与最终 CI 状态

- 跨分支扫描发现基准 main 10 个无同名资料路径：医学参考 3 个旧编号内容已在 16–18 同步；撤权历史 checkpoint 1 份归档；许可候选的 6 个新资料路径待并入。详见 [专项复核](docs/36-主线资料归档专项复核.md)。
- 最终 CI [51934571794](https://github.com/ybochuan/HealthDesk/actions/runs/51934571794) 前端与默认原生 671+54 通过（4 ignored）；P4 network 155/156，Windows member keyed loopback 返回 storage.failed，后续组合构建/Release 未运行。整合产品不宣称 CI 全绿，保留 main 与独立文档候选，待另行收尾。
