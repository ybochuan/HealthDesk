# Q1–Q8 第三批证据映射与冻结分母建议（非最终验收）

2026-12-26 · 核对源码/证据 `33000ba0f994c4f180c8d6a5648a7422ed27d926`；产品实测第二批源码 `171b32d`，`33000ba` 增加本机证据及 CRLF 测试读取规范化，未改变生产逻辑。以 [方案](../33-Q1-Q8桌面产品精修与专项验收实施方案.md) 和 [原 Q0 验收基线](acceptance.json) 的 48 项/8 个权重为唯一合同。原 48 项 `notRun` 基线保留，不把原历史台账改写为通过；此处为新一轮**可复核的冻结分母候选 v1**，请先独立复核再正式冻结。

[完整机读台账](q1-q8-evidence-map.json) 包含每个原编号的原谓词、3个不在本行重复计分的子断言、域、状态、证据ID/来源SHA/等级、已观察及剩余证据。该映射共144子项（每Q18项），在执行下一轮前固定；不因已跑测试数量多而拆更多通过项、也不因物理/权限暂缺删除子项。

## 现状与评分边界

- 48高层：**0 整条通过 / 45 部分 / 2 未验 / 1 阻塞**。高层必须三个子项均直接有证据才通过；0整条通过不是功能都失败，而是宽合同尚未全量逐一确认。
- 固定建议分母 **144**：直接有证据子项 **45**，部分73，未验16，需物理7，需授权2，明确阻塞1（默认构建来源证明尚是方案）。99项尚不能得分。
- 桌面工程域 133 项（43直接证据）；物理域9项（2有本机证据、7待验）；授权域2项（均待审批）。不把物理/外权利门槛当作普通工程失败或提前通过。
- **加权证据下限 32.61/100；仅工程分域的证据下限 32.98/100。不是当前产品质量分、更不是估计完成度；最终评分留空。** 单个 pass 刻意限定子断言及环境。所有 `partial/notRun/blocked/physicalRequired/authorizationRequired` 均0分，不能按感觉给50%；正式冻结后再用同分母计分。通过一个脚本不是所有页面通过，399项全绿只证明其测试命名覆盖。

| Q | 满权重 | 子项分母 | 直接证据 | 部分 | 未获通过 | 仅工程分母 / 通过 | 全计划证据下限 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Q1 | 15 | 18 | 7 | 8 | 11 | 15 / 6 | 5.83 |
| Q2 | 15 | 18 | 4 | 12 | 14 | 18 / 4 | 3.33 |
| Q3 | 10 | 18 | 7 | 10 | 11 | 18 / 7 | 3.89 |
| Q4 | 12 | 18 | 10 | 8 | 8 | 18 / 10 | 6.67 |
| Q5 | 14 | 18 | 6 | 8 | 12 | 18 / 6 | 4.67 |
| Q6 | 16 | 18 | 7 | 10 | 11 | 17 / 7 | 6.22 |
| Q7 | 10 | 18 | 2 | 10 | 16 | 18 / 2 | 1.11 |
| Q8 | 8 | 18 | 2 | 7 | 16 | 11 / 1 | 0.89 |

评分遵循方案：`Σ Q权重×通过子项/该Q冻结适用子项`；独立工程下限只排出明确的物理/外部授权域，并仍单列门槛，不能绕过实机或发行要求。不设未授权不适用项，不补写虚拟通过。仅真正不适用且合同不减，经审阅明确理由后维护旧、新分母。硬门槛：当前适用 P0/P1 未处理即阻断；关键原生权限、原始数据、恢复原子性与业务正负控必须有证；最终主线CI实跑绿；达到95/100实测工程指标方称质量收口。正式签名/供方权利与日用覆盖独立批准。旧 main CI `51837671567`、旧 Rust 全量及当前候选399测试、12套浏览器、5组真实业务证据均不冒充当前所有用例通过。

### 证据等级

- **源码-only/函数probe**：确认路径或局部行为，不证明真实WebView2/原生/物理设备。
- **实际 DOM + 合成IPC**：真实Vue/Chromium/Edge，数据与故障注入；不能证明完整真实原生权限或 OS 行为。
- **真实Windows WebView2 / SQLCipher + 合成档案**：实际调用原生和持久化，不等同 Win+L、物理休眠、真实Shell/外发、本机用户健康数据。
- **物理观测**：仅报告实际单显示器150%DPI等已观测范围；模拟的100/125或多屏不算实际物理。授权门槛单列，不把公开文档/可免费调用当再分发许可。
- **历史证据**：保留原SHA、方法和覆盖范围；对变更路径重新验。只有明确同产品、同子断言且能核对无相应行为改动的狭窄证据才延续，不用旧全量计数补新版本。第三批其他并行修复未包含在本映射的33000ba快照。

## 48 项总览

全部细项和精确出处见 JSON；此表“缺口示例”并非完整的子项列表。Q1-04 等同名问题编号不和验收编号混算。

