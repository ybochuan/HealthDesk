# HK4 成人科普审阅稿

仅供本地编辑核对。AI 辅助起草，未取得同行、医学、双语或版权签核，禁止随应用、公共知识包和更新包分发。读者端没有接线。本文档的外部链接仅供编辑手动核对，打开后可能留下浏览器或网络访问记录。离线校验不会访问来源站点。

## 第九批 · 2026-12-30（仅离线工程核对，待人工审阅）

[第九批原稿](ninth-editorial-candidate.json) 新增 12 篇、24 段、6 个原始来源，其中新增候选指标方向 10 个：TIR、静息心率、HRV-SDNN、HRV-RMSSD、肺活量、FEV1、FVC、FEV1/FVC、睡眠效率、入睡后清醒时长；男性与女性膀胱健康各 1 篇。前八批正文及快照不变。候选累计 178 篇、356 段、121 个不同来源，指标 91/144，男性 3 篇、女性 4 篇。两性 18 篇不变。未新增诊断阈值、处方、评分或身份映射。

6/6 原始网页已核对正文、原页日期类型和出处；PLOS 论文 CC BY 4.0 链接已核，ATS 论文原刊页 CC BY-NC 4.0，JCSM 原文明确 AASM 版权而未确认重用许可；稿件仅依据事实独立表述，四审均为空，禁止分发。CDC、NHLBI、NIDDK 机构版权政策已查，不复用第三方图像或动画；NIDDK 原页只标复核月份。JCSM 收录日与线上首次发布日期不能混用。HRV 与睡眠研究不作为消费设备验证，肺量测量技术声明不作为自助诊断规则。既有摘要的 linkOnly 字段沿用旧批对 AAFP/A.D.A.M. 的历史定义，不是对其他来源许可的批准。

独立云端 Python 3.12.16：旧批 48/48，RED 新增 7 项测试出现 10 个失败断言（尚未注册且范围检查未达到预期），退出 1；GREEN 7/7，退出 0；完整 55/55，退出 0。九批逐项 summary 调用退出 0；旧批 8 原 JSON 及 8 原测试文件 Git blob SHA 共 16/16 逐字节与父提交一致。仅结构、冻结摘要、未签核和来源边界工程检查，绝非医学验证。使用 `--batch 9` 复查。

## 第八批 · 2026-12-30（仅工程核对，待人工审阅）

[第八批原稿](eighth-editorial-candidate.json) 新增 10 个指标方向（BMI、腰围、腰臀比、体脂率、骨骼肌量、无机磷、血液总 CO₂、淀粉酶、脂肪酶、SpO₂），男性前列腺及女性围绝经期基础教育各一篇，共 12 篇、24 段、10 个来源。候选累计 166 篇、332 段、115 个不同来源，指标 81/144，男性 2 篇、女性 3 篇。既有七批历史摘要不变。本批官方来源或原始论文 10/10 页面已核对题名、内容定位与日期；权利和医学等四审均未签核，批准 0，禁止分发且不进入读者或知识包。具体原页日期类型及许可线索保留在 JSON；NIDDK 仅精确到月，不能伪造日期。2026-12-30 独立云电脑 Python 3.12.16 离线审计基线 41/41，新增回归 RED 7 项测试出现 9 个失败断言（未注册、范围拒绝未达到预期），GREEN 7/7，全部 48/48；仅工程结构和冻结摘要验证，不代表专业审核。使用 `--batch 8` 复查。

## 第七批 · 2026-12-30（仅工程核对，待人工审阅）

[第七批原稿](seventh.json) 和 [工程验收及待审清单](seventh-review.md) 新增运动训练、营养、睡眠心理各 6 篇，共 18 篇、36 段、11 个原稿来源。七批按最新修订累计 154 篇、308 段、105 个不同来源；三域各 8 篇，指标覆盖仍为 71/144，疾病与预防仍为 38 篇。审核通过 0。原第七批双语正文、出处、日期及许可线索均未修改；本次离线工程校验没有核查外部网页或临床事实，禁止分发。使用 `--batch 7` 复查，`--summary` 新增八领域计数，历史摘要原键与各批审阅稿保持不变。

## 第六批 · 2026-12-30

