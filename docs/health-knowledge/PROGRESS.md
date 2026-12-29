# 健康知识库本地候选进度 · 2026-12-30

## HK4 第六批 · 2026-12-30

基线 24f5de88952678de64ee3141cc8c78209fa2ed05，内容提交 67ba255c8a93c33a41d3766684a001abd6ee9c74。冻结 631b329 两份方案未改。[稿件](hk4/sixth.json) · [医学和许可复核](hk4/sixth-review.md)。

- 092–103、119–122 共 16 个指标方向，另有 4 篇常识，40 段中英对照，13 页来源。第六批规范摘要 f687f25c35b14045c0eb5e3782e9dfe046362e6324f57a2853ee7ba82440d8b9。独立审核通过 0，未打包。
- python -B -m unittest discover -s docs/health-knowledge/hk4 新增 4 项先因无第六批入口失败，补齐来源范围和历史汇总后 34/34。python -B docs/health-knowledge/hk4/audit.py --batch 6 --sheet 输出 20 个问题、40 个段落摘要。
- python -B docs/health-knowledge/hk4/audit.py --summary 得到现用 136 篇、272 段、94 个来源，指标覆盖 71/144，疾病与预防 38 篇。加 --batch 4 或 --batch 5 分别复现 96 篇含 7 篇受限引用、116 篇含 0 篇受限引用。后者仍需独立审核。
- python -B -m unittest discover -s p1/core/medical-reference 通过 17/17。python -B p1/core/medical-reference/build.py --check 维持 33 指标、34 来源。knowledge.candidate 两包 SHA-256 与首批相同。
- p1/web 下 node --test hk2/catalog.test.mjs tests/medical-reference-view.test.mjs 通过 8/8。配置 ANDROID_HOME 后 python -B mobile/hk3/verify_apk.py 校验既有 5b85ddce 开头 APK 通过。未重跑 WebView2、设备或全量 CI，未使用真实资料、安装、合并或推送。
- 下一步优先复核感染标志物语境与 2012 年 FGA 功能摘要，再扩充运动训练、营养与睡眠心理基础。首批 2 页日期、旧库 5 段和 2 条规则、ADA 与 AUA/SUFU 全文仍待核。

## HK4 第五批 · 2026-12-30

基线 83c77dedf9669e02bc1d525066a75d6f22480e54，内容提交 9266120800c2968b58a74006bba4faabba902a8f。冻结 631b329 的两份方案未改。[稿件与修订](hk4/fifth.json) · [逐项复核依据](hk4/fifth-review.md)。

- 内分泌、甲状腺、贫血及营养代谢新增 13 个指标方向和 7 篇检查常识。第四批 7 篇受限稿沿用原 ID 单独修订，12 段改用三篇标注 CC BY 4.0 的文献，原稿保留。五批去重 116 篇、232 段、81 个现用来源，含历史共 84 个。指标 55/144 个候选方向，疾病与预防 34 篇。独立审核通过 0，未打包。
- python -B -m unittest discover -s docs/health-knowledge/hk4 先新增 4 项因无第五批入口失败，完成修订集合、出处许可及累计去重验证后 30/30。python -B docs/health-knowledge/hk4/audit.py --batch 5 --sheet 输出 27 项医学问题及 54 个段落摘要。第五批规范摘要 d9ccf053436ae54d3cdeb3c5e6b7c96ccca7adff8eb4e996c8f96f934e5d56ae，前四批不变。
- python -B -m unittest discover -s p1/core/medical-reference 通过 17/17。python -B p1/core/medical-reference/build.py --check 保留 33 指标、34 来源。knowledge.candidate 两包 SHA-256 与首批相同。
- p1/web 下 node --test hk2/catalog.test.mjs tests/medical-reference-view.test.mjs 通过 8/8。配置 ANDROID_HOME 后 python -B mobile/hk3/verify_apk.py 复核既有 5b85ddce 开头的 APK 通过。未重跑 WebView2、设备或全量 CI。未使用真实资料，未安装、合并或推送。
- 后续逐稿核对医学、署名与许可，先处理 7 篇替代稿。首批两页日期、旧库 5 段和 2 条规则、ADA 及 AUA/SUFU 全文仍待核。下一批可扩展炎症、免疫和凝血检验基础。

## HK4 第四批 · 2026-12-30

基线 44e6bb3cba78a8e613b057daeab593f4a57b9368，内容提交 87e999e8ca340ea56ea697888063eaf65ff68f2e。冻结 631b329 的两份方案未变。[第四批原稿](hk4/fourth.json) · [医学及许可复核](hk4/fourth-review.md)。

- 本批尿液检验 7 篇、肝胆 5 篇、血脂与心血管 8 篇，40 段双语稿，15 页资料。累计 96 篇、192 段、68 个不同来源页。覆盖指标 42/144 个候选方向，疾病与预防 27 篇。独立审核通过 0。第四批摘要 abac6d11e88df625d325d20d960196039fea194f9beb1f5e55908d3414e9c2dc，前三批摘要不变。
- python -B -m unittest discover -s docs/health-knowledge/hk4 新增 5 项先因第四批入口缺失失败，完成权限范围与提示测试后 25/25。python -B docs/health-knowledge/hk4/audit.py --batch 4 --sheet 生成 20 项医学问题和 40 个段落摘要。受限来源 7 篇逐一标明。
- python -B -m unittest discover -s p1/core/medical-reference 通过 17/17。python -B p1/core/medical-reference/build.py --check 保留 33 指标、34 来源。knowledge.candidate 两包重算 SHA-256 与第一批记录相同。
- p1/web 下 node --test hk2/catalog.test.mjs tests/medical-reference-view.test.mjs 通过 8/8。设置 ANDROID_HOME 后 python -B mobile/hk3/verify_apk.py 校验既有 5b85ddce 开头的 APK 通过。未重跑设备、WebView2 或全量 CI。仅编辑目录和进度，无真实资料、入包、安装、合并或推送。
- 下一步优先查找 7 篇受限条目的可用替代来源，复核 AUA/SUFU、ADA 全文及地区适用性，补齐医学和版权签核。旧库 5 段、2 条规则与首批 2 页日期仍待核。

## HK4 第三批 · 2026-12-30

基线 8a9400250bfb7a0d3bc8725ecb4d835de9e321df，内容提交 0bf344fe97bbb5c9090f4c5cfc4efa83b33edecf。冻结 631b329 的两份方案无差异。[原稿与来源](hk4/third.json) · [医学复核清单及许可定位](hk4/third-review.md)。

- 12 个指标方向和 8 篇检查、筛查常识，40 段中英对照，14 个来源页。累计 76 篇、152 段、去重 53 页，30/144 个指标候选方向、19 篇疾病与预防常识。每篇附独立待核问题。第三批规范摘要 15e8bdd2dc6f46916085719e7432a46936294aa39e6931388fe3fc1b3e333d97。独立医学、编辑、双语及权利签核均未完成，新增通过 0，未打包。
- python -B -m unittest discover -s docs/health-knowledge/hk4 新增 4 项先因缺第三批入口失败，补齐跨批冲突、日期精度、许可及审核校验后 19/19。python -B docs/health-knowledge/hk4/audit.py --batch 3 --sheet 生成 20 个复核问题及 40 个段落摘要。
- python -B -m unittest discover -s p1/core/medical-reference 通过 17/17。python -B p1/core/medical-reference/build.py --check 保留 33 指标、34 来源。knowledge.candidate 两包重算 SHA-256 与首批记录一致。
- p1/web 下 node --test hk2/catalog.test.mjs tests/medical-reference-view.test.mjs 通过 8/8。配置 ANDROID_HOME 后 python -B mobile/hk3/verify_apk.py 复核既有 5b85ddce 开头的 APK 通过。未重跑 WebView2、模拟器、真机或远端 CI。未接成员记录，无真实资料、合并、推送或安装。
- 下一步先补核 ADA 原文、地区适用性及专业签核，继续尿沉渣与检验方法选题。首批 2 页日期、旧库 5 段及 2 条规则仍待核。

## HK4 第二批 · 2026-12-29

基线 30ae7cb16277c7729fe85cbcbdef3dc521119f6b，内容提交 0f322886f0ca70f18424cd6c8fec7b5a9c3c9ffc。冻结 631b329 的两份方案未变。[稿件及逐段证据](hk4/second.json) · [政策链接、限制与复核操作](hk4/README.md)。

