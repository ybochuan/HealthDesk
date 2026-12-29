# HK4 第一批成人科普审阅稿

仅供本地编辑核对。AI 辅助起草，未取得同行、医学、双语或版权签核，禁止随应用、公共知识包和更新包分发。读者端没有接线。本文档的外部链接仅供编辑手动核对，打开后可能留下浏览器或网络访问记录。离线校验不会访问来源站点。

## 本批范围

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

从候选工作树根目录运行。最后一行将包含敏感选题标题的完整审阅稿写到本地已忽略目录，按需运行，不加入版本库。

```powershell
python -B -m unittest discover -s docs/health-knowledge/hk4
python -B docs/health-knowledge/hk4/audit.py
python -B docs/health-knowledge/hk4/audit.py --sheet > .p0/HK4-review.md
```

- 原稿使用 HK4 编辑 ID。topic 引用冻结 v1.1 选题序号，空值表示八域中的独立选题。不能作为疾病编码、成员属性或测量等价关系。
- 核对日期是机器查阅资料的日期。pageDate 保留原页标注的发布、更新或复核日期精度，10 页未确定，保留 null。页面内容会更新，当前摘要只绑定本地文字和来源元数据，不证明远端页面未变动。
- 每次修订先检查差异及依据，重新核对受影响段落和两种语言，再更新 audit.py 的批次摘要。摘要只检测变更。每个审阅段落另有包含上下文、两种语言、出处、适用边界与许可线索的 SHA-256。整批四项审核固定为空，校验器没有签批或打包功能。
- 后续按稿件 ID、段号、摘要、审核范围、审核人和日期单独留证。医学人员核对原文、适用人群和就医措辞，双语编辑复核语义及独立表达，权利审核逐页核对归属、署名、翻译改写及分发条件。内容变化需重审。正文格式校验不能发现所有医学或翻译错误。

## 核查优先级

1. 先复核六个指标的标本与方法语境、三篇检验通识及美国标签的地区限制。参考 [NLM 医学检验资料使用说明](https://medlineplus.gov/about/using/usingcontent/) 和 [CDC 材料条款](https://www.cdc.gov/other/agencymaterials.html)，保留作者署名和原页，第三方材料需单查。
2. NHLBI 与 HHS OWH 共五页未核实适用条款。FDA 仅定位到政策入口。[WHO 版权政策](https://www.who.int/about/policies/publishing/copyright)、[NHS 条款](https://www.nhs.uk/our-policies/terms-and-conditions/) 和 [Cleveland Clinic 条款](https://my.clevelandclinic.org/about/website/terms-of-use) 均需逐项复核。性健康稿优先审阅同意与胁迫、感染防护局限、功能和就医表述。没有个人行为记录、浏览日志或基于成员的推荐。
3. 旧库尿比重三段和体温两段继续隔离。[检验结果通识](https://medlineplus.gov/lab-tests/how-to-understand-your-lab-results/) 仅能支持一般报告阅读，[成人体温测量](https://www.nhs.uk/symptoms/fever-in-adults/) 与 [非接触测温说明](https://www.fda.gov/medical-devices/general-hospital-devices-and-supplies/non-contact-infrared-thermometers) 仅作部位和设备核对线索。仍需逐句核实尿比重与渗透压、采样精度、不同测温部位的限制及原稿权利。两条血糖规则 cn-fpg-venous 和 cn-a1c-ngsp 仍缺可核对的[原文表格](https://rs.yiigle.com/cmaid/1525739)，不据摘要补阈值，既有十条规则继续仅供说明。