| 验收ID/名称 | 高层状态 | 通过/3 | 当前证据 ID | 最低剩余补验 |
|---|---|---:|---|---|
| Q1-01 视觉规范 | 部分 | 2/3 | QA1、Q1FIX、QCWEB、PAGES | ／逐／6／7／表／面／判／适／用／状／态／，／逐／页／计／算／样／式／/／t／o／k／e／n／例／外／登／记／并／执／行／ |
| Q1-02 宽窄布局 | 部分 | 2/3 | WIN150、QCWEB、Q4FIX、PAGES、QBNATIVE、Q1FIX | ／以／6／7／源／登／记／中／运／行／可／达／者／为／准／，／记／录／尺／寸／/／语／言／/／状／态／ ／o／v／e／r／f／l／o／w／ ／与／操／作／边／界／；／补／表／格／长／内／容／ |
| Q1-03 语言与主题 | 部分 | 1/3 | Q1FIX、Q4FIX、QCWEB、PAGES、COPY、QBNATIVE | ／补／统／一／合／成／档／第／4／维／明／暗／与／语／言／对／应／逐／页／截／图／/／断／言／，／局／部／字／典／纳／入／；／每／个／适／用／表／单／和／列／表／注／入／长／字／段／，／检／查／换／行／/／截／断／提／示／/／无／裁／切／ |
| Q1-04 品牌与视觉层级 | 部分 | 0/3 | P5PKG、PAGES、QA1、Q1FIX、Q4FIX、QCWEB | ／逐／可／达／窗／口／实／际／字／体／/／图／标／/／品／牌／测／量／，／默／认／/／深／浅／资／产／核／对／；／逐／图／表／、／读／数／、／原／报／告／f／l／a／g／和／健／康／卡／复／核／显／示／语／义／；／核／对／所／有／共／享／控／件／及／工／作／台／/／登／录／窗／不／同／状／态／视／觉／ |
| Q1-05 图表与内容密度 | 部分 | 1/3 | D5、Q1FIX、BASEOPS、Q2FIX、QCWEB | ／逐／图／表／核／轴／/／缺／测／断／线／/／零／点／对／比／与／t／o／o／l／t／i／p／，／在／中／英／深／浅／/／窄／窗／执／行／；／固／定／记／录／逐／类／型／/／时／间／窗／/／深／浅／测／焦／点／与／标／签／，／不／以／D／5／替／代／全／部／ |
| Q1-06 物理窗口 | 部分（物理） | 1/3 | QB150、WIN150、PHYS | ／预／约／真／实／多／屏／/／其／他／D／P／I／/／负／坐／标／测／工／作／区／、／d／r／a／g／、／r／e／s／i／z／e／和／按／键／；／按／可／用／支／持／系／统／真／实／观／察／窗／口／、／D／W／M／及／焦／点／，／明／确／不／可／用／环／境／ |
| Q2-01 页面动作完整登记 | 部分 | 0/3 | ACTIONS、PAGES、SCOPE | ／以／6／7／表／面／运／行／可／达／者／逐／动／作／扩／表／并／去／重／，／记／录／扫／描／覆／盖／率／；／全／站／键／盘／与／菜／单／映／射／ ／a／c／t／i／o／n／_／i／d／，／逐／权／限／状／态／负／控／；／默／认／/／显／式／候／选／执／行／记／录／每／项／可／达／、／不／可／达／原／因／及／权／威／命／令／ |
| Q2-02 主次操作层级 | 部分 | 1/3 | ACTIONS、Q2FIX、Q4FIX、QCWEB、PAGES | ／逐／表／单／/／卡／片／/／弹／窗／主／次／按／钮／审／核／，／截／图／+／键／盘／次／序／；／补／各／非／Q／4／目／标／表／单／视／觉／与／焦／点／次／序／ |
| Q2-03 冗余消除 | 部分 | 1/3 | Q2FIX、QCWEB、ACTIONS、Q6SRC | ／完／成／动／作／全／表／，／逐／同／目／标／/／重／复／效／果／判／定／并／核／运／行／；／同／一／路／由／多／入／口／对／照／I／P／C／/／t／o／k／e／n／/／二／次／确／认／/／失／败／与／结／果／，／留／存／理／由／ |
| Q2-04 操作保护 | 部分 | 1/3 | Q2FIX、QCWEB、Q5FIX、Q4FIX、QBNATIVE、P5H | ／各／原／生／命／令／选／择／同／一／操／作／键／/／版／本／，／重／复／提／交／后／核／实／际／行／数／/／流／水／/／回／执／；／当／前／候／选／合／成／导／出／/／备／份／/／A／I／预／览／与／提／交／竞／争／、／数／据／版／本／/／摘／要／校／验／ |
| Q2-05 导航与焦点 | 部分 | 1/3 | PAGES、QCWEB、QBNATIVE、Q2FIX、WIN150、Q4FIX | ／按／导／航／顺／序／、／搜／索／/／隐／藏／换／成／员／逐／状／态／验／证／入／口／与／权／限／负／控／；／按／6／7／入／口／可／达／流／补／返／回／、／删／除／、／筛／选／、／失／败／重／试／焦／点／ |
| Q2-06 候选与权限 | 部分 | 0/3 | PAGES、BASEOPS、QCWEB、QBNATIVE、W12、WIN150、PROV | ／默／认／+／各／f／e／a／t／u／r／e／独／立／启／用／/／撤／权／，／直／接／I／P／C／和／快／捷／路／径／负／控／；／最／新／候／选／合／成／o／w／n／e／r／-／A／/／B／/／A／与／独／立／凭／据／、／缓／存／/／页／面／/／数／据／库／溯／源／负／控／；／检／查／默／认／/／候／选／I／P／C／与／发／行／闭／集／，／直／接／调／用／及／恢／复／旧／许／可／拒／绝／ |
| Q3-01 文字盘点 | 部分 | 0/3 | COPY、PAGES、Q2FIX、Q3FIX、QCWEB | ／按／6／7／可／达／状／态／登／记／所／有／标／题／、／提／示／、／按／钮／、／确／认／与／错／误／；／对／其／余／删／减／/／折／叠／文／案／逐／项／理／由／、／翻／译／与／不／可／删／披／露／审／核／；／全／量／抽／取／可／达／字／符／串／、／标／正／式／/／草／稿／和／需／人／工／评／审／项／ |
| Q3-02 术语 | 部分 | 1/3 | Q3FIX、QCWEB、ACTIONS、COPY、QBNATIVE、PROV、P5PKG | ／建／立／中／英／术／语／词／典／并／逐／页／面／比／较／、／保／留／业／务／语／义／；／按／术／语／表／检／查／设／置／/／导／入／/／导／出／/／安／装／和／候／选／状／态／文／本／ |
| Q3-03 中英同步 | 部分 | 1/3 | Q2FIX、Q3FIX、QCWEB、COPY、QCBUILD、QBOCR、QBNATIVE | ／对／当／前／源／码／全／局／与／局／部／键／差／异／、／动／态／插／值／/／长／文／本／执／行／冻／结／断／言／；／同／一／报／告／/／备／注／在／z／h／/／e／n／切／换／，／原／文／、／r／a／n／g／e／/／f／l／a／g／及／单／位／逐／字／比／对／ |
| Q3-04 状态正确 | 部分 | 2/3 | Q2FIX、QCWEB、Q3FIX、D5、COPY、P5H | ／所／有／状／态／清／单／，／依／次／注／入／I／P／C／失／败／/／候／选／禁／用／/／未／授／权／/／超／时／和／空／值／ |
| Q3-05 错误与帮助 | 部分 | 2/3 | QCBUILD、QCWEB、Q3FIX、COPY、QBNATIVE、PHYS | ／逐／关／键／错／误／真／实／I／P／C／/／拒／绝／/／重／试／、／日／志／/／剪／贴／板／负／控／，／避／免／健／康／正／文／ |
| Q3-06 必要披露 | 部分 | 1/3 | Q3FIX、Q4FIX、QCWEB、COPY、QBOCR、W12、P5H、AUTH、P5PKG | ／按／实／际／选／中／字／段／/／原／件／/／错／误／/／恢／复／/／撤／权／核／对／确／认／与／明／文／结／果／；／仅／合／成／A／I／事／实／/／费／用／未／知／负／控／，／候／选／发／送／预／览／逐／字／段／/／取／消／/／确／认／，／并／审／阅／声／明／文／案／；／实／际／授／权／另／列／Q／8／-／0／5／ |
| Q4-01 组件边界 | 部分 | 1/3 | PAGES、Q6SRC、BASEOPS、Q4FIX、QCWEB、QBNATIVE、W12、Q5FIX | ／逐／组／件／/／I／P／C／追／踪／密／钥／、／业／务／权／限／与／r／e／n／d／e／r／e／r／缓／存／；／负／控／构／造／伪／造／s／c／o／p／e／；／最／新／全／部／敏／感／组／件／关／闭／/／切／换／/／卸／载／，／浏／览／器／存／储／、／对／象／U／R／L／及／I／P／C／回／流／审／计／ |
| Q4-02 表单 | 部分 | 1/3 | QCWEB、Q4FIX、Q5FIX、QBNATIVE | ／逐／所／有／可／写／模／块／字／段／/／格／式／/／边／界／/／E／n／t／e／r／/／E／s／c／及／母／子／表／单／审／阅／；／全／关／键／写／入／延／迟／后／导／航／/／锁／/／切／换／，／原／生／读／取／确／认／数／据／与／草／稿／边／界／ |
| Q4-03 搜索与列表 | 部分 | 2/3 | Q1FIX、QCWEB、WIN150、QBNATIVE、P5H、Q3FIX、Q4FIX | ／逐／页／固／定／数／量／/／空／列／表／/／重／复／/／关／键／词／/／分／页／和／离／页／l／a／t／e／结／果／断／言／ |
| Q4-04 弹窗/抽屉 | 部分 | 2/3 | Q4FIX、QCWEB、QBNATIVE、Q5FIX | ／在／合／成／档／对／其／余／所／有／ ／m／o／d／a／l／/／d／r／a／w／e／r／逐／级／E／S／C／/／锁／/／切／换／和／回／焦／ |
| Q4-05 无障碍 | 部分 | 2/3 | QA1、Q1FIX、QCWEB、Q4FIX、BASEOPS、ACTIONS、PAGES | ／逐／可／达／控／件／的／语／义／名／称／、／A／R／I／A／ ／t／r／e／e／、／S／p／a／c／e／/／方／向／键／和／高／对／比／度／ |
| Q4-06 反馈 | 部分 | 2/3 | Q2FIX、Q3FIX、QCWEB、Q5FIX、COPY、P5H、QBNATIVE | ／各／网／络／与／业／务／入／口／注／入／加／载／/／取／消／/／权／限／拒／绝／/／网／络／失／败／/／实／际／提／交／结／果／ |
| Q5-01 入口与层次 | 部分 | 0/3 | PAGES、ACTIONS、Q6SRC、P5H、BASEOPS | ／按／每／个／注／册／命／令／绘／制／调／用／/／权／限／/／存／储／受／影／响／域／、／反／向／依／赖／检／查／；／最／新／默／认／和／独／立／f／e／a／t／u／r／e／逐／授／权／链／直／接／I／P／C／伪／造／o／w／n／e／r／/／过／期／/／跨／人／负／控／；／扫／描／R／u／s／t／/／V／u／e／ ／m／o／d／u／l／e／ ／g／r／a／p／h／，／记／录／边／界／违／规／与／保／留／理／由／ |
| Q5-02 重复代码 | 部分 | 2/3 | Q2FIX、Q5FIX、EPFIX、QCWEB、WIN150、QCPERF、ACTIONS、Q6SRC、PAGES | ／全／模／块／并／列／命／令／与／状／态／机／，／按／权／限／/／事／务／语／义／决／定／去／留／，／负／控／后／才／收／敛／ |
| Q5-03 死代码和遗留 | 未验 | 0/3 | PAGES、PROV、P5PKG、QCBUILD | ／全／集／扫／描／ ／T／O／D／O／、／引／用／、／静／态／/／动／态／r／o／u／t／e／，／记／录／实／际／出／处／和／决／策／；／核／ ／c／a／r／g／o／ ／f／e／a／t／u／r／e／ ／图／、／动／态／导／入／和／脚／本／入／口／，／删／除／前／用／户／审／阅／/／负／控／；／完／成／分／类／后／仅／安／全／改／动／，／复／跑／现／有／测／试／和／文／件／/／命／令／可／达／性／负／控／ |
| Q5-04 错误码和日志 | 部分 | 1/3 | QCBUILD、QCCONTRACT、Q3FIX、P5H、QBNATIVE、Q2FIX、Q5FIX、Q4FIX | ／从／当／前／合／成／故／障／导／出／日／志／/／诊／断／/／I／P／C／，／逐／敏／感／哨／兵／及／错／误／码／负／控／；／映／射／所／有／重／要／e／r／r／o／r／C／o／d／e／、／返／回／值／及／持／久／化／错／误／审／计／，／保／留／脱／敏／路／径／ |
| Q5-05 并发与生命周期 | 部分 | 2/3 | Q5FIX、QCWEB、Q2FIX、Q4FIX、P5H、BASEOPS、PHYS | ／当／前／默／认／/／候／选／关／键／写／、／外／发／/／锁／事／件／、／撤／销／/／恢／复／中／断／，／比／较／实／际／行／数／/／临／时／文／件／/／审／计／；／物／理／W／i／n／+／L／单／列／Q／8／-／0／3／ |
| Q5-06 依赖与构建 | 部分 | 1/3 | QCBUILD、QCWEB、QCCONTRACT、BASECI、PROV、P5PKG、QCOPACK | ／新／主／线／完／整／默／认／、／组／合／b／i／n／/／l／i／b／、／R／e／l／e／a／s／e／构／建／，／真／实／默／认／E／X／E／闭／集／负／控／；／建／立／实／际／构／建／物／清／单／+／l／i／c／e／n／s／e／原／文／与／n／o／t／i／c／e／s／，／权／利／审／批／单／列／Q／8／-／0／5／ |
| Q6-01 账户/家庭/私密 | 部分 | 0/3 | BASEOPS、QBNATIVE、QCWEB、W12、P5H、D5、Q6SRC | ／最／新／独／立／成／员／A／/／B／/／A／，／注／册／/／重／置／/／锁／定／/／恢／复／失／败／负／控／，／对／照／所／有／数／据／库／/／旧／备／份／哈／希／；／最／新／备／份／恢／复／、／二／次／私／密／授／权／、／误／凭／据／、／作／废／后／权／限／和／原／件／逐／字／节／比／对／；／A／/／B／同／时／药／箱／清／单／/／余／额／一／致／，／成／员／服／药／/／女／性／健／康／记／录／互／不／可／读／，／恢／复／只／作／用／预／期／层／ |
| Q6-02 测量/趋势/日历 | 部分 | 1/3 | D5、EPFIX、Q5FIX、BASEOPS、QBOCR、QCWEB | ／固／定／两／成／员／同／日／多／值／/／跨／午／夜／及／U／T／C／重／复／小／时／，／趋／势／/／日／历／/／恢／复／逐／原／值／校／验／；／最／新／测／量／/／趋／势／/／日／历／按／I／D／回／源／，／记／录／进／入／前／后／行／数／/／版／本／、／锁／定／/／切／换／清／理／ |
| Q6-03 报告/OCR/外部导入 | 部分 | 2/3 | QBOCR、Q5FIX、QCWEB、QBNATIVE、P5H、BASEOPS | ／现／行／ ／A／p／p／l／e／/／C／S／V／/／T／C／X／/／R／2／等／支／持／格／式／的／正／负／控／/／去／重／/／冲／突／/／撤／销／，／原／件／与／备／份／哈／希／ |
| Q6-04 病程/就诊/用药/提醒 | 部分（物理） | 1/3 | EPFIX、Q4FIX、BASEOPS、Q6SRC、D5、QBNATIVE、PHYS | ／最／新／A／/／B／场／景／创／建／关／联／、／撤／销／/／更／正／/／账／实／与／库／存／前／后／核／对／，／所／有／过／期／/／未／知／状／态／负／控／；／预／约／W／i／n／d／o／w／s／可／见／横／幅／、／关／窗／托／盘／后／真／实／到／期／、／W／i／n／+／L／中／性／文／案／、／解／锁／前／零／写／入／ |
| Q6-05 生活/专题/总览 | 部分 | 2/3 | D5、Q4FIX、Q5FIX、QCWEB、BASEOPS、Q6SRC | ／按／每／一／模／块／创／建／→／链／接／/／解／绑／→／查／看／原／值／/／来／源／→／作／废／恢／复／，／断／言／关／联／不／是／自／动／诊／断／ |
| Q6-06 设置/备份/参考/扩展 | 部分 | 1/3 | QBNATIVE、QCWEB、PROV、W12、P5H、PERFNATIVE、QCOPACK、QCBUILD、SCOPE | ／逐／6／9／设／置／真／实／s／c／o／p／e／默／认／/／重／置／，／全／部／备／份／/／导／出／原／生／失／败／，／参／考／库／更／新／/／损／坏／原／字／节／不／变／；／当／前／显／式／合／成／f／e／a／t／u／r／e／复／跑／真／实／原／生／A／2／1／/／H／4／1／、／W／1／2／历／史／相／关／输／出／、／A／I／确／认／/／撤／权／和／天／气／失／败／ |
| Q7-01 冷启动/锁定恢复 | 部分 | 0/3 | QCPERF、Q7RAW、WIN150、BASEOPS、QCWEB | ／固／定／实／际／磁／盘／、／负／载／、／冷／/／热／和／进／入／成／员／阶／段／，／1／0／独／立／启／动／+／3／0／热／态／基／准／；／固／定／同／负／载／分／段／I／P／C／/／r／e／n／d／e／r／时／间／，／确／认／尾／部／预／算／无／退／化／；／不／把／调／用／数／当／耗／时／达／标／；／记／录／冷／/／热／各／成／员／D／B／读／取／计／数／与／进／程／网／络／/／句／柄／、／无／本／机／密／钥／与／外／发／ |
| Q7-02 页面与图表 | 部分 | 0/3 | D5、WIN150、QCPERF | ／固／定／不／同／容／量／与／视／窗／，／热／3／0／次／切／换／/／r／e／s／i／z／e／，／保／留／P／5／0／/／P／9／5／/／最／大／、／C／P／U／/／R／S／S／；／工／作／台／各／模／块／往／返／分／段／、／同／负／载／P／9／5／和／长／任／务／，／保／存／r／a／w／；／用／真／实／合／成／3／种／时／间／窗／追／踪／L／o／n／g／T／a／s／k／/／帧／率／/／C／P／U／，／不／以／截／图／说／明／性／能／ |
| Q7-03 大列表/查询/参考 | 部分 | 1/3 | QCPERF、WIN150、P5H、PERFNATIVE、QCWEB、Q2FIX | ／同／候／选／固／定／W／1／2／ ／4／0／9／6／快／照／分／页／、／实／际／大／列／表／/／多／城／、／P／4／ ／U／I／与／原／生／耗／时／并／列／；／逐／大／列／表／长／查／询／快／速／清／空／/／切／成／员／，／比／较／取／消／前／后／、／离／页／l／a／t／e／不／交／付／与／P／9／5／ |
| Q7-04 OCR/导入/备份 | 部分 | 1/3 | QBOCR、P5H、PERFNATIVE、Q4FIX、Q2FIX、QCWEB | ／按／固／定／合／成／文／件／/／记／录／容／量／3／0／热／+／新／进／程／，／记／录／字／节／、／峰／值／R／S／S／、／容／量／/／失／败／原／子／性／；／测／试／ ／O／C／R／/／导／入／/／备／份／实／际／阶／段／取／消／和／不／能／取／消／说／明／，／核／临／时／文／件／/／数／据／库／完／整／性／ |
| Q7-05 长时运行 | 未验 | 0/3 | D5、QBNATIVE、QCPERF | ／批／准／时／段／进／行／至／少／可／核／实／的／独／立／长／时／压／力／，／记／录／实／际／持／续／时／间／与／操／作／次／数／；／固／定／合／成／脚／本／周／期／采／样／句／柄／/／r／e／n／d／e／r／e／r／资／源／/／计／时／器／，／保／存／前／后／差／；／固／定／运／行／时／间／及／操／作／频／率／，／采／样／曲／线／/／垃／圾／回／收／/／后／期／负／载／，／并／明／确／不／是／1／6／8／h／ |
| Q7-06 包体与资源 | 部分 | 0/3 | QCBUILD、P5PKG、PAGES、QCOPACK、AUTH | ／记／录／d／i／s／t／每／文／件／压／缩／/／实／际／加／载／与／W／i／n／d／o／w／s／分／发／E／X／E／/／模／型／/／D／L／L／体／积／；／b／u／n／d／l／e／分／析／与／网／络／/／资／源／图／、／冷／启／动／对／照／、／保／留／O／C／R／与／模／态／功／能／回／归／；／列／真／实／包／体／全／部／授／权／/／运／行／时／文／件／，／逐／兼／容／模／型／与／资／产／来／源／负／控／ |
| Q8-01 清单与审计终态 | 部分 | 0/3 | PAGES、SCOPE、Q1FIX、Q2FIX、Q5FIX、Q4FIX、EPFIX、PROV、PHYS、AUTH | ／主／代／理／/／用／户／复／核／冻／结／1／4／4／子／项／，／再／逐／补／证／后／状／态／更／新／及／再／评／分／；／汇／总／后／续／所／有／发／现／、／独／立／过／高／风／险／I／P／C／/／真／实／恢／复／，／阻／断／未／覆／盖／的／危／险／能／力／；／用／户／复／核／延／期／决／定／与／具／体／验／收／安／排／，／按／负／责／人／及／日／期／维／护／ |
| Q8-02 自动化回归 | 部分 | 1/3 | QCBUILD、QCWEB、QCCONTRACT、BASECI、CI、SCOPE | ／最／终／合／并／候／选／/／主／线／运／行／完／整／R／u／s／t／默／认／/／显／式／合／并／f／e／a／t／u／r／e／s／、／全／套／P／4／及／现／有／b／r／o／w／s／e／r／清／单／、／实／际／隔／离／N／a／t／i／v／e／；／所／有／当／前／修／复／及／文／档／合／并／一／次／，／固／定／S／H／A／完／整／w／o／r／k／f／l／o／w／实／际／绿／ |
| Q8-03 Windows 真机 | 部分（物理） | 1/3 | QCBUILD、D5、BASEOPS、PHYS、WIN150、QBNATIVE | ／预／约／其／他／1／0／0／/／1／2／5／/／1／5／0／%／与／多／屏／负／坐／标／、／d／r／a／g／/／m／a／x／/／r／e／s／t／o／r／e／、／支／持／W／i／n／d／o／w／s／测／试／；／用／户／授／权／整／机／操／作／时／段／，／在／独／立／合／成／档／依／次／W／i／n／+／L／/／唤／醒／/／真／实／横／幅／/／点／击／，／原／生／写／入／前／后／哈／希／ |
| Q8-04 备份恢复与失败 | 部分（物理） | 0/3 | QBNATIVE、P5H、D5、BASEOPS、W12、PHYS | ／最／新／默／认／+／私／密／显／式／候／选／所／有／恢／复／模／式／，／源／/／旧／包／字／节／、／授／权／矩／阵／、／原／件／/／历／史／逐／条／比／对／；／在／独／立／临／时／p／r／o／f／i／l／e／模／拟／空／间／不／足／/／多／阶／段／中／断／，／不／破／坏／源／和／旧／包／，／逐／字／节／核／验／；／干／净／V／M／使／用／合／成／包／、／新／账／号／/／独／立／私／密／口／令／，／原／字／节／与／权／限／比／对／ |
| Q8-05 交付包 | 阻塞（物理/阻塞/授权） | 0/3 | QCOPACK、PHYS、PROV、AUTH、P5PKG | ／独／立／V／M／快／照／、／断／网／首／装／与／失／败／回／滚／/／卸／载／保／留／，／禁／止／卸／宿／主／运／行／时／；／独／立／s／t／a／g／i／n／g／/／新／t／a／r／g／e／t／、／实／际／c／o／m／p／i／l／e／r／-／a／r／t／i／f／a／c／t／证／明／、／签／前／哈／希／和／闭／集／负／控／；／保／留／旧／日／用／命／令／；／明／确／签／名／/／真／实／升／级／及／法／律／/／医／学／/／模／型／与／运／行／时／再／分／发／批／准／，／独／立／验／证／ |
| Q8-06 文档与冻结 | 部分（授权） | 0/3 | SCOPE、CI、PROV、AUTH | ／r／o／o／t／统／一／回／写／第／三／批／证／据／/／视／觉／规／范／/／原／有／验／收／J／S／O／N／与／r／e／l／e／a／s／e／-／c／h／e／c／k／l／i／s／t／；／保／留／历／史／；／新／m／a／i／n／ ／C／I／实／际／完／成／、／锁／定／源／t／r／e／e／/／产／物／s／h／a／/／必／要／许／可／，／隔／离／安／装／并／保／存／恢／复／路／径／；／用／户／明／确／同／意／日／用／覆／盖／与／目／标／版／本／、／先／可／恢／复／副／本／及／真／实／门／槛／；／正／式／发／行／另／审／批／ |

