# HK0/HK4 第一轮逐项来源、语义及权利线索审查（2026-12-30）
冻结父 `339312ea772235aadbe7a52f9cf8012171e83294`。旧 catalog 原 Git blob `f83bbc197c23899e39a7b74947315265439273b7`，读取 JSON：33 指标/34 来源/93 段/10 informational 规则。依据旧 [e7c8adf 审查](../../quality/medical-reference-source-audit-20261229.md)、[a6e9da1 第七批来源核查](hk4/seventh-source-check-20261230.md)、[专项进度](PROGRESS.md)。本次仅核对正文的陈述和替代出处候选，**不复制受限原文、不改正文、不批准内容、不增加医学阈值、不修改历史/报告 range/flag、不发布**。以下日期为来源自述日期/刊期或本次核查日，不混为临床审核日。

## 1. 旧库五个权利 hold 段：按指标/段序精确绑定
证据分级：A=官方原文明确章节或原机构科普直接读到；B=原研究/综述作者摘要支持但非完全全文审查；C=间接证据/工程政策推论/候选未完整读取。此分级是来源验证层级，不等同临床证据 GRADE 或法律批准。对无关内容不作全面检查。独立医学、双语、权利审核通过均为0。

|旧段及陈述|替代候选来源及精确定位|适用性/差异/剩余风险|
|---|---|---|
|urine-sg / 1：保留小数精度；晨尿或随机尿；测量方法| A：[WS/T 229—2024](https://www.nhc.gov.cn/wjw/s9492/202407/66f4d4dfa4794d47b5a98cca7bb69785/files/1739781681090_51831.pdf#page=8)，2024-05-09 发布、11-01 实施，§9.2.1(a)、印刷 p.6；§7 转引 WS/T 348。A：[国卫通〔2024〕8号](https://wsbz.nhc.gov.cn/wsbzw/article/7/2024/5/409002818fc35ab6018fc35daf200001.html)确认 WS/T 348—2024 取代2011；[全国标准信息平台](https://std.samr.gov.cn/hb/search/stdHBDetailed?id=19F7C41D0A4B4F14E06397BE0A0A9EF9)。|229 明确不同检验方法的报告粒度；保存原报告小数位而非强制填零是软件保真政策。晨尿/随机尿的具体类型可追溯到更新后的348，官方公告确认版本，但本轮未取得发布机构完整正文，暂 C；不可引用已废止2011版。线索：行业协会公开版[§3](https://caivd-org.cn/webfile/file/20241010/2024101010340595595.pdf#page=3)，后续以官方版对读；不指导采样或限水。|
|urine-sg / 2：单个值不等于每日饮水量、滤过率，不能直接换算尿渗透压| B：[Imran et al., J Clin Lab Anal 2010;24:426–430](https://pubmed.ncbi.nlm.nih.gov/21089176/)，DOI 10.1002/jcla.20424，摘要 Context/Design/Results；[Voinescu et al., 2002;323:39–42](https://pubmed.ncbi.nlm.nih.gov/11814141/)，DOI 10.1097/00000441-200201000-00007，摘要 Background/Results/Conclusions；A：[NIDDK Diabetes Insipidus](https://www.niddk.nih.gov/health-information/kidney-disease/diabetes-insipidus)，诊断章节、浓缩功能背景。|原研究显示溶质和方法使相关性不固定，支持不作通用自动换算；不意味着任何医学语境均无估算关系。NIDDK 病种科普仅说明多因素评估，不能单独支撑一般人群饮水/滤过率结论。两句“非每日饮水量”和“非滤过率”需额外方法学直接出处；目前 C/待核，不将该指标作为水量或肾功能自动推断。2010 PMC全文访问验证页，未绕过；版权未核。|
|urine-sg / 3：报告原有 H/L/箭头等、保留区间、标本；缺失不补| A：[NLM How to Understand Your Lab Results](https://medlineplus.gov/lab-tests/how-to-understand-your-lab-results/)（2025-09-04，What is a reference range?）；A：[WS/T 402—2024](https://www.nhc.gov.cn/fzs/c100048/202407/758b8a012f4748c9b23ee48d22d0a79a/files/1733821990523_65339.pdf)（2024-05-09，11-01 实施；§3、4、5.2.1 的人群/方法/标本边界）；229 §9/资料性附录C。|原报告特定参考区间有直接支撑。H/L和箭头的显示含义仍以各报告原标记为准，附录C只示例，绝不能把其数值或报告样式设为通用区间；缺失不补是本项目数据政策，不冒充外部法规。|
|temp / 1：记录部位、计、时间、单位| A：[FDA Non-contact Infrared Thermometers](https://www.fda.gov/medical-devices/general-hospital-devices-and-supplies/non-contact-infrared-thermometers)，2025-06-18 为监管事项 update，非整页医学复审日；Limitations/Proper Use；B：[Niven et al., Ann Intern Med 2015;163:768–777](https://pubmed.ncbi.nlm.nih.gov/26571241/)，2015-11-17，DOI 10.7326/M15-1150，摘要 Study selection。|FDA仅针对非接触式红外设备，不能外推所有部位及全机型。研究摘要比较不同部位/方式支持记录来源；记录时间与原单位是数据保真政策，不是来源规定的记录字段。需补同一原始指南/原始研究对口腔、腋下、耳部各测量条件的证据。|
|temp / 2：不设腋温到核心温度固定偏移；部位不明标未知| B：同 Niven 2015 作者摘要 Data synthesis/Limitations/Conclusion（75项研究，外围与中心测温的差异及研究异质性）；A：FDA上述限制仅辅助红外场景。|作者摘要支持不可用单一偏移保障准确；没有为具体中国家庭设备给出转换值，不从统计区间提取个人修正量；保留未知是数据政策。未取得或校审全部原研究，未作个体温度判断。|

两处指标摘要不属于本轮五段独立正文审查；亦不得因为候选出处而解除摘要或正文门槛。新增候选 ID 建议仅记录在未来审阅 overlay，原 sourceIds 不变：`cn-urine-lab-2024`（229），`cn-urine-specimen-2024`（348，原文待核），`study-usg-osm-2010`、`study-usg-osm-2002`、`fda-ncit`、`study-peripheral-temp-2015`。

**权利**：NLM [使用政策](https://medlineplus.gov/about/using/usingcontent/) 页面更新2026-11-23，明示 A.D.A.M. 医学百科须向原权利方获得健康IT复用许可；可直接链接，不可据可访问性直接摄取。原 `nlm-urine-sg` 和 `nlm-temperature` 的5段全部保持 rights-hold：关联不等于判定侵权，独立表达和替代出处未获审核，不读写或复制百科本文。NLM 医学检验科普为不同类别，仍需确认页面第三方例外；[FDA 网站政策](https://www.fda.gov/about-fda/about-website/website-policies) 的公有领域条款对另有标注材料例外且需注意更新；中国卫生标准公开查阅不自动表示翻译/分发许可；研究摘要/全文公开不等于许可。全部只记录书目信息、事实核对与链接。

## 2. 两条糖尿病规则：原出处持有阻塞
- `cn-diabetes-2024`：中华医学会糖尿病学分会，[官方发布页](https://diab.cma.org.cn/cn/ncontent.aspx?oid=3042)2025-01-20；刊期2025年17(1):16–139，DOI 10.3760/cma.j.cn115791-20241203-00705。实际再次打开[期刊原入口](https://rs.yiigle.com/cmaid/1525739)出现机构/个人全文阅读权限和 CCC 权利申请；[期刊另一入口](https://cs.medjournals.cn/article/en/doi/full/10.3760/cma.j.cn115791-20241203-00705)此轮不可达。第三方索引有全文片段但不视为已确认有权原文；未获取该原表、未绕过限制。
- 有价值的**不同文献**：[Jia et al., Guidelines on primary healthcare for type 2 diabetes in China, 2025](https://fmch.bmj.com/content/13/4/e003765)，国家基本公共卫生服务项目基层糖尿病管理办公室与中华医学会糖尿病学分会组织，2025-12-30，DOI 10.1136/fmch-2025-003765，PMID [41469089](https://pubmed.ncbi.nlm.nih.gov/41469089/)。出版社索引[第2页诊断推荐](https://fmch.bmj.com/content/fmch/13/4/e003765.full.pdf#page=2)、[第4页表2](https://fmch.bmj.com/content/fmch/13/4/e003765.full.pdf#page=4)提供交叉证据；[第12页许可](https://fmch.bmj.com/content/fmch/13/4/e003765.full.pdf#page=12)标注 CC BY-NC 4.0，需适当署名、注明改动并限定非商业；直接打开完整PDF本轮失败，故仅标出版社索引证据（B/C），不作全文/license 批准，也不是原2024版表3。
- `cn-fpg-venous`：现有冻结 rule 的单位、下限及含边界已得到上述不同文献表2支持；其诊断推荐也区分症状、静脉 FPG、毛细血管监测与 CGM。尚需有权原表核对全部上下文/无症状确认/特殊状态排除；不得启用比较。
- `cn-a1c-ngsp`：不同文献表2支持冻结下限、含边界、严格质量控制与标准化测定，但为成人基层指南的补充诊断场景。原 rule 固定 NGSP 是范围限制，不可理解为所有合格标准化体系只有 NGSP；原文完整例外与无症状确认方案尚须核实。不得将不同文献的确认方式套进 2024 原规则。
- **两条均 0/2 原版精确核验，0 医学/权利批准。** 下一步由有合法订阅或原权利方发布版本的人提供第二章表3及相邻正文，核对数值、边界、适用范围、测定、排除、确认、版本；只回填独立审查表与授权证据，再经人工签核，不修改现有值。

## 3. HK4 第七批：三篇六段实际语义定向复核
读取七份原稿 JSON 的 Git blob：drafts ba72831e6383e1a8803ee6ed024333f6bbcb5647、second 06295fd80ed0467e902e0fc97f8bb92408a846e8、third 685482ccd2056d9a98352dd464d9c8f5dcf511c6、fourth b6e6c31b11bb3c2db3c7ddb4d08b007a8f197f0d、fifth 345d3a16fb496c65076c82fb47820ea837e399a0（七个历史修订）、sixth da851f91adf603a1bb7b55b12d6d142042557405、seventh 34b0961781fa0d60bd41126a6e61bd13d8494e8a。七批154篇/308段/105源统计沿用父提交；本次仅以第七批的三个 ID、各段序、已有 source key 做小范围语义核实，不把其余151篇计作已核。

|稿件/段号|官方原页及定位|语义及适用范围|
|---|---|---|
|hk4-fluids 1、2（水及总摄入） / water|A：[CDC About Water and Healthier Drinks](https://www.cdc.gov/healthy-weight-growth/water-healthy-drinks/index.html)，页面更新2026-12-10；Meeting your water intake every day、Your body needs more water when you are。|两段概念支持；白水、其他饮料和食物贡献区分；热环境及活动属于一般条件。第二段“无法完整反映”是基于前述事实的推论；没有固定补水目标、不给用量、不得覆盖个体医疗要求。临床需审成人特殊限制及翻译。|
|hk4-continuity 1、2（睡眠质量） / sleep7|A：[CDC About Sleep](https://www.cdc.gov/sleep/about/index.html)，2024-05-15；Sleep quality、Management、Keeping a sleep diary。|两段概念支持，内容是描述体验，不应根据疲乏/夜醒直接生成诊断或评分；源还区分经常发生的睡眠问题及专业评估。英语“sleepiness after sleep”需编辑核对与原意的程度及时间；未经译审。|
|hk4-evening 1、2（睡前环境/咖啡因） / habits|A：[NHLBI Healthy Sleep Habits](https://www.nhlbi.nih.gov/health/sleep-deprivation/healthy-sleep-habits)，页面更新2022-03-24；常规习惯及 Strategies for shift workers。|两段概念支持，但避免把建议普遍强制化。“下午”属于常规白天作息语境，轮班有不同安排；不是固定咖啡因截止时点，也不能据饮品自动判定失眠原因。源日期较旧，待审是否需更新或补地区适配出处。|

三篇六段均只完成候选出处章节与基本概念关联，独立医学、双语、编辑、权利批准0。[CDC 材料使用政策](https://www.cdc.gov/other/agencymaterials.html)实际可读：公有领域有例外、归属、无背书、内容实质不变及官网免费获取要求；改写/翻译须逐项审定。[NHLBI 政策](https://www.nhlbi.nih.gov/about/contact/trademark-branding-and-logo)区分第三方和格式化素材，机构公有领域线索不自动批准分发、图片、商标、表单。只引用原页及有限事实摘要，不下载媒体、不批量摄取。

## 4. 关闭边界与后续
本轮未跑代码/CI/设备/包，未产生可发布内容。建议先补齐5段逐句独立出处（尤其尿比重非滤过率/饮水量、现行 WS/T 348、各部位测温限制），获得合法2024糖尿病原表；再逐一登记93段原文定位，复核HK4三篇语境、七批受限替代稿、双语及权利。以后以草稿ID/段序/sourceId/版本/原文定位/核查日期/范围限制/待查项/责任签核及冻结指纹单独记录。用户界面可简化归属与原文链接，但后台五段 hold、两规则 informational、全部 HK4 未审核、release gate 维持原状。不得以工程检查或本次来源审查替代任何审批。