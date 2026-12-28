# HealthDesk 全量功能与开发推进路线图（12月29日晨报补充）

**性质：开发路线与验收安排，不是发版声明；2026-12-29 夜间取证快照，07:00 汇报须复核实时 CI/PR。** 本文接续现有 P5 v1.5 与桌面 A–F 路线、既有 H0–H10、运动 SD 系列、M8 及 D6，**不取代、不增加既有验收分母**。优先级 P0（关键路径/安全）、P1（可独立推进）、P2（真实开放条件未齐，先设计）、P3（远期/待用户决定）。状态用「主线已有／冻结合成已验／候选待补验／未实现或未接通／等待许可」；其中合成实测与纯合同、实体设备、正式发行严格分列。以下交付没有日历承诺，完成门槛满足才进入下一步。

## 1. 总体结论与当前水位

**建议按“稳住主线和数据保护 → 分批本地可用 → 统一接入真实落库 → 端到端可控同步 → 按范围签名发布”推进。** 现在既不应等所有设备到齐才写普通业务，也不应把数百合成测试或源合并认作真机可用。手机、采集和桌面可独立使用，源接口与数据同步在明确契约处对齐，任何一端故障或无授权不拖垮其他端的本地工作。

|范围|本次真实证据/位置|当前判断与下一步|
|---|---|---|
|桌面 main / D6|精确主线 `f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88`，[#29](https://github.com/ybochuan/HealthDesk/actions/runs/52300873219) 已绿；[D6 R2真实来宾](https://github.com/ybochuan/HealthDesk/blob/f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88/docs/quality/d6-guest-r2-actual-20261228.md) 0.1.2→0.1.3正确签名更新、篡改包拒绝、自动重启/再查已最新通过；工程前端420/420、原生675+4既定忽略、浏览器46/46历史证据|主线桌面本地基础稳定；档案逐项保全、回滚、来宾清理、正式发行授权和实际交付仍需独立闭环|
|P5 M1–M4|[#19](https://github.com/ybochuan/HealthDesk/pull/19) 精确候选 `3a028883af3fdcb542fd90e47a155d7b21e8b132`；[#31](https://github.com/ybochuan/HealthDesk/actions/runs/52327168539) 本次查询 in_progress；[纯合同](https://github.com/ybochuan/HealthDesk/blob/9bd3952e07e913da2de11ba51020b0a106c1a12d/docs/quality/p5-m1-m4-pure-contract-evidence-20261228.md) Kotlin30/30、原R0、PKI3、auth4、空HDMB2|先验证实际CI全部应过项并合主线。旧 M1/M2 联合与 M4 回环真实证据独立，新普通/M4 APK、真实授权两手机私网、T08均未因源整合自动通过|
|M5–M7|预备双父 `a5e5df7c5fa2a2dc0cf866a10722c80744fa2e09`，普通无skip证据提交对象 `b34ecaff306678acbdfecf8f33edacfe5873b059`；[实际纯合同235/235](https://github.com/ybochuan/HealthDesk/blob/b34ecaff306678acbdfecf8f33edacfe5873b059/docs/quality/p5-m567-ordered-integration-pure-evidence-20261229.md)，203+36路径精确原blob、两历史文档并集、生产不变；无正式第二批PR|等待 #19 实际main树匹配后，仅以普通提交发一次正式完整PR/CI。合并的是已实现、已验的切片源码，不是M5/M6/M7全部原需求完成、不触发日用覆盖|
|M5 实际合成HC|[e933502](https://github.com/ybochuan/HealthDesk/blob/e933502f65ebec8bc7bbac87933fc58e85b4a083/docs/P5-M5-final-16K-SDK-guard-only-green-evidence-20261228.md) 同生产app清楚区分原4KB及补验16KB非兼容 SDK各1/1，后者实际普通UID双guard、seed仅各一次、正常UI权限与撤回成功；旧16KB teardown RED仍存|合成主切片可交接；真实用户权限/厂商数据、最终新整合受影响回归、实际完整步数来源（source-incomplete保持REVIEW）、真实原生/传输接线仍待|
|M6实际合成日常|[8500bf5](https://github.com/ybochuan/HealthDesk/blob/8500bf5c31fa6f425ed3ea74ff8c2928c5993139/docs/P5-M6-最终组合16KB原生前台锁屏验收.md) b860冻结原生17/17＋1/1前台（32/32阶段非32测试）＋重启A/B/A3/3＋实际系统熄屏/PIN及成员再授权8/8|06e四测量、06a睡眠/运动/尺寸、06b部分复查局部可归档；最新同源4KB和分屏/双语补验，06b余项、06b1、06c、06d、06f实际开发/验收仍待；[f1a02e0普通域计划](https://github.com/ybochuan/HealthDesk/blob/f1a02e07ed7f03df4c75d2a7de92e962798a970a/docs/P5-M6-ordinary-domain-delivery-plan-20261229.md) 已19源blob静态审查，不能计为产品完成|
|M7实际合成仪器|[aa120c9](https://github.com/ybochuan/HealthDesk/blob/aa120c9380e7b4fbcafbffa6455239611c7e29a6/docs/P5-M7-final-16KB-synthetic-acceptance-20261228.md) b860冻结非兼容16KB撤权7/7+前台5/5；[API36硬围栏](https://github.com/ybochuan/HealthDesk/blob/b34ecaff306678acbdfecf8f33edacfe5873b059/docs/P5-M7-native-activation-api36-blocked-20261228.md)仍禁止真实BLE|合成主切片可归档，最终4KB补页、实体F5、07b两桌面、07c实际体重业务同步、07d逐域扩展未完；不得以配对/广播推断链路保护|
|统一数据基础|[六类型双语言契约1015013](https://github.com/ybochuan/HealthDesk/blob/10150133290f2c69fe38ac3abed83a0539ee2b26/contracts/health-exchange-p2/COMBINED.md)、[来源质量f866117](https://github.com/ybochuan/HealthDesk/blob/f86611719c006665aa76f2d3c4000604153ae2de/mobile/health-source/CombinedQualityReview.md)、[桌面只读17项](https://github.com/ybochuan/HealthDesk/blob/882d548e14ddd4b3031a0cf38870a38db00dc416/contracts/health-exchange-p2/desktop-handoff/README.md)、[内存SQLite13项](https://github.com/ybochuan/HealthDesk/blob/ed4adf0199c2ce5ae9242f03644d8a9e0f3437cc/contracts/health-exchange-p2/desktop-handoff/atomic-review/README.md)各自在独立树|已验的是合成合同/原子性材料，尚非原生完整采集端程序、真实SQLCipher跨端写入、新wire或生产ACK。H8/H9是关键后继|
|桌面运动|SD01 `bda4c6b`；SD02-A `4a264f7` Windows test-only真实guard/回执边界；T01 `2518352` 云端真领域事务探针；T02 `c21942e` 15/15纯文件负控；T03–05 `6af3202` 5个DDL缺口负控+原4回归；SD03 `94b8c0b` 19/19纯展示模型|实际业务事务/新schema/合法恢复/旧EXE/真实UI/跨端未接线，按原T01→T08推进，不将原型当正式功能|
|CI加速|[#18 / #30](https://github.com/ybochuan/HealthDesk/actions/runs/52310355969) 四业务lane＋快检绿，真正Release lib 672通过/3失败/4忽略，聚合正确失败；[1f2d874](https://github.com/ybochuan/HealthDesk/blob/1f2d874590b91bb3e28c2418a8c5f5b692f262d8/docs/quality/main-ci-release-commercial-fixture-profile-20261228.md) 仅测试profile修正27/27 oracle|独立完整Windows五路+真实Release复验未做。先完成正在进行的#19与后继M567合并，按最新main重新核验独立CI候选并安排单次实际全门禁；不删除断言或替代required check|
|M8/Android更新|[484cd1a预检](https://github.com/ybochuan/HealthDesk/blob/484cd1a76ae3a538e5176040c5e7fe0d07e8090a/docs/P5-M8-preflight-gate-matrix-20261228.md)，9件旧/当前Debug APK静态54/54 ELF+ZIP16对齐；versionCode3且多签名、应用后缀隔离；无同包合法升级对|另有[08a同包同签升级对预检4eeb5d2](https://github.com/ybochuan/HealthDesk/blob/4eeb5d2312efd753303dcd3015b2d94e68f0766d/docs/P5-M8-08a-synthetic-upgrade-pair-20261229.md) 30/30纯工具负控，9 APK 72有向历史配对全不合格；[T08非空案8853053](https://github.com/ybochuan/HealthDesk/blob/885305350bf3c95423d284ba494e0963106150fe/docs/P5-M8-T08-nonempty-archive-preservation-plan-20261229.md) 21/21内存SQLite模型、23个源文件一致、18组真实验收未跑；均仅预验收。真实同包递增原位升级、非空保全、实体ARM64等仍待，Android产品更新机制未开发|

## 2. 三端各自独立，统一数据语义和交换协议

```text
[独立采集程序/平台适配宿主]      [独立Android手机]             [独立Windows桌面]
设备、厂商App、合法文件           手录与本地健康任务             手录、PDF/OCR、健康档案
仅合法权限的适配读取              独立成员空间和本地历史           账户/家庭、桌面本地归档与分析
源事实 + provenance              加密业务/明确发送队列           独立成员SQLCipher+审阅回执
         │                               │                              │
         └───────── 明确授权、版本化事实/同步契约 ───────────────────────┘
                不共享物理数据库、Key或进程；没有自动云同步
```

**采集端**不是手机的另一个页面，也不是桌面的后台权限捷径。现有 `mobile/health-source` 只是独立可运行合成模块（Kotlin/JVM），尚非已发布的独立采集程序。下一步先确定一个实际可启动、可单独停止的采集宿主与独立授权/本地暂存/核对界面：选择来源、显示可用指标、可信时间/质量、读取窗口、游标/删除、授权撤销与故障状态、待核对及交付队列；不做健康业务修订、临床建议、治疗控制、不把测试Event当真实身份。某些官方SDK只能在特定手机OS调用，可由该平台的合法adapter宿主提供，不迫使其他来源经手机，也不要求三端采用同一编程语言。实际宿主平台、安装方式待选定官方 SDK 和设备能力后定稿。

**手机端**继续 Kotlin/Compose Android16(API36)+独立Room/SQLCipher/会员空间；四入口首页/记录/日历/我的、折叠屏自适应，独立离线记录、权限、修订、恢复和本地任务。HC/M5、手录/照护M6、BLE/M7按能力分别授权；默认不应混用实验包、共享配置、自动通知即完成任务或将代理家人切槽当系统健康授权。

**桌面端**保持 Windows Tauri+Rust+Vue/SQLCipher，独立打开/编辑自己的档案，不依赖手机在线；外部与手机数据在明确成员确认后进入独立接入账本；家庭管理、药柜、档案批处理、打印/导出、临床参考和全文说明继续桌面优先。桌面也可直接合法读取文件或独立设备适配器。桌面 Rust 是自己的授权与事务权威，不信任 renderer 自报成员、来源、时间或ACK。

统一范围（沿现有合同演进，不另造并行万能键值表）：

1. 健康观测、间隔累计、睡眠/运动会话、连续样本/轨迹、文档/原件、来源与处理证据、设备元数据分别建模，保留事实类型与领域语义。指标原编码/原值、原单位/精度、标准化派生值、原始时间（UTC/偏移/时区证据）、设备测量时刻/接收时刻必须分开；原数据和版本不可静默覆盖。LOINC/UCUM/FHIR只作语义/编码映射和必要交换参考，不引入整套远程医疗服务。
2. 权限和身份使用 account（安全域）、principal（操作人）、member（主体）、来源提供者/实例/可靠分区及 external/clientRecordId/version、device binding/generation。用户代录、账号关系/显示名、系统配对、厂商账号授权不能互相替代；源身份不能用名称、MAC、数值、时钟猜造。
3. 统一数据接入 lifecycle：能力→明确授权→有限预览/回填→原始证据核验→单位/时间/质量映射→同成员原子事实/墓碑/游标→本地待核对/已确认→撤权；缺测/零/未知/估算/来源不完整区别展示。精确相同来源身份/版本去重，不跨提供者按相同数值强删；跨源疑似同场逻辑关联、可撤销。数据未确认不得进趋势。
4. 旧 R0 v1 只保留原批准范围和专门手录体重通道；六类型 P2/运动扩展使用新明确版本、能力协商、未知版本拒绝。新事实持久化后才生成真实不可变回执；账本、事件、索引和回执同一合法成员事务，ACK不等同预览、调度或HTTP状态。稳定operationId＋canonical digest核对；已提交但失权/丢回包时保存UNKNOWN，新的合法会话只读精确核对原批，不能盲重发、重配或转给新成员。
5. 恢复只迁移历史与合法原事实，不迁 live permission、厂商 token、配对 key、旧 receipt 发放资格或计划执行状态；独立备份格式不可互相伪装。普通导出/AI/诊断默认不带私密、未核准原序列/轨迹、密钥或敏感原件。

## 3. 全量功能清单与交付取舍

以下归并原 P5 §2.3 的30组桌面能力及66项设置（不新建虚假进度分母），覆盖新增采集和运动。**手机上“原计划有”不等于当前APK开放；采集端无完整生产应用状态。**

|能力组|桌面现状与规划|手机现状与规划|采集端／对齐边界|
|---|---|---|---|
|总览、人体、活动、首页卡片、日历|已有趋势、场景、人体/活动、日历、任务、动态和偏好；维持现代浅/深、中英UI，补真实DPI、动作焦点、运动工作台|M2体重卡/趋势/时间线/日历、13注册ID合成；M6扩展已验切片，逐卡真实T11、折叠/无障碍|只交可信事实/状态，不决定医疗统计或卡片排序|
|日常测量、身高体围|五类测量、同日多次、版本/作废恢复、身体尺寸历史；保持原单位/场景|M2体重普通底座，M6 06e其余四项和06a尺寸独立合成验收，逐域本机保全后开放|秤/血压/体温/血糖/心率/血氧/体脂六类型先证明合法来源与整组原子数据；脉搏与连续HR独立|
|睡眠、作息、复查、通知|已有夜间/小睡/日历/计划、通知候选；实际OS横幅/托盘/隐私仍需物理专项|M5系统采集及06a手录睡眠、06b部分复查；余作息编辑/明确复测凭证、通用本机提醒/权限调度待做；实际通知不代表完成/服药|源分期与测量时间说明，厂商分期不混；不由源记录自动完成复查或代勾计划|
|运动/活动/训练工作台|已有手录/TCX与旧统计；SD01解析、SD02原子接线、SD03 KPI/心率/配速/功率/踏频/圈/来源/导入核对待正式做|06a手录局部、后续来源运动Session和连续数据；移动端按场次与本地简览，未获许可仅本机|U07 FIT/TCX/GPX/行者离线映射候选，实际独立宿主/设备轨迹/厂商正式API待验；GPS原轨迹默认禁入普通摘要|
|经期、口腔、饮食饮水、生活指标|已有普通成员业务，记录、版本、牙位/护理、餐食模板、数量时长等照旧|06c1–4未完成逐域：经期含漏记/持续/作废；口腔护理/牙位/计时；餐次份量/饮水；四类生活指标模板及历史|未来只接明示官方平台可读记录，营养/女性数据高敏感；不能推断避孕、诊断或补零|
|病程、用药、就诊、摘要|已有病程/症状、实际用药反应、就诊/报告及摘要/打印；家庭药柜账户级共享，记录实际用药不扣库存|06b1用药反应、06d1病程/就诊/复查与独立报告待实施；先做显式保存、来源和撤销，通知不显示药名/不自动标服|只读已批准来源，不推断药物因果或库存操作；跨端按域独立许可|
|体检、检验、离线OCR|PDF原件、逐页定位、人工核对/修订、历年趋势、参考区间原文展示。D4有独立合成证据；OCR专项比较仍待开工/选型（不替换既有引擎）|06d照片/报告核对草稿，保持人工确认；批量PDF及完整原件管理桌面优先|文件适配F0/用户许可；结构化导入只产生候选，保留原文坐标和范围，不自动判读|
|账户/家庭、药箱、权限、归档|独立账户与成员、切人/归档/恢复、家庭共享柜/备份和逐模块权限；原有数据边界保持|仅本地本人/代录空间独立，家庭管理/共享柜操作留桌面；无授权不显示批次/库存|各来源必须按合法member独立归属，不自动猜人或跨家庭|
|安全卡、私密空间、性健康|安全卡、性健康候选及独立授权，原 v15 旧私密接口退役；普通导出/AI/锁屏绝不泄露|06f1–4**独立**私密记录、检测随访、生殖档案、统计和授权；[计划5410c8c](https://github.com/ybochuan/HealthDesk/blob/5410c8c9471fd6b9c6fbbd60c8869ca2c0fc149e/docs/P5-M6-06f-private-health-plan-20261229.md) 九功能/四阶段/24组待验，29字段/29指标静态核对，完整密钥/撤权/恢复验收后才考虑开放；通用私密原件与安全卡另审|不将私密数据纳入普通统一接入、普通提醒、搜索、统计、导出和同步|
|档案、健康设备、来源、备份与交换|真实业务备份/家庭恢复/旧格式拒写；R2多成员文件、M3原生R3接收候选；后续 typed staging/review/new receipt|M1空HDMB预览，M4原合成一向上传；非空HDMB及真实增量保障优先，M7 F1/F2/07c/d逐域完成|独立来源控制台、用户选择、同批证据/版本/单位/撤权/删除；不共享数据库/凭据/恢复身份|
|医学参考、AI、天气/环境|已有离线参考/公读/比较设计及工程候选，参考范围保持原文；医学内容临床与权利未签核，AI/天气真实外发及W12留存关闭、BYOK专项按用户暂停|医学参考先有授权离线版本再展示；手机AI/天气/安全卡另审，默认关闭|只接合法源/明确许可；公共参考更新与程序更新签名/渠道独立，禁止自动医疗诊断、收费、上传|
|设置、导出、诊断、更新、发布|66主设置+3候选扩展保留作用域，Win窗口/托盘/系统；GAP-01、OV3、Q8、D6、真实签名/安装/许可后续|中英/浅深/字体/卡片、隐私及来源管理本机；独立程序升级渠道、最小诊断、T08保全；完整导出后置|接入方式和各来源权限可见，诊断只出错误码与脱敏范围；程序更新不带健康数据、同步与更新渠道独立|

**后续可选范围**：多厂商云授权、真正双向数据同步、F3独立云备份/账户、iOS/HealthKit、ANT+/USB/IEEE11073、CGM/CPAP/ECG等单调研。不开新真实云服务器、不自动分析敏感数据、治疗设备控制不在范围。APP可用性、开发资质、地区、SDK许可及再分发需独立证据；不把能装App等同于可读数据。

## 4. 阶段与并行任务安排（依赖驱动，不伪造工期）

```text
A0 现有成果合并/保护主线
  ├─ A1 独立CI完整Release/桌面GAP与D6收尾 ─────────────→ R桌面发布门禁
  ├─ B0 T08非空保全设计 ↔ B1合法Android升级对预检 ─→ T08-A–E真保全/升级 ─→ R手机离线发布门禁
  ├─ C0 M6普通本机业务（合成可并行）→ C1逐域本机验收 ──┘
  ├─ D0 SD02 T01→T02→T03/04/05 scratch→T07批准→T04/05持久→T06→T08
  │                                                 └→ SD03真实UI
  ├─ E0 H8统一来源/独立采集程序/本地加密事实 ─→ E1 H9新有版交换
  │     M4真实双端条件 + 07b双桌面F1/F2 ───────→ 07c体重业务链
  │                                                    └→ 07d逐域同步
  └─ V0 厂商/文件兼容性调研及合成适配（并行）
        └→ V1 获正式权限与实际型号/设备证据(H10) + E0/E1 →逐源放行
所有已选范围 + T01–T11实际证据 + 08a–08e + 用户签名/发行批准 → R对应发布
```

|工作包 / 负责人建议|优先级与前置|具体交付和可执行退出条件|不满足时|
|---|---|---|---|
|A0a 主线负责人|P0 当前#19|记录真实run#31完成、所有required实际绿，精确head/tree/合并后main；拒绝旧绿、跳过项或不同SHA。之后普通证据对象b34与当前main比较，必要时以真实最新main独立重整并重新核验；仅M567目标205+证据doc、D6/CI/旧R0不变；发唯一正式M567 PR，实际绿再合|保留预备分支、RED日志及未合状态；不自动force/跳过|
|A0b 证据与回归负责人|P0 与A0a并行只读|每轮冻结source/tree、包sha/签名、feature、样本、环境、失败/复跑、准确范围；原M1–4/M567/CI/SD02/H0–H10编号一一对应，核对 `python p0/verify_p5_plan.py` 50任务与T分母、旧R0共同向量，更新PROGRESS和证据索引；清理仅确定已含于main且用户批准部分|分母/源码不一致先停止发布；不能把多代测试计数相加为覆盖率|
|A1a CI工程|P0 源序列A0a稳定后安排单次CI，不与当前相同主线变更相互覆盖|在真实最新main重核`1b9a937+1f2d874`、保持5 Windows业务lane+独立草稿快检/aggregate；确切Release lib全实际、链接/OCR/provenance/隔离WebView2烟测通过；默认关闭商业天气，原Debug断言留存；对照旧时长与实跑冷/温账单|任何fail/cancel/skip/缺项verify失败，不合红。仅只读草稿白名单可轻检；正式PR/main/tag/发布/未知/共享/rename全部必跑|
|A1b 桌面质量与D6|P0/P1 独立|按GAP-01四批次闭合真正Release/封包/隔离根，OV3/GAP-11保持未验C类；GAP-07 IPC闭集、24台账/权限/恢复/日志修订；真实合成档案0.1.2→0.1.3前后历史/密文/引用、回滚兼容、错误签名/取消/损坏/来宾清理、真实干净VM无WebView2断网首装；与D6已通过热更新主链分开|拒绝旧包写新schema，保留原档，不运行日用；真实供应商/许可另等授权|
|B0 Android持久化／M8保全|**P0 真实数据/正式发行硬门槛**，合成开发并行|接续8853053的21合成模型与18组真实待验（不是T08实证）。基于现`MemberStore.verifyEmptyScope`/Room v6/SQLCipher与debug HDMB限制：T08-A封存/合法原位升级与非破坏识别，B第一批普通手录/布局逻辑档案，C原outbox只读对账，D逐域纳入M5→M6/M7按实际durable范围，E真实native/设备回归；新成员恢复、错密/截断/未知表/未来schema、进程中断/空间满、安全暂存、密钥丢失、升级迁移、权限清零、实际字节/历史逐项对账；真正非空兼容/恢复与T08实证|未定义域拒绝备份/恢复而不静默截断；无真实数据/正式发行，继续隔离合成|
|B1 Android独立更新与构件|P0/P1 B0设计先行、发布须T08实证|接续4eeb5d2的30项工具预检（未真实SDK成功路径）。先选原合成普通同包同签versionCode3→4并静态验对，配T08真实非空哨兵；正式发布package/签名另审，独立版本轨道/严格递增；aapt/签名/DEX/ZIP16、同包覆盖升级数据保留，错签/旧/坏包拒绝，用户确认系统安装与回退；应用内更新候选另写，默认关闭，按渠道规则审核|不同Debug签名/后缀不可组成升级对，不卸载/清库/降级掩盖，真实签名/凭据与发行待批准|
|C0a 手机本机普通功能|P1 原M4真实门槛限制开放，合成可独立开发|按[剩余普通域f1a02e0](https://github.com/ybochuan/HealthDesk/blob/f1a02e07ed7f03df4c75d2a7de92e962798a970a/docs/P5-M6-ordinary-domain-delivery-plan-20261229.md) 阶段0先统一字段/原始时间/修订/原生Gate；与经期C1同P0并行做06b1实际用药与反应、补06b剩余作息/复查凭证/提醒；基于已有native Care/Room MemberGate、可撤销日志、系统通知最小隐私；明确完成/服药与通知分离，业务T02/T03/T06/T08通过|未完成仅保留本地关闭/合成，不随M6新APK默认开放|
|C0b 手机四个生活专题|P0 06c1经期C1；P1 06c2口腔C2、06c4生活指标C4→06c3饮食饮水C3（饮水复用C4权威，避免双写）|依普通域计划逐域事实表/版本及确认、两端字段字典和黄金向量，原有桌面语义不重写；切成员、撤权、缺测/零、跨年/日、版本/模板变动、恢复与普通导出负控，实际合成UI/本机加密与T11按能力验收|一域红只关该域，未实现或未验标明；不因上层UI完成接通同步|
|C0c 手机就诊与私密|P1/P2 06d纯媒体核对与06d1a病程可并行；06d1b就诊/复查及跨域关联待真实authority；P2 06f1–4独立权限→完整恢复|合成照片→原文候选→人工确认，版本/原件/关联/复查、详情可回查；相机与后台真实验。06f按5410c8c先06f1A独立密钥/权限/恢复，之后06f1B记录、06f2检测随访、06f3生殖、06f4统计授权；24组均未真实跑，备份L/U与普通通道严格排除，不混普通经期|敏感域硬停止，安全卡/通用私密原件、真实外发另审|
|D0a 运动T01真原生|P0/SD02 依赖资源（PC关闭可写/审但不跑伪Windows）|当前 [2518352](https://github.com/ybochuan/HealthDesk/blob/2518352212ec5e0c0941e72a15eb86c5c0161a16/docs/sport/sd02-t01-tx-helper-evidence.md) 已Linux真实领域事务与SQLCipher probe，真实Windows Accounts/Vault合成根仍待。独立target跑 `activity::transaction_tests::t01_actual_member_owns_rollback_and_commit`、原RB01–08/10条原生/默认OFF，旧manual/TCX原序列化/undo不变|不推进真T02、不能把Linux探针当T01 Windows验收|
|D0b 运动T02/03/04/05|P1 T01真绿后；T07批准前仅scratch/真实旧布局rollback|T02真正MemberAuthority/选定有界native文件快照、TTL与零写/切人锁/晚结果拒；T03真实 ActivityEvent immutable fact source/rev/hash/time proof；T04单成员IMMEDIATE原子写事实/事件/索引/receipt与旧manual/TCX重叠、故障回滚；T05独立不可改写receipt、同op同digest原样回执、前后撤权/UNKNOWN仅对账。现T02 15合成负控、T03–05 5个声明边界缺口皆非native通过|不写新marker、不注册真实IPC；任一失败只保留RED及已有库，待明确schema批准|
|D0c 运动T07/06/08及SD03|P1 经批准的新版本+T02–05严谨证明后，真实持久化与消费者验证|单一schema codec，不丢旧flag，`+3200`未批准；真实可信旧EXE打开旧库/新库拒写、合成成员+家庭恢复重开/原事实字节、W12/药柜/R2/R3/私密隔离；再验T04/05真实持久、T06首次新主源+明确undo与旧overview/calendar/export/W12一致，后续attach/select逐步；T08 native query+候选UI/默认闭集，SD03真实WebView2 UI01–09：KPI/图曲线/圈/来源/核对，宽度/双语/DPI/无障碍、来源缺测和锁态、性能|未验schema/旧EXE/backup不得真实持久化；当前SD03 19纯展示测试不能替代真实Vue/IPC/UI。轨迹/能耗额外能力保持关|
|E0 H8 原生统一来源／独立采集宿主|P0/P1 使用f866、U07与现HcLedger，B0设计接口并行|先冻结 capability/provider/read/authorize/revoke/file/stream等可选能力，统一法定owner/issuer/源时间、质量、版本及来源游标；独立合成宿主可启动/停止、无健康权限；一个正式持久来源先走同成员原子 staging/write/revoke/delete及备份，实际SDK/文件/BLE特定adapter分别验证；真实源写入仅在原生权限及已授权真实样本门禁后；当前不用本机真实资料|来源身份不足、时间仅接收/未满足BLE实际保护等进入待核对或拒绝，不发正式数据|
|E1 H9 双端新协议|P1 E0逐域原生持久＋B0保全＋D0独立运动门禁|新版本能力协商/未知拒绝；移动与采集本地 outbox、桌面原生 typed staging与确认、同成员事实/回执、精确重放/不同digest冲突/撤权/恢复和兼容拒绝。先一个已验类型如体重；P2六类型(血压/血氧/体脂、体温/心率/血糖)按整组规则逐批；睡眠/步数/运动Session/Series以后另扩|真实 H9 数据闭环未实证前仍只显示本地/候选，不将内存SQLite或旧R0叫生产同步|
|E2 真实M4与M7 07b/c/d|P0/P1 正式开通先T08及真实授权；合成预演现在可做|M4 Windows+两台独立API36及以上手机真实私网（API36基准另在官方AVD实证）、系统扫码/信任、双槽、断网/蜂窝/撤权/休眠/丢ACK原批对账；F1/F2双桌面限权配对/加密/本地事务入队/冲突演练→07c体重业务与原R3同一事实；07d按五项、作息活动及其它通过域逐个开关|缺第二真实设备或明确许可不阻断其它合成；真实网/binding失败保持关闭、不回退弱认证、不自动双向全云|
|V0/V1 厂商与文件/实体仪器|P1 合成/调研；P2 真授权(H10)且H8/H9对应已验|优先手头国行 Find N6 官方读渠道；保留荣耀体脂秤现有华为健康配对，确认型号/固件；华为 Health Kit、国行OPPO/荣耀官方先申请/验证、Apple Health合法导出保留。V01资质/地区/可读类型、V02合成adapter、V03/04实际平台、V05逐类型、V06跨端核对；行者/iGPSPORT优先合法文件，FIT/TCX/GPX/CSV/XML专项fixture+样本交叉校验|厂商接口未批准/地区不支持时保留关闭或官方导出，禁Root/私库/猜接口。M7实际加密证据不足不启BLE|
|R 选定范围发布|P0安全/P2实际外部决定，A/B/所选域/物理/许可证齐备|08a签名与升级保全、08b双端同一freeze及Windows真正Release、08c隐私/可访问/性能/回退、08d T01–T11实测台账、08e 实际SBOM/第三方原文/许可，默认全关未验域；桌面/手机/采集各独立软件、版本和渠道|日用版当前不构建/安装，直到明确选择范围和批准。源合并未验不等于发包|

## 5. 设备、APP、运动接入的分层策略

优先按通用规范、官方适配逐层扩大，不为品牌列表而复制业务库。入口统一显示“已支持／合成候选／待型号确认／未申请权限／不可用”，不能因为存在 GATT UUID 或开放平台宣传就标已支持。顺序按真实覆盖率和安全可用性选择：

|顺序／范围|已具备|后续实际验证|
|---|---|---|
|P1 离线导入＋标准平台|R0共享向量、M5官方合成HC冷SDK双页，U07 [FIT/TCX/GPX/行者合成](https://github.com/ybochuan/HealthDesk/blob/bdfe371217a4860f9985d5e898f0196354f92251/mobile/health-source/U07-third.md) 18哈希、76历史JUnit/R0|官方文件/导出、完整原值/时间/范围/同源去重，合法受控样本、原生持久化/授权和回执；Health Connect分类型核实际App写入及历史/删除；HealthKit iOS仅未来正式桥或用户上传合法XML|
|P2 国内官方平台|[华为/OPPO专项](https://github.com/ybochuan/HealthDesk/blob/89c64bc05450ff93869d91dbf5f770ca18618b5f/docs/P5-M5-华为与OPPO健康接入专项计划.md)、荣耀与其它路线能力预留，未真实开通|国行OPPO不能假定国际版HC可用。荣耀秤若华为健康已有合法配对可先证华为路径；荣耀 Health/Wear Kit是否可用另证。优先手头真实设备而非Apple Watch（已少用）；不为接入重置Apple Watch/秤。小米、vivo、Zepp等仅官方许可与实际样本逐家；行者/iGPSPORT、Garmin、Polar等各自官方资质/地区/类型审核|
|P2 标准BLE健康/运动|M7标准合成帧和API36平台隔离，真实激活关闭|先标准体重秤单一指定型号，需能获得本次attempt绑定可靠加密/原始设备身份及真实时间/分区，逐固件F5测试；其后BP、血氧、心率带、体温、血糖、体成分及骑行速度/踏频/功率、跑步传感器/FTMS。未知型号/固件回待审，禁止治疗控制、任意写/后台保活/自动重连|
|P3 更多路线/平台|统一能力/类型预留不等于已接通|ANT+、USB、IEEE11073、更多运动云/Apple原生支持、医疗FHIR导入以及CGM/心电/CPAP另案；不能把连续波形当单点或默认为诊断/治疗用途|

专项研究周报与离线OCR周报并行，不等于开发授权：每周核实官方文档/许可/维护、开源项目版本/许可证与候选真实样本，证据归档；Open Wearables、Gadgetbridge、GoldenCheetah 等只借鉴已审核的架构思想，未经兼容性许可审查不复制源码。重点 OCR 保留当前 PaddleOCR 基线，使用合成/获准脱敏中文报告比对同模型RapidOCR/ONNX等识别准确率（CER、指标/行列/单位/原文定位）和耗时、内存、人工核对、分发许可；不因版本更新直接替换，不让未确认候选进入趋势。

## 6. 发布、更新与合规：独立于源代码合并

**当前私有 source repository 保持私有。** 未来另行授权后可建立独立公开的签名发行仓库/渠道，仅发布明确批准的实际签名EXE/安装包/APK及版本清单、SHA256、签名材料验证信息、变更/已知限制、必要NOTICE/SBOM与许可；不得带私有源代码、私有构建日志、调试夹具、健康资料、运行机路径、真实凭据、签名私钥或未获再分发许可的第三方内容。公开仓库存在不等于用户已经许可公开发行、不授权创建仓库/上传文件/条款签署。保留私有源码SHA与发行制品摘要的可追溯内部记录，公共manifest只含必要公开信息。

- Windows D6 保持实际体验：独立用户显式查新、HTTPS同源与签名/版本、候选包检查、用户确认→原生原子准入→受控安装/重启→收据；不因同一代码移植Android。实际R2升级已证但非全门禁。后续验证真正Release、离线安装/数据保全、无新版本/错签/篡改/取消/撤权、用户旧程序与DB兼容回退，确保旧程序不会写新版未知库。日用安装必须另获用户确认。
- Android 独立机制：以项目实际包名/合法签名身份和versionCode轨道为前置，决定正式私有内测/公共渠道方案并核对应平台政策。采用平台原生、用户明确确认的安装授权；核验 signed manifest、ABI/API/包名/版本和签名身份，拒绝损坏包/错签/降级；数据保护优先T08。不上热替换、不用卸载/清库伪升级、不共享Windows证书/组件或跨签名商定不明的发行包。适用渠道尚未选，不承诺自动安装。
- 采集端独立签名与更新、版本ed schema和权限定范围，若未来独立发包同样要确认其支持设备/源、断网可停止、权限撤销和数据恢复；其升级不自动升级手机/桌面，不破坏旧格式能力协商。
- 依次冻结合成离线普通Android可选包、桌面独立可用包、只读采集候选（经实际宿主、许可、T08后才决定范围），最后才是获得批准的真实网络/厂商同步/更高敏感功能。任一发布均按[原08a–08e](https://github.com/ybochuan/HealthDesk/blob/3a028883af3fdcb542fd90e47a155d7b21e8b132/docs/P5-Android客户端与桌面同步技术规范.md)列明支持范围，不要求一次全量发行，也不将合并main视为发布。真实签名条件、保留/恢复与实际成分许可独立；Apache-2.0源许可不是OCR模型、医学参考、厂商平台/天气、微软运行库或第三方数据许可。正式声明、临床/政策审查、隐私与再分发不冒用测试记录。

## 7. 效率与质量：用并行节省等待，不缩减安全门槛

- **云端并行队列**：①源整合/CI负责人（单次正式验证）；②T08/升级的设计与纯合同；③M6普通专题独立工作包；④统一来源H8/H9合同与纯事务；⑤运动SD02依赖顺序中的只读研究/负控与SD03模型；⑥真实接入政策/许可与UI独立计划、OCR对照协议。每个小组单独worktree/依赖锁/测试记录，明确谁唯一拥有共享合同与schema；有跨域共享接口由负责人冻结一次，不并行各改同一处。完成可复核交付再合并，不为了占满代理制造工作。不调用Codex，除非用户另授权。
- **CI策略**：旧三次单Windows真实工期约73/82/87分钟，不承诺新CI“十分钟”或某百分比。正式合并所需安全/数据/IPC/候选/Release均保留；分lane、仅安全下载缓存、可证明非平台绑定Node任务迁Linux；真实Windows WebView2、MSVC/SQLCipher/OCR与Release最终原生二进制不能跨平台替代。PR草稿快检在穷尽白名单外一律全跑；独立名称，不能拿草稿成功过正式聚合。正式PR/main/tag/schedule/未知改动、核心共享、rename/delete/协议/依赖/权限/marker变更全跑；聚合拒绝cancel/fail/skip/缺项。发布真实Release provenance与独立目标不复用未核来源制品。窗口时长、执行和排队、runner分钟、缓存命中/账单待真实同SHA收集，再讨论进一步拆P4或缓存，不通过砍回归缩时。
- **本机关闭时**：所有上述云端纯合同、设计、源码无设备依赖任务可继续。不得启动、下载大镜像或更改用户已关闭的电脑/虚拟机。需要设备时由用户安排下一次连接窗口；同一Windows相应构建不共享target、不抢原有AVD、串行使用唯一测试机源，合成数据、原始失败、实际日志哈希保护；无需每小时让用户配合。
- **下一次本机集中补验顺序**（资源可并行而非同时抢同一机）：1. 确认实际设备与受支持范围，检查最新主线、隔离源和受影响ordinary/M4/M567 APK及签名/权限；2. T08真正非空备份升级对/恢复路径和负控；3. 运动T01独立真实Windows测试与后继等待门；4. M6/M7新冻结4KB补页、适用双语/折屏与M4真实私网所需硬件；5. D6隔离VM旧新数据对账/回滚及干净首装；真实手机若条件不齐不阻断纯合同、其它Windows和本机功能。测试负责人按优先级/资源预约选择，所有真实数据使用前先审批。
- **集中需要用户确认**：a) 最终发行类别/包名、签名身份、合法渠道、发布仓库是否公开与上传范围（现在不创建、不发送）；b) 国行Find N6系统/健康App具体版本、荣耀秤确切型号固件、现有配对状态、可用第二台独立手机/仪器/授权私网（不重置）；c) 是否提供授权的脱敏官方导出或合成样本、厂商开发者申请、真实OAuth/费用/留存许可；d) 独立VM/真机日期及物理Win+L、休眠、断电等故障实验条件。无须用户重复提供已经明确的产品选择；必要时可将上述确认集中一次。任何真实个人健康数据、密钥、签名或外发不自动批准。

## 8. 完成定义、停止条件及晨报更新规则

- **“完成”分5层**：代码实现→纯合同/静态→实际隔离合成运行→指定实体/真实授权与数据一致性→所选范围正式发行。各层精确source/tree、构件、签名、环境、断言、缺口独立，不能用前者替代后者。235项纯测试、M6 32阶段、M7 7+5、M8 54 ELF、Q 48/144、P5 50/T01–T11不相加成所谓产品100%/10分。对初始用户希望“10分”的目标，以既有设计评分/产品验收两表分别评估，未测不得分，不给未完整审查的产品评分。
- **硬停止**：跨成员/跨账号访问、私密存在性泄漏、无权限发送、明文/Key落盘、错误来源/原始时间或缺测冒零、未确认入统计、重复入账、旧授权复活、错误签名/不安全降级、无法保全/恢复/旧版误写、未知协议或schema默默接受、错误/跳过/缺失CI均停止受影响范围开放、合并或发版；保留原日志/源/原始资料不动，先做真实最小RED→GREEN并复验。
- **每次推进**：本阶段通过证据+剩余项→更新现有PROGRESS/专项原编号→负责人检查是否可并行下一批。未实施写“未开发”；无环境写“未验/等待设备”，不要借已验旧构件证明新构件。不把不需要设备的合成开发推迟到全部硬件到齐，也不抢占用户电脑。
- **晨报07:00刷新**：重新读取main SHA/tree、#19/#31及后续PR实际状态和CI必需job、M567正式ref是否获准、CI#18红修复是否真实复验、其他代理实际新增证据/失败/阻塞。正文保留本文夜间快照，清晰标注最新变化；若仍in_progress就如实说明，未完成不自动改成绿。次日安排按P0优先且可交付范围逐阶段推进，只有获得真实计时/资源证据才给时间预算。

## 参考（项目已有精确源码与设计依据，不是新开发成果）

- [原P5技术规范M0–M8、T01–T11](https://github.com/ybochuan/HealthDesk/blob/3a028883af3fdcb542fd90e47a155d7b21e8b132/docs/P5-Android客户端与桌面同步技术规范.md)、[Android16深化门禁](https://github.com/ybochuan/HealthDesk/blob/3a028883af3fdcb542fd90e47a155d7b21e8b132/docs/P5-Android16原生底座深化与验收.md)、[架构与契约](https://github.com/ybochuan/HealthDesk/blob/3a028883af3fdcb542fd90e47a155d7b21e8b132/docs/P5-Android架构边界与契约深化.md)；[H0–H10](https://github.com/ybochuan/HealthDesk/blob/84b16e9d6135f105f6b4357893c897e6e4323d69/docs/quality/p5-m5-m6-m7-unified-handoff-matrix-20261228.md)，[23:54实际进度](https://github.com/ybochuan/HealthDesk/blob/ceb69a398f359482f55db7cf95a7eea5b2f13167/PROGRESS.md)及其后的本报告第1节证据。
- [桌面后续A–F路线](https://github.com/ybochuan/HealthDesk/blob/f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88/docs/08-后续工程与交付路线.md)、[21项收尾](https://github.com/ybochuan/HealthDesk/blob/f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88/docs/32-P5前桌面收尾与验收账本.md)、[24GAP审查](https://github.com/ybochuan/HealthDesk/blob/f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88/docs/37-桌面最终查漏补缺审查方案.md)、[CI分层候选](https://github.com/ybochuan/HealthDesk/blob/1b9a9371e78053f53569437070b75efff8af13e7/docs/quality/main-ci-tiered-preview-20261228.md)。
- [SD01](https://github.com/ybochuan/HealthDesk/blob/bda4c6b41137e094a2147e85ed98ae73cb60469c/docs/sport/contract.md)、[SD02-A](https://github.com/ybochuan/HealthDesk/blob/4a264f70f78c092baa9a9509d1561e4ea4c953e5/docs/sport/sd02a-win.md)、[SD02 T02](https://github.com/ybochuan/HealthDesk/blob/c21942e779a333d341032f2a6148e64e985a3b92/docs/sport/sd02-t02-preview-plan.md)、[T03–T05](https://github.com/ybochuan/HealthDesk/blob/6af32021d76f46bc5598f75ef2a41d7187f846e8/docs/sport/sd02-t03-t05-readiness-review.md)、[完整业务接线](https://github.com/ybochuan/HealthDesk/blob/d7236fb053034a65c6bc917b3c53c19ba5bff9f7/docs/sport/sd02-native-business-wiring-plan.md)、[SD03](https://github.com/ybochuan/HealthDesk/blob/94b8c0b4ea5cce63b4f382286cb2f5045591ad1b/docs/sport/sd03-ui-readiness-execution-plan.md)。

**建议晨报末尾一句：** 先把已经验过的成果稳定合入主线，下一阶段最重要的不是继续堆设备品牌或抓紧发包，而是让非空档案真正能可靠保全/升级、让独立三端按同一数据语义原子交付，并按领域把手机核心功能和桌面运动工作台做实。这样未来扩设备、APP或新端只是增加明确适配能力，而非重复建设数据库和业务。