## 最低补验优先级（先安全、后完整覆盖，不为分数拆题）

### 1. 硬门槛：当前候选权限、原始事实与恢复故障矩阵
- 关联：Q2-06、Q4-01、Q5-01、Q5-05、Q6-01、Q6-02、Q6-03、Q6-04、Q6-05、Q6-06、Q8-04
- 建议负责人：root / Windows隔离环境与原生审查代理（实际排期由主代理/用户确认）。
- 方法与证据：选同一合成A/B/A，普通/私密/共享、记录写入重复/撤销/跨日和原件字节、合成备份与旧许可、原生锁代次、H41/A21，核行数、revision、备份SHA、输出哨兵及失败后无坏发布。优先在最新源SHA实际执行。物理OS见独立门槛。
- 通过/停止约束：实际权限或原始事实失败立刻阻断受影响功能；不为得分放宽原生边界。

### 2. 自动化与来源证据，一次最终主线回归
- 关联：Q5-06、Q8-01、Q8-02、Q8-05、Q8-06
- 建议负责人：root / 工程发布代理（实际排期由主代理/用户确认）。
- 方法与证据：按独立来源准入方案设计并红绿验证默认构建/目标feature/真实EXE；当前源码完整 Rust 默认+显式候选/Release、全部实际登记的browser/P4及合同/真WebView2；主线最终仅一次完整CI，记录源码与产物tree/哈希。现有非正式日用构建合同不拆。
- 通过/停止约束：无默认产物来源证明不封默认稳定候选；无当前主线CI和权限/真实性证据不称收口。