[第六批稿件](sixth.json) 和 [医学与许可清单](sixth-review.md) 新增 16 个炎症、免疫、凝血及感染检查指标方向，另有 4 篇常识。六批按最新修订统计 136 篇、272 段、94 个不同来源。指标覆盖 71/144 个候选方向，疾病与预防域 38 篇。审核通过 0。运行 `python -B docs/health-knowledge/hk4/audit.py --summary` 汇总，附加 `--batch N` 可查看截至第 N 批的历史状态。

## 第五批 · 2026-12-30

[第五批原稿与修订](fifth.json) 和 [复核清单](fifth-review.md) 新增 13 个指标方向和 7 篇常识。第四批 7 篇受限稿件有独立修订版，不重复计数。按 ID 采用较新稿件，五批合计 116 篇、232 段、81 个不同来源（含旧版本共 84 个）。指标覆盖 55/144 个候选方向，疾病与预防域 34 篇，审核通过 0。使用 `--batch 5` 验证前四批摘要及修订范围。

## 第四批 · 2026-12-30

[第四批原稿](fourth.json) 和 [复核清单](fourth-review.md) 新增 12 个指标方向、8 篇常识。四批累计 96 篇、192 段、68 个不同来源页。指标覆盖 42/144 个候选方向，疾病与预防域累计 27 篇。独立审核通过 0。第四批 7 篇含受限来源，审阅稿逐篇标注。使用 `--batch 4` 复核完整批次序列。

## 第三批 · 2026-12-30

[第三批稿件](third.json) 和 [医学复核清单](third-review.md) 新增 12 个指标方向及 8 篇检查、筛查常识。三批累计 76 篇中英草稿、152 段、53 个不同来源页，指标覆盖 30/144 个候选方向，疾病与预防域累计 19 篇。通过审核 0 篇。校验第三批时会先验证两批历史摘要，再核对跨批 ID、指标方向及共用来源。第三批命令使用 `--batch 3`，详见复核清单。

## 第二批 · 2026-12-29

[第二批稿件及证据](second.json) 共 20 篇、40 段。与首批合计 56 篇、112 段、39 个不同来源页，仍为 0 篇通过审核。