- 本批 12 篇血液检验、8 篇预防与用药常识，共 40 段双语稿、14 个有日期的来源页。两批累计 56 篇、112 段，来源去重 39 页。指标选题覆盖 18/144，疾病与预防 11 篇。AI 辅助起草，独立审核通过 0。仅编辑目录，无产品接入或真实数据。
- 首批补 8 个日期、NHLBI 与 OWH 政策入口和 FDA、CDC 具体限制。首批正文未改，因元数据更新，第一批规范摘要改为 ed6516055a266c264dd2bbc83127101ae4984eac9c80293ef51a04b7cff25854。第二批 b015e988b9f3adc9aa206c35958e986f31b8428616d60b4cc110548b801ad041。
- python -B -m unittest discover -s docs/health-knowledge/hk4 首轮新增 4 项因缺第二批读取而失败，完成跨批冲突、审核状态、日期及声明校验后 13/13。python -B docs/health-knowledge/hk4/audit.py --batch 2 --sheet 输出 40 个段落摘要。
- python -B -m unittest discover -s p1/core/medical-reference 通过 17/17。python -B p1/core/medical-reference/build.py --check 保留 33 指标、34 来源。knowledge.candidate 两包重算 SHA-256 与下方首批记录一致。
- p1/web 下 node --test hk2/catalog.test.mjs tests/medical-reference-view.test.mjs 通过 8/8。设置 ANDROID_HOME 后 python -B mobile/hk3/verify_apk.py 校验既有 5b85ddce 开头的 APK 通过。未重跑设备、WebView2 或远端 CI，未合并推送。
- 下一步继续核查 FDA 标签说明、WHO 工作定义页的日期和逐稿许可，独立复核医学与双语表述。优先补尿液检验及筛查常识。旧库 5 段和 2 条规则的未决项不变。

## HK4 第一批成人科普初稿 · 2026-12-29

冻结方案 631b329763b433a45a829c97a284ad6aedf2333f，两份方案文件无差异。候选基线 5bdc4c1562e9afed5f5d090887a3d974878e830e，稿件与校验器 4f8c2c4f0f7ef5cef5bf8934a7e1c503c23bcaed。[编辑说明与待查清单](hk4/README.md) · [逐段稿件与来源](hk4/drafts.json)。

八域 36 篇双语初稿共 72 段、26 个来源页。指标 6 个方向，成人性健康 18 篇覆盖 12 组。独立编辑、医学、双语、权利审核均待办，新增通过 0。未接应用、检索、成员记录或更新包。无真实资料、安装、合并、推送或远端 CI。

### 本轮本地验证

- python -B -m unittest discover -s docs/health-knowledge/hk4 先因缺 audit 模块失败，追加审阅单边界测试时 0/36 失败，实施后 7/7。覆盖缺译文、来源或定位、跨域错配、重复、审核冒认及版本漂移。
- python -B docs/health-knowledge/hk4/audit.py --sheet 输出 72 个段落摘要，原稿批次规范 SHA-256 为 3c56a4026f54dd61529cbb630bf4faab057466d3f2735115563362be702903ac。
- python -B -m unittest discover -s p1/core/medical-reference 通过 17/17。python -B p1/core/medical-reference/build.py --check 保持 33 指标、34 来源。对 knowledge.candidate(sample=False/True) 分别计算 SHA-256，基础包 c4496e67c2348126ccda8020243a6a1cdbdb0ebc67b051b8f29a89d5d81de901，合成包 ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a，与 HK1 一致。
- p1/web 下 node --test hk2/catalog.test.mjs tests/medical-reference-view.test.mjs 通过 8/8。配置 ANDROID_HOME 后 python -B mobile/hk3/verify_apk.py 复核已有 debug APK 5b85ddce170898c12a2c5e0abd07bffa61396f86ad800cb7fe7cc8b2a33039b5 通过。未重建或重跑 WebView2、模拟器、真机与全量 CI。

下一批先补齐 10 页日期和逐页许可证据，按摘要送独立审核，优先检验通识和指标。继续核对旧库 5 段权利及 2 条规则原表，保持隔离。八域数量目标和发布门禁均未达成。

## HK3 Android 16 独立离线阅读候选 · 2026-12-29