### 3. 视觉、动作、文案、组件逐页全矩阵（不另造功能）
- 关联：Q1-01、Q1-02、Q1-03、Q1-04、Q1-05、Q2-01、Q2-02、Q2-03、Q2-04、Q2-05、Q3-01、Q3-02、Q3-03、Q3-04、Q3-05、Q3-06、Q4-02、Q4-03、Q4-04、Q4-05、Q4-06、Q5-02、Q5-03、Q5-04
- 建议负责人：独立前端/可访问性与代码审查代理（实际排期由主代理/用户确认）。
- 方法与证据：先冻结运行可达表面（67源码入口/状态不等真正页面，69设置；31动作只是样本、6文案问题不是全量）。按四视窗×中英×深浅/高对比度的适用组合，固定长字段、空/错误/加载/忙态/失败/锁代次；每个页面动作/词条/焦点绑定证据ID。按实际调用图分类遗留，无负控不删除。
- 通过/停止约束：不盲目清空注册表/按钮/提示，保留医护来源、授权、明文、风险告知。

### 4. 性能固定样本、峰值与长时资源
- 关联：Q7-01、Q7-02、Q7-03、Q7-04、Q7-05、Q7-06
- 建议负责人：root / Windows性能隔离代理（实际排期由主代理/用户确认）。
- 方法与证据：相同产物、磁盘/显示器/负载/时间窗；7/30/90日、30热/10独立进程、峰RSS/文件大小/句柄；当前已测返回116.13/127.79ms与旧117.63/127.07ms不算明显优胜。保存raw outlier，测连续运行实际时长。固定预算经用户确认，不用估测。
- 通过/停止约束：不以减少一次IPC冒充真实时延达标；未测168小时不声称七天真实运行。

### 5. 独立物理与外部权利门槛（可与工程安全补验并行）
- 关联：Q1-06、Q6-04、Q8-03、Q8-04、Q8-05、Q8-06
- 建议负责人：root + 用户安排物理时段 / 供应商、签名与许可权责人（实际排期由主代理/用户确认）。
- 方法与证据：一次实际多DPI/多屏、Win+L、休眠/唤醒、可见Shell/托盘、隔离干净VM离线安装及便携恢复；不得自动锁机或卸宿主WebView2。真实供应商/AI费用、签名升级、正式声明与再分发审批先获批准。
- 通过/停止约束：没有实际设备/许可排期就保留门槛；请求和取得授权分开，不构造虚假签名或许可。

## 证据目录

证据目录每个条目以当前33000ba处可读的文档或固定候选提交为来源，原始测量或脚本如有链接沿原文追溯；不为历史缺失日志伪造退出码。

| ID | 来源/锚点 | 实测源码与等级 | 范围 |
|---|---|---|---|
| PAGES | [docs/quality/page-inventory.json](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/page-inventory.json) all | fb20490 / plan 3cbad2c · sourceOnly | 67 UI surface/state entries, 69 settings; enumeration not runtime coverage. |
| ACTIONS | [docs/quality/qa-action-inventory.csv](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-action-inventory.csv) rows 2–32 | fb20490 · sourceOnly | 31 sampled logical actions; not all interactive controls. |
| COPY | [docs/quality/qa-q3-evidence.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-q3-evidence.md) L3–68 | fb20490 · sourceAndFunctionProbe | Six bilingual problems; 2,071 global keys/parity and 11 function branches, not all locale dictionaries. |
| QA1 | [docs/quality/qa-q1-evidence.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-q1-evidence.md) L3–51 | fb20490 · chromiumMock | Actual calendar/ref styles, 100/125 text scale, dark/compact layouts; pre-fix observations. |
| Q1FIX | [docs/quality/qa-repair-results.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-repair-results.md) L7–8,13 | 2fc7026; suites rerun at 171b32d · chromiumMock | Calendar contrast/shape/ARIA and reference font/scroll repaired; 26 targeted assertions; window simulator separate. |
| Q2FIX | [docs/quality/qa-repair-results.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-repair-results.md) L9,13 | 2fc7026; suite rerun at 171b32d · chromiumMockAndFunction | Three overview routes, state/read failure/writes, diagnostic focus, reminder name; 9 targeted plus bilingual mock browser. |
| Q3FIX | [docs/quality/qa-repair-results.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-repair-results.md) L9–10,13 | 2fc7026; suites rerun at 171b32d · chromiumMockAndFunction | Authentication feedback, backup list state, copy failures, error directory empty and fixed reminder settings title. |
| Q5FIX | [docs/quality/qa-repair-results.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-repair-results.md) L11,13 | 2fc7026; suite rerun at 171b32d · chromiumMockAndReducer | Detached report commit, owner ABA, 499/500 capacity, sleep/activity repeated-hour ordering; 10 browser and four reducer tests. |
| Q4FIX | [docs/quality/qa-second-batch.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-second-batch.md) L7,14 | 171b32d · chromiumMock+windowsNativeSynthetic | Visit confirmation focus, sleep/activity void focus, TodayAgenda disappearing current focus, two locales/12 modal combinations; actual sleep/activity 8-layout smoke. |
| EPFIX | [docs/quality/qa-second-batch.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-second-batch.md) L8 | 171b32d · functionSSR+windowsNativeSynthetic | Episode repeated-hour UTC, offsets, stable tie, history/void/restore, calendar/restart, 8 layouts; 9 targeted. |
| WIN150 | [docs/quality/qa-second-batch.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-second-batch.md) L9 | 171b32d · physicalObservedWindows | One actual 150% screen client/frame return and position, maximization/restore, scroll and focus; controller 24/24 synthetic separately. |
| QB150 | [docs/quality/qa-local-windows-evidence.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-local-windows-evidence.md) L18–20,29–31 | 2fc7026 and earlier fb20490 · physicalObservedWindows | Initial real mismatch; corrected native round trip on same 150% monitor; ACL scoped read-only. |
| QCBUILD | [docs/quality/qa-second-batch.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-second-batch.md) L10,13–14 | 171b32d; CRLF test repair recorded 33000ba · actualBuildAndNode | 399 frontend, Vue/Vite, Rust default debug build, OCR exe four fixed bytes and DirectML, 27 engineering contract tests. |
| QCWEB | [docs/quality/qa-second-batch.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-second-batch.md) L14 | 171b32d · chromiumMock | 12 named scripts: 6 cloud confirmed and 6 independent local repeats; not physical Windows; no new remote CI. |
| QCOPACK | [docs/quality/qa-second-batch.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-second-batch.md) L10,13–15 | 171b32d/33000ba test-only CRLF · actualWindowsArtifact+nodeContract | Embedded 4 pinned assets, DirectML, packaging before write, 27 contracts; NSIS 13 version probes and Microsoft WebView installer signature not clean install. |
| QBOCR | [docs/quality/qa-second-batch.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-second-batch.md) L15 | 2fc7026; OCR/report product path unchanged by 171b32d · windowsNativeSynthetic | 10-page synthetic OCR 90/90 eligible/found/current/date; 0 missed/wrong column/anchor errors/unflagged mismatch; 13 need review; elapsed 19.624s and 4.206s. |
| QCPERF | [docs/quality/qa-second-batch.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-second-batch.md) L16 | 2fc7026→171b32d · windowsNativeSyntheticTiming | Each 10 new process/profile, 30 query/detail; no OS cache clearing, uneven load; no stable speed improvement, tail retained. |
| D5 | [docs/quality/qa-second-batch.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-second-batch.md) L17 | 171b32d · windowsNativeSynthetic | Actual seven-day synthetic D5 C1–C4, undo, zero/missing, cross-midnight diet, member isolation/recovery; not 168h. |
| BASEOPS | [docs/quality/qa-local-windows-evidence.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-local-windows-evidence.md) L7–9,15 | fb20490 · historicalWindowsNativeSynthetic | 610 lib+53 bin/4 ignored, V2/settings/report/cabinet/family/D5, privacy helper corrected and 176 files, R2/keyboard/reduced-motion; historical baseline. |
| QBNATIVE | [docs/quality/qa-local-windows-evidence.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-local-windows-evidence.md) L35–36 | 2fc7026; not transferred to all current cases · historicalWindowsNativeSynthetic | 7 actual WebView2 V2/settings/ref-range/family/privacy/private/reminders, 219 synthetic files, separate credential, neutral page, simulated reminder, not OS lock or Shell. |
| W12 | [docs/quality/qa-local-windows-evidence.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-local-windows-evidence.md) L10 | fb20490+local 9e70100 · historicalWindowsNativeSynthetic | W12 H41 actual local normal visit/print callback/CSV/JSON sentinel, normal record positive, application lock and A/B/A. |
| PERFNATIVE | [docs/quality/qa-local-windows-evidence.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-local-windows-evidence.md) L13 | fb20490 native; P4 synthetic only · historicalWindowsNativeSyntheticTiming | 240 samples, cache/AI history, loopback first/final/ACK/worker stop; not actual supplier or GUI input. |
| P5H | [docs/32-P5前桌面收尾与验收账本.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/32-P5%E5%89%8D%E6%A1%8C%E9%9D%A2%E6%94%B6%E5%B0%BE%E4%B8%8E%E9%AA%8C%E6%94%B6%E8%B4%A6%E6%9C%AC.md) L57–59 | 98b427f historical native harness · historicalLinuxSQLCipherSynthetic | A21 two restore/old nonce negatives, H40 sleep/TCX import+undo; H41 synthetic sentinel; H42/H43 bounded family/source rights fixture; multi-city 1GiB positive not run. |
| P5PKG | [docs/32-P5前桌面收尾与验收账本.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/32-P5%E5%89%8D%E6%A1%8C%E9%9D%A2%E6%94%B6%E5%B0%BE%E4%B8%8E%E9%AA%8C%E6%94%B6%E8%B4%A6%E6%9C%AC.md) L43–49,53–55 | fd5b3b5/98b427f evidence · sourceAndHistoricalSynthetic | Dependency lock 541 entries, logo license reference, OCR pinned version/bytes, NSIS after-install and updater CAS tests; not full redistribution license inventory or installed app provenance. |
| PHYS | [docs/32-P5前桌面收尾与验收账本.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/32-P5%E5%89%8D%E6%A1%8C%E9%9D%A2%E6%94%B6%E5%B0%BE%E4%B8%8E%E9%AA%8C%E6%94%B6%E8%B4%A6%E6%9C%AC.md) L23–29; docs/quality/qa-local-windows-evidence.md L22–26 | historical open gates · physicalGate | Win+L, suspend, visible Shell, other DPI/multi-screen, VM, hardware printer, full process external observations remain separate; user machine not disturbed. |
| AUTH | [docs/32-P5前桌面收尾与验收账本.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/32-P5%E5%89%8D%E6%A1%8C%E9%9D%A2%E6%94%B6%E5%B0%BE%E4%B8%8E%E9%AA%8C%E6%94%B6%E8%B4%A6%E6%9C%AC.md) L35–39,46–49 | historical open gates · authorizationGate | Supplier/license/AI fees, D6签名, legal/medical content approval; no approval inferred. |
| PROV | [docs/quality/q8-package-provenance-plan.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/q8-package-provenance-plan.md) L3–32 | 2fc7026 plan retained 33000ba · sourceOnlyPlan | Default build source/feature attestation gap recorded/deferred implementation; no candidate package falsely certified. |
| CI | [docs/quality/README.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/README.md) L7,36–37; .github/workflows/main-regression.yml | fb20490 old main CI 51837671567; candidate 33000ba source · sourceAndHistoricalCI | Old main green only; 5+Q4 explicit suites and OCR gate added; not a new main CI run. |
| SCOPE | [docs/quality/qa-second-batch.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-second-batch.md) L3,18; docs/quality/README.md L36–37 | 33000ba evidence-only latest · sourceOnly | Candidate not main or daily; complete 48 case closure not asserted. |
| Q6SRC | [p1/web/src/medication.ts](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/p1/web/src/medication.ts) L17; p1/web/src/agenda.ts L10–33; p1/web/src/HouseholdCabinet.vue L19–40; p1/core/src/desktop_alert.rs L34–38 | source reviewed 2fc7026 · sourceOnly | Medication UTC sorting, agenda natural day and native ordering, cabinet links token/epoch/request generation; no native cross-member execution inferred. |
| BASECI | [docs/32-P5前桌面收尾与验收账本.md](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/32-P5%E5%89%8D%E6%A1%8C%E9%9D%A2%E6%94%B6%E5%B0%BE%E4%B8%8E%E9%AA%8C%E6%94%B6%E8%B4%A6%E6%9C%AC.md) L62–64; docs/quality/qa-local-windows-evidence.md L7 | 98b427f/fb20490 historical · historicalNativeAndCI | Linux isolated native 609 with explicit exclusions; Windows baseline 610 lib/53 bins; not automatic current Rust full default + combined CI. |
| Q7RAW | [docs/quality/qa-native-ui-perf-20261226.json](https://github.com/ybochuan/HealthDesk/blob/33000ba0f994c4f180c8d6a5648a7422ed27d926/docs/quality/qa-native-ui-perf-20261226.json) raw paired baseline/Q-B samples; docs/quality/qa-local-windows-evidence.md L16,32,37 | fb20490/2fc7026 · windowsNativeSyntheticTiming | Repeated observations and tails, no filtered outliers; current performance not judged via one median. |
| QCCONTRACT | [候选提交](https://github.com/ybochuan/HealthDesk/commit/171b32db4a1ce1b55fbb5baf2a48670f282202b1) commit message; docs/quality/qa-second-batch.md L13–14 corroborates local run | 171b32d actual integrated candidate · actualBuildAndNode | Recorded full frontend/build, P4 contract and error-code check; local second batch fills cloud browser/E2 missing exits. |

## 可复算检查与更新规则

运行 `node docs/quality/check-q1-q8-evidence-map.mjs`：比对原 acceptance.json 的原48谓词、权重及ID，检查144个唯一子项、状态/证据引用、得分、域分母与高层状态。此脚本只检台账一致性，不执行产品或伪造测试结果。下一版本逐条更新实际证据/缺口后复算，若相关源码或运行环境改变需补证。由主代理在最终合并时同步 AGENTS、PROGRESS、专项README和正式 release-checklist；本次不修改通用文档或功能、测试、CI、日用安装。

## 2026-12-26 · 最终整合候选 293a855（本机收口）

本文件与同名JSON仍为33000ba历史证据/拟冻结分母，不修改原48/144计分。新增的 [最终同源码工程证据](../34-桌面最终工程收尾验收.md) 直接补齐Q8-05.b此前的默认构建来源证明阻塞，Q8-02.a和Q8-03.a有更新实测。Q8-02.b仍按实际脚本和候选范围判断，主线CI、物理及授权边界保持未验；不自动刷新旧分数或改写95目标。