- 12 篇血液检验科普，覆盖中性粒细胞绝对计数和百分比、MCH、MCHC、MPV、网织红细胞、球蛋白、血尿素氮、血氯、总钙、离子钙和血镁。两批合计覆盖 18/144 个候选方向。仅解释测量对象和阅读限制，不做项目映射或计算。
- 8 篇预防常识，含洗手时机和步骤、咳嗽礼仪、空气流通、生熟分开、烹调温度、感冒与抗生素、剩药共用问题。两批疾病与预防域累计 11 篇。
- 第二批 9 个 NLM 检验页面和 5 个 CDC 页面均有日期。蛋白页与第一批共用，跨批核对来源和机构信息。第二批日期取 NLM 页尾更新日、CDC 页首日期或复核日。信息可能变化，复核时需重读原页。
- **来源含 CDC，原资料可在机构官网免费查阅。使用与链接不表示 CDC、ATSDR、HHS 或美国政府认可本产品。** [CDC 条款](https://www.cdc.gov/other/agencymaterials.html) 第 1–4 项要求注明来源、无背书、保留原意和免费获取声明。双语表达、第三方材料仍须逐一核查。[NLM 内容政策](https://medlineplus.gov/about/using/usingcontent/) 中 Medical Tests 与外部授权百科的适用范围不同，仅引用前者，不复用图表或第三方正文。

## 第一批范围

[原稿及出处](drafts.json) 包含 36 篇、72 段中英对照稿。按成人一般科普选题，每段对应一张原网页及页内小节或语义定位。资料类型为检验科普、公众健康教育、标签说明、工作定义或事实清单。没有将科普页面作为诊疗标准。

| 领域 | 稿件 | 本批范围 |
|---|---:|---|
| 指标 | 6 | MCV、ALP、总蛋白、白球比、血钾、血钠。对应 144 个候选方向中的 6 个，未创建临床指标 ID |
| 疾病与预防 | 3 | 参考区间、区间的局限、定性检测 |
| 运动训练 | 2 | 谈话测试、相对和绝对强度 |
| 营养 | 2 | 美国标签的份量和糖 |
| 睡眠心理 | 2 | 睡眠分期、压力支持 |
| 男性 | 1 | 勃起相关术语 |
| 女性 | 2 | 周期起点与变化 |
| 两性与性健康 | 18 | 覆盖 v1.1 全部 12 组选题，含同意、强迫、双方感受、功能困扰、避孕、感染、常见误区与求助 |

## 离线复查

从候选工作树根目录运行。最后两行将包含敏感选题标题的完整审阅稿写到本地已忽略目录，按需运行，不加入版本库。

```powershell
python -B -m unittest discover -s docs/health-knowledge/hk4
python -B docs/health-knowledge/hk4/audit.py
python -B docs/health-knowledge/hk4/audit.py --batch 2
python -B docs/health-knowledge/hk4/audit.py --batch 2 --sheet > .p0/HK4-second-review.md
python -B docs/health-knowledge/hk4/audit.py --sheet > .p0/HK4-review.md
```

- 原稿使用 HK4 编辑 ID。topic 引用冻结 v1.1 选题序号，空值表示八域中的独立选题。不能作为疾病编码、成员属性或测量等价关系。
- 核对日期是机器查阅资料的日期。pageDate 保留原页标注的发布、更新或复核日期精度，首批 10 页原待核，现余 2 页未确定，保留 null。页面内容会更新，当前摘要只绑定本地文字和来源元数据，不证明远端页面未变动。
- 每次修订先检查差异及依据，重新核对受影响段落和两种语言，再更新 audit.py 的批次摘要。摘要只检测变更。每个审阅段落另有包含上下文、两种语言、出处、适用边界与许可线索的 SHA-256。整批四项审核固定为空，校验器没有签批或打包功能。
- 后续按稿件 ID、段号、摘要、审核范围、审核人和日期单独留证。医学人员核对原文、适用人群和就医措辞，双语编辑复核语义及独立表达，权利审核逐页核对归属、署名、翻译改写及分发条件。内容变化需重审。正文格式校验不能发现所有医学或翻译错误。

## 核查优先级

1. 先复核六个指标的标本与方法语境、三篇检验通识及美国标签的地区限制。参考 [NLM 医学检验资料使用说明](https://medlineplus.gov/about/using/usingcontent/) 和 [CDC 材料条款](https://www.cdc.gov/other/agencymaterials.html)，保留作者署名和原页，第三方材料需单查。
2. 已补 [NHLBI 版权问答](https://www.nhlbi.nih.gov/about/contact/trademark-branding-and-logo)、[OWH 转载与翻译问答](https://womenshealth.gov/contact-us) 和 [FDA 版权段](https://www.fda.gov/about-fda/about-website/website-policies)，逐项限制见稿件中的 publishers。首批六个 NLM 检验页和两个 OWH 页面已补原页日期。[FDA 标签说明](https://www.fda.gov/food/nutrition-facts-label/how-understand-and-use-nutrition-facts-label) 未核到更新日，[WHO 工作定义](https://www.who.int/teams/sexual-and-reproductive-health-and-research/key-areas-of-work/sexual-health/defining-sexual-health) 中 2006 年日期属于所链接报告，不能充当网页日期。[WHO 版权政策](https://www.who.int/about/policies/publishing/copyright)、[NHS 条款](https://www.nhs.uk/our-policies/terms-and-conditions/) 和 [Cleveland Clinic 条款](https://my.clevelandclinic.org/about/website/terms-of-use) 均需逐项复核。性健康稿优先审阅同意与胁迫、感染防护局限、功能和就医表述。没有个人行为记录、浏览日志或基于成员的推荐。
3. 旧库尿比重三段和体温两段继续隔离。[检验结果通识](https://medlineplus.gov/lab-tests/how-to-understand-your-lab-results/) 仅能支持一般报告阅读，[成人体温测量](https://www.nhs.uk/symptoms/fever-in-adults/) 与 [非接触测温说明](https://www.fda.gov/medical-devices/general-hospital-devices-and-supplies/non-contact-infrared-thermometers) 仅作部位和设备核对线索。仍需逐句核实尿比重与渗透压、采样精度、不同测温部位的限制及原稿权利。两条血糖规则 cn-fpg-venous 和 cn-a1c-ngsp 仍缺可核对的[原文表格](https://rs.yiigle.com/cmaid/1525739)，不据摘要补阈值，既有十条规则继续仅供说明。