基线 e31a9da1b2a31c30504dc945681dbe86500e0b06，工程提交 88d3e44841a525212c492c5c26ed68597bc76dac。独立目录 [mobile/hk3](../../mobile/hk3/README.md)，独立包 org.healthdesk.hk3，三 SDK 均为 36。未注册到 mobile/android，未触碰 H8/H9、运动工作台、日用安装或 CI。无真实资料与个人设备参与。

### 范围与校验

- [原生只读层](../../mobile/hk3/src/main/kotlin/org/healthdesk/hk3/Catalog.kt) 在读取 SQLite 前限定 16 MiB 和固定 SHA-256，核对包族、application_id、schema、版本、序号、最低读者和 profile。实际 APK 中的 synthetic 与 HK2 用的 HK1 合成包完全相同，engineering 与 HK1 基础包完全相同。只在应用私有临时目录打开公共库。无外部包导入或自动下载。
- [Compose 阅读器](../../mobile/hk3/src/main/kotlin/org/healthdesk/hk3/ReaderActivity.kt) 支持八域目录、离线中英文及别名检索、明暗主题、单栏与双栏、正文及关联来源、返回目录保留位置。33 个指标 ID、34 个来源、88 段既有待审内容及 1 段合成 FAQ。两项权利待查指标的五段正文不展示、不检索。底层原始工程包仍含待审材料，不得分发。新增医学审核通过数为 0。
- 未接成员、私密记录、医学比较、Health Connect 或联网。应用不保存阅读历史，停止时重建阅读状态，活动重建不恢复输入。FLAG_SECURE、排除最近任务、关闭自动填充、内容捕获和备份。仅保存本机样包选择与撤回状态，测试结束还原专属夹具。未认证第三方键盘和厂商系统行为。
- 模拟单包撤回后必须明确选择基础包，整版撤回后两包均拒绝，状态跨 Activity 重建。两者同属版本 1，本轮只验内置固定包，不覆盖生产签名、跨版本降级、权威撤回源、磁盘写失败或断电恢复。

### 最终构件与复验

详见[环境、命令及设备约束](../../mobile/hk3/README.md)。依赖图初次解析到未核验的旧模块，改为沿用冻结 app 的版本约束并独立锁定。复用原验证清单，未关闭校验。SDK 工具提示 XML 版本差异，实测 API 和页大小以设备回读为准。

| 项目 | 实测 |
|---|---|
| gradle --offline --no-daemon --max-workers=2 --dependency-verification=strict testDebugUnitTest assembleDebug assembleDebugAndroidTest | 构建成功，JVM 3/3。tasks --all 无 assembleRelease、bundleRelease 或 installRelease |
| python -B verify_apk.py | 实际 APK 两份 SQLite 指纹、SDK、包名、Debug、Launcher、无额外原生库和权限集合通过。仅 AndroidX 自身签名级接收器权限 |
| python -B -m unittest discover -s p1/core/medical-reference | 17/17 |
| node --test hk2/catalog.test.mjs tests/medical-reference-view.test.mjs | 在 p1/web 运行，8/8 |

| 构件 | SHA-256 |
|---|---|
| Debug APK | 5b85ddce170898c12a2c5e0abd07bffa61396f86ad800cb7fe7cc8b2a33039b5 |
| 仪器 APK | faa665d00d7c085b3c1d77813ff6d23d5a9cbcdab723d1ab30c0985628d3ebc1 |
| synthetic.sqlite | ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a |
| engineering.sqlite | c4496e67c2348126ccda8020243a6a1cdbdb0ebc67b051b8f29a89d5d81de901 |

### API 36 x86_64 模拟器最终矩阵

专用 HK3Fold4 和 HK3Phone16 串行运行，逐次绑定序列号和 AVD 名称，getconf PAGE_SIZE 实测 4096 / 16384，飞行模式 1、Wi-Fi 0。最终同一对 APK 在九组场景共通过 51 次测试执行。常规组为同七项重跑，分屏为同一专项两次，未将重复计数作独立用例。日志仅在本机 .p0/hk3-r3-*.log 与 .p0/hk3-16r2-*.log，未入仓。测试后均关闭本次 AVD。

| 页大小 | 形态与实际尺寸 | 布局 | 通过 |
|---|---|---|---|
| 4KB | 展开 1768×2208 和横屏 2208×1768 | 双栏 | 各 7/7 |
| 4KB | CLOSED 加 884×2208 外屏尺寸覆盖，字号 100% 和 200% | 单栏 | 各 7/7 |
| 4KB | Android 系统设置作为相邻窗口，左右分屏和上下分屏 | 左右单栏、上下双栏 | 各 1/1 |
| 16KB | 手机 1080×2400，字号 100% 和 200% | 单栏 | 各 7/7 |
| 16KB | 手机横屏 2400×1080 | 双栏 | 7/7 |

- [原生包测试](../../mobile/hk3/src/androidTest/kotlin/org/healthdesk/hk3/CatalogTest.kt) 核对两份包的相同指标、引用、五段排除、检索和损坏/错包拒绝。[界面测试](../../mobile/hk3/src/androidTest/kotlin/org/healthdesk/hk3/ReaderTest.kt) 核对尺寸、字号、明暗及语言切换、来源、隐藏和重建、撤回、明确回退、真实 IME 可见与收起、分屏和返回列表。
- 首轮搜索提示被计入输入值、固定工具栏不可滚动，已改查 EditableText 和可见性。16KB 首轮 IME 动画期间 Compose 测试读取语义树发生并发错误，现等待可见高度稳定并通过 Android 发送按键。手机启动器未落实横屏的失败保留，最终固定到用户指定方向并核实窗口。分屏等待系统实际完成布局，按可用宽度断言。仅凭 CLOSED 姿态时窗口仍为 1768×2208，最终用 wm size 设置 AVD 声明的外屏区域并核对实际窗口。未证明硬件自动切屏。
- 未验 ARM64 实机、OPPO Find N6 物理铰链、TalkBack、真实系统锁屏或完整成员切换。下一阶段 HK4 优先做逐段出处、授权、双语和独立临床审阅，沿用两条规则、五段权利和 93 段待审台账。生产更新、正式发行及个人记录深链仍独立关闭。

## HK2 桌面阅读候选

工程提交 e8e0d65ffa9f9cf018ff97ac801824bea00ce025，基于 dea1899688fc4efdd7f073f9a29f1cb649638402。独立分支 candidate/hk01-631b329。已验独立 Vue 页面、Edge 与真实 WebView2 控件。正式 Tauri 接入、物理系统行为和内容审定继续单列。

[阅读器](../../p1/web/hk2/Reader.vue) 和 [构建投影](../../p1/web/hk2/project.py) 仅由独立入口构建，产物留在候选工作树的 .p0/hk2/index.html。沿用 HK1 合成包 ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a，编译时逐字节核对与只读投影。应用入口、Rust 命令、报告对照、V1 更新和原目录保持原样。没有运行时任意文件加载或生产发行路径。

- 八域首页，33 个原 ID、9 个指标子类、34 个来源、1 个双语合成 FAQ。六个未有正文的领域禁用并标明筹备。既有 88 段仅在本地工程候选展示，待查权利的 5 段及规则值不投影。来源为指标级关联。内容审核新增通过 0。
- 本地查询支持中英文、别名、部分拼音，按类别、类型、来源和审核状态筛选。切换字号、明暗和中英文，章节定位、来源详情、失败重选、Esc 返回列表并恢复焦点。旧资料没有完整地区和逐项修订日期，未猜测补齐。
- 页面不接成员或私密域，不保存查询。页面隐藏清空阅读上下文。实测发现中文组词期间仅清空 Vue 状态会残留输入，已同时清空原生输入框并重建控件。合成宿主事件验证重置、一次详情失败、撤回和过期结果。真实系统锁屏、切人、原生版本通知仍须在实际接入时复核。
- 来源复查补记，原 HK1 台账保留。可从 [NHS England 原网页索引](https://www.england.nhs.uk/long-read/how-to-record-your-weight/) 核题名和主题。[睡眠第 39 项](https://www.nhc.gov.cn/xcs/c100123/202404/c30d31cb877749ce94ce23d2c55ad973/files/1733220375762_77083.pdf#page=33) 对应[征求意见稿页面](https://www.nhc.gov.cn/xcs/c100123/202404/c30d31cb877749ce94ce23d2c55ad973.shtml)，已在来源详情提示。此次仅据公开索引核查，未确认正式版本或许可。两条糖尿病规则、五段权利、93 段精确出处和独立临床审阅仍未结案。

### 复跑与证据

在 p1/web 执行前六条。Node 24.22.3，Python 3.14.11，SQLite 3.50.4。npm 通过本机 npm-cli.js 调用，使用已有离线缓存。浏览器脚本使用环境变量 HEALTHDESK_PLAYWRIGHT 指向本机 Playwright 包目录。SDK 使用本机微软 WebView2 .NET 程序集 1.0.2535.41 和 x64 loader，未复制入库。

| 命令 | 结果 |
|---|---|
| npm ci --offline --no-audit --no-fund | 90 包，已有 lucide-vue-next 弃用提示 |
| npm run build | 原 Web 类型和构建通过，有大分块提示 |
| node node_modules/vue-tsc/bin/vue-tsc.js -p hk2/tsconfig.json --noEmit | 独立候选类型检查通过 |
| node hk2/build.mjs | 独立离线页面构建通过，app.js SHA-256 为 03f6408c1f194a15ba4dd53ce1456cf94a68d38f3d5ab8b5c6c53782407467de |
| node --test hk2/catalog.test.mjs tests/medical-reference-view.test.mjs | 8/8，HK2 两项和原契约六项 |
| node hk2/browser.mjs | Edge 6/6，1920×1080、1440×900、1280×720、853×480、640×360、426×240。浅中、深英、放大、筛选、焦点、错误及隐私回归，页面请求仅本地文件 |
| pwsh -NoProfile -STA -File p1/web/hk2/webview.ps1 -Sdk $Sdk | 仓库根运行，实际用 PowerShell 7 STA 直接调用脚本，WebView2 159.0.4402.78 通过 5/5 |
| node p1/web/tests/medical-reference.browser.cjs | 仓库根运行，旧入口、报告回查等合成 IPC 6/6 |
| node p1/web/tests/medical-reference-focus.browser.cjs | 原焦点、窄窗与更新状态通过 |
| python -B -m unittest discover -s p1/core/medical-reference | 17/17 |
| python -B p1/core/medical-reference/build.py --check | V1 逻辑一致 |

[WebView2 实测脚本](../../p1/web/hk2/webview.ps1) 用独立临时用户数据目录、透明且不激活的 WinForms 宿主。Windows PowerShell 脚本策略阻止首次启动，切到现有 PowerShell 7 STA，无系统策略变更。SDK 缺少无参构造函数，已显式传参。窗体原被限到 1711×941，改为直接设置控件尺寸并断言实际视口。最终 100% CSS 视口为 1920×1080、1440×900、1280×720、853×480。另测宿主 1280×720 页面缩放 200%，实得 640×360、DPR 2。实测详情失败和焦点恢复、来源展开、双语主题、隐私重置、FAQ、拼音、撤回清屏。结束后本候选 WebView2 进程为 0。没有验证 Windows 物理 DPI、屏幕阅读器、真实 Win+L 或完整 Tauri 生命周期。

下一阶段按 HK3 独立复用精确包与样例，避开 H8/H9 验收。HK4 内容准入、HK5 正式签名更新、HK6 业务深链均未开放。未触发远端 CI、设备验收或日用安装。

## HK0–HK1 本地候选进度 · 2026-12-29

冻结方案和源码 631b329763b433a45a829c97a284ad6aedf2333f，工程提交 70f337a78f34c66968c12af3ad7de841a0a5e1d6。分支 candidate/hk01-631b329。只做离线工程验证，新增审核通过内容 0。无安装、推送或远程 CI。

## HK0 兼容快照

- [原目录](../../p1/core/medical-reference/catalog.json) 按 Git LF 计算 SHA-256 为 0717f2fa177689fb31b109765edd88311695e40567c69e43d0ee1537c4b2e8d3。内置 V1 SQLite 为 6c1aa909901f318d3d5214931f16252056007c05b2775766e01ef499f0ea4d08。目录、内置库、编译器、Rust 读者和 IPC 均未修改。33 个指标、34 个来源、9 个旧分类、93 段、10 条 informational。原字段与原单位按完整 payload 核对。
- [旧证据](../quality/medical-reference-source-audit-20261229.md) 只支持 9 项初核、8 条核心表项匹配。程序锁定目录与证据文件指纹，逐项校验来源和规则哈希。规则不自动比较。[糖尿病指南](https://rs.yiigle.com/cmaid/1525739) 复查仍限试读，两项待有权原文。未依据其他地区科普补值。
- [MedlinePlus 使用说明](https://medlineplus.gov/about/using/usingcontent/) 需按材料区分权利。urine-sg:1–3 与 temp:1–2 仅有指标级关联，保留原 V1 和工程对照，V2 不索引这两项正文。体温部位可进一步对照 [NHS](https://www.nhs.uk/symptoms/fever-in-adults/)，尚未完成逐句替代或授权。其余 88 段亦待核。93 段精确出处和临床审阅均未签认，全部来源禁止分发。
- 本轮另查 25 个目录链接，仅记录可见题名 23 个、未核实 2 个。题名不能证明正文、日期、临床适用性或复用许可。原链接和 ID 不改。见文末逐项台账。

## HK1 本地包约定

[生成与只读查询](../../p1/core/medical-reference/knowledge.py) 中 compile_pair 在全新临时目录生成旧三表投影并返回 V2 字节。V2 使用独立 application_id 0x48444B32、user_version 2、healthdesk.hk.local、最低读者 2、版本和序号 1。仅本地工程档。16 MiB 上限和旧目录 4096 条上限保留。只接受相同工具链从固定输入重编的逐字节相同包，比较在 SQLite 解析前完成。跨 SQLite 版本可能拒收。未实现外部分发包签名、撤回和防回退，不接更新器。

- categories 八域，entries 按 ID 保留 legacy 与修订指纹，sections 有位置、段落指纹、审核状态与可空的已确认定位、临床审核人。entry_sources 为候选关联，rules 单独保留原证据。sources 保留原出版者、版本、定位、证据与禁止分发状态。未确认来源等级和授权范围不推断。
- lookup 固定中英文标题、别名、部分拼音和可检索段落。NFKC 只用于发现，参数绑定 instr，按 ID 稳定分页，每页最多 50。无账户、路径或 SQL 查询参数，无查询历史、联网、日志或私密记录读写。锁屏与切人时清理客户端状态仍待双端验证。
- [双端共用样例](../../p1/core/medical-reference/hk-sample.json) 仅在 candidate(sample=True) 和 open_candidate(..., sample=True) 同时显式选择时可用。按 sexual / faq 搜索“样例”应仅返回 demo-privacy，关联 bp 和 nlm-results 仅测试外键。默认包不含此项。正文仅支持纯文本合成样例，尚无正式文章准入。
- topics() 从锁定附录提取 144 个指标方向、9 组医学常识、12 组性健康。均为 proposed，未进入检索包。复合方向仍需分解和核对单位、标本、方法及设备语义，方向 ID 不用作临床指标 ID。

## 本轮实测

在 p1/core/medical-reference 运行，Python 3.14.11、SQLite 3.50.4、Node 24.22.3。原 11 项首次发现 Windows 路径和 CRLF 两个测试问题，改用标准文件 URI 和 Git LF 指纹后重跑通过。新测试先确认缺模块、索引、审核字段、队列与样例失败，再逐步实现。

| 命令 | 结果 |
|---|---|
| python -B build.py --check | V1 逻辑一致 |
| python -B -m unittest discover | 17/17，含旧 11 和新增 6，覆盖误投、破损、超限、附加对象、篡改、审核冒充、注入文本、未知字段、外键、分页与只读 |
| python -B check_hk_reader.py | 6/6，临时 crate 离线单任务，直接复制原读者，核对 33 项摘要及详情并拒绝 V2。需 MSVC、Rust 和缓存依赖，使用 rusqlite bundled SQLite，未构建完整 SQLCipher/Tauri |
| node --test ../../web/tests/medical-reference-view.test.mjs | 6/6，旧前端契约 |

默认 V2 与合成 V2 均 376832 字节。SHA-256 分别为 c4496e67c2348126ccda8020243a6a1cdbdb0ebc67b051b8f29a89d5d81de901、ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a。未提交数据库。

## 后续门槛

先核两条原表、五段权利和全部出处，补独立临床、双语、授权与撤回证据。进入 HK2/HK3 前核双端真实读取、过期查询隔离和隐私清理。正式更新另验签名、撤回、回退、断电及失败保全。未运行 Windows 或 Android 验收，未接真实健康数据。

## 新增链接核对台账

| 目录来源 | 页面题名或阻塞 |
|---|---|
| [aha-home-bp](https://www.heart.org/en/health-topics/high-blood-pressure/understanding-blood-pressure-readings/monitoring-your-blood-pressure-at-home) | Home Blood Pressure Monitoring ／ American Heart Association |
| [nlm-lipid](https://medlineplus.gov/lab-tests/cholesterol-levels/) | Cholesterol Levels: MedlinePlus Medical Test |
| [nlm-tg](https://medlineplus.gov/lab-tests/triglycerides-test/) | Triglycerides Test: MedlinePlus Medical Test |
| [nlm-plt](https://medlineplus.gov/lab-tests/platelet-tests/) | Platelet Tests: MedlinePlus Medical Test |
| [nlm-liver](https://medlineplus.gov/lab-tests/liver-function-tests/) | Liver Function Tests: MedlinePlus Medical Test |
| [nlm-alt](https://medlineplus.gov/lab-tests/alt-blood-test/) | ALT Blood Test: MedlinePlus Medical Test |
| [nlm-ast](https://medlineplus.gov/lab-tests/ast-test/) | AST Test: MedlinePlus Medical Test |
| [nlm-ggt](https://medlineplus.gov/lab-tests/gamma-glutamyl-transferase-ggt-test/) | Gamma-glutamyl Transferase (GGT) Test: MedlinePlus Medical Test |
| [nlm-creatinine](https://medlineplus.gov/lab-tests/creatinine-test/) | Creatinine Test: MedlinePlus Medical Test |
| [niddk-egfr](https://www.niddk.nih.gov/research-funding/research-programs/kidney-clinical-research-epidemiology/laboratory/glomerular-filtration-rate-equations/adults) | eGFR Equations for Adults - NIDDK |
| [niddk-uacr](https://www.niddk.nih.gov/health-information/professionals/clinical-tools-patient-management/kidney-disease/identify-manage-patients/evaluate-ckd/assess-urine-albumin) | Assess Urine Albumin - NIDDK |
| [nlm-uric](https://medlineplus.gov/lab-tests/uric-acid-test/) | Uric Acid Test: MedlinePlus Medical Test |
| [nlm-uprot](https://medlineplus.gov/lab-tests/protein-in-urine/) | Protein in Urine: MedlinePlus Medical Test |
| [nlm-ublood](https://medlineplus.gov/lab-tests/blood-in-urine/) | Blood in Urine: MedlinePlus Medical Test |
| [nhlbi-diary](https://www.nhlbi.nih.gov/resources/sleep-diary) | Sleep Diary ／ NHLBI, NIH |
| [aasm-tracker](https://pubmed.ncbi.nlm.nih.gov/29734997/) | Consumer Sleep Technology: An American Academy of Sleep Medicine Position Statement - PubMed |
| [who-activity](https://www.who.int/publications/i/item/9789240015128/) | WHO guidelines on physical activity and sedentary behaviour |
| [aha-pulse](https://www.heart.org/en/health-topics/high-blood-pressure/the-facts-about-high-blood-pressure/all-about-heart-rate-pulse) | All About Heart Rate ／ American Heart Association |
| [nhs-weight](https://www.england.nhs.uk/long-read/how-to-record-your-weight/) | 需网页验证，未读正文 |
| [nlm-hgb](https://medlineplus.gov/lab-tests/hemoglobin-test/) | Hemoglobin Test: MedlinePlus Medical Test |
| [nlm-rbc](https://medlineplus.gov/lab-tests/red-blood-cell-rbc-count/) | Red Blood Cell (RBC) Count: MedlinePlus Medical Test |
| [nlm-wbc](https://medlineplus.gov/lab-tests/white-blood-count-wbc/) | White Blood Count (WBC): MedlinePlus Medical Test |
| [nlm-hct](https://medlineplus.gov/lab-tests/hematocrit-test/) | Hematocrit Test: MedlinePlus Medical Test |
| [cn-physical-activity](https://html.rhhz.net/zhlxbx/20220102.htm) | 中国人群身体活动指南（2021） |
| [cn-sleep-literacy](https://www.nhc.gov.cn/xcs/c100123/202404/c30d31cb877749ce94ce23d2c55ad973/files/1733220375762_77083.pdf#page=33) | 工具无法读取 PDF |
