# 医学参考库 · 第一批原始来源与许可证据核查（2026-12-29）

基线候选 dbefaf1393c12efc6d8e83e162ad51fcb98ccfec；catalog SHA256 0717f2fa177689fb31b109765edd88311695e40567c69e43d0ee1537c4b2e8d3。此次是**来源与许可证据**核查，不是临床审核/合规法律意见，也不是新版本发布。未修改正文、数值、参考区间、数据库、许可授权状态、临床状态和可比较规则。结构化覆盖见 [source audit overlay](medical-reference-source-audit-20261229.json)，以同一来源和规则内容指纹绑定冻结目录，保留原快照及未来人工台账。网页内容可能继续变化。

## 1. 首批9/34来源

|来源|核查结果|证据|
|---|---|---|
|中国高血压防治指南2024|原PDF可读，4条规则的数值边界、单位和核心测量系列条件匹配；临床审核与许可未完成|[§4.5.1，表7，p.613](https://jf2.hep.com.cn/1e34185432924b83b4cb75b6f7b61f3a.pdf#page=11)|
|中国血脂管理指南2023|原期刊入口试读受限；中华医学会心血管分会官方发布原文，4条规则核心字段一致（限低危一级预防，非个人控制目标）；权限待核|[分会发布页](https://csc.cma.org.cn/art/2023/3/28/art_619_50122.html)；[原文表3，p.228](https://csc.cma.org.cn/attach/0/96b4e603cee74b7fb208b278aa92bd8b.pdf#page=1)|
|中国糖尿病防治指南2024|分会发布日期2025-01-20和期刊目录可核；原表3/正文受访问限制，空腹血糖与HbA1c两条不标匹配。不能用美国科普代替中国原文|[分会发布](https://diab.cma.org.cn/cn/ncontent.aspx?oid=3042)、[期刊原文入口](https://rs.yiigle.com/cmaid/1525739)、[期刊目录/章节](https://cs.medjournals.cn/article/en/doi/full/10.3760/cma.j.cn115791-20241203-00705)|
|NLM 如何阅读检验结果|页面自述更新2025-09-04；一般解释原则与现有设计一致。24指标73段候选关系未逐段审|[医学检验科普](https://medlineplus.gov/lab-tests/how-to-understand-your-lab-results/)|
|WS/T 402—2024|国家卫健委原文明确2024-05-09发布、11-01实施，替2012版；§4及§5.2.1支持测量条件、受检人群区分，不支持全局通用个人判读；24指标73段候选|[标准原文](https://www.nhc.gov.cn/fzs/c100048/202407/758b8a012f4748c9b23ee48d22d0a79a/files/1733821990523_65339.pdf)|
|NIDDK Diabetes Tests & Diagnosis|页面自述审核2022-07，依据美国指南，作为背景；版本较早且不是中国判读依据|[NIDDK](https://www.niddk.nih.gov/health-information/diabetes/overview/tests-diagnosis)|
|NIDDK The A1C Test & Diabetes|页面自述审核2018-04，作为方法背景，不能据此解除中国规则围栏|[NIDDK](https://www.niddk.nih.gov/health-information/diagnostic-tests/a1c-test)|
|MedlinePlus 尿比重|A.D.A.M.授权百科类别，页面有版权声明；记录来源/链接，不采集、重用百科正文|[原链接](https://medlineplus.gov/ency/article/003587.htm)|
|MedlinePlus 体温测量|同为A.D.A.M.授权百科类别；记录元数据，不采集正文|[原链接](https://medlineplus.gov/ency/article/003400.htm)|

实际目录中全部10条规则 informational。对原血压、血脂表所列数值、单位、比较边界和核心上下文逐字段核对8/8；未覆盖全部临床适用情形、限制条款和译文准确性，另2/10只核实文献身份，待获得合法原版。所有规则均继续只供查阅，不增加自动标记或诊断。既有11/11工程测试仍按原冻结候选，不把本次文档核查记为新的代码测试。

## 2. 版权差异及待整改

[NLM内容使用政策](https://medlineplus.gov/about/using/usingcontent/)把医学检验科普与授权医学百科划分为不同类，前者政策明确允许相关公共领域信息使用并要求来源说明，后者不能据网站域名推导离线复用授权。[NIDDK政策](https://www.niddk.nih.gov/copyright)允许大部分材料再用，但存在第三方、图形及标识例外，不能据此让任何目录内容自动通过许可审核。

两个百科来源关联 `urine-sg` 3段和 `temp` 2段，尚未确认段落具体来源，不能由引用关系断言现有内容侵权，也不能认定已获许可。优先在独立候选检查既有文字是否独立表达，采用明确许可并针对具体陈述的替代原始资料；没有支持的陈述缩减/撤下，保留原始检验数据、range/flag，不使用百科内容作为训练或新库材料。候选来源仅用于后续研究，不视为已经完成替换：

- [WS/T 229—2024 §9](https://www.nhc.gov.cn/wjw/s9492/202407/66f4d4dfa4794d47b5a98cca7bb69785/files/1739781681090_51831.pdf#page=8)支持尿比重报告方法的区分；[NIDDK尿液浓缩背景](https://www.niddk.nih.gov/health-information/kidney-disease/diabetes-insipidus)只用于相应解释，不从示例报告复制参考范围。
- [FDA非接触式红外测温](https://www.fda.gov/medical-devices/general-hospital-devices-and-supplies/non-contact-infrared-thermometers)及[NHS成人体温测量](https://www.nhs.uk/symptoms/fever-in-adults/)可分别用于测量限制与操作背景；仍需核查页面具体再利用条件及剩余陈述，不能混用各部位数值或直接分类。

## 3. 下一步验收门

1. 补首批2条糖尿病规则原文可读证据（正规访问，不绕过订阅/验证）。
2. 处理5段关联授权百科的独立出处；先写逐句出处和权利证据，再依需求做独立表达，不把原文译写直接入库。
3. 其余25来源逐项登记，全部93段建立可核对出处，独立临床与版权复核。从通用信息逐步到测试方法、LOINC/UCUM、标本边界。未经明确核查及必要权限，不启用自动比较、更新和正式发布。

所有新记录只在工程候选的 docs 下，不调用设备、患者档案或生产更新渠道。
