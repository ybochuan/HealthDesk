# HK4 第六批医学与权利复核清单 · 2026-12-30

[20 篇双语编辑稿](sixth.json) 含 16 个指标方向和 4 篇常识，每篇两段、一个待医学人员复核的问题。AI 辅助起草，独立编辑、医学、双语、权利签核均为空，不得分发。只面向非孕成人一般科普，不提供个体筛查、诊断、治疗或阈值判断。

**部分资料来源于美国 CDC，可在该机构网站免费获取。使用资料与链接不表示 CDC、ATSDR、HHS 或美国政府认可本产品。**

## 逐组核对

| 方向 | 待审问题与原文 |
|---|---|
| 092–095 炎症 | 对照 [CRP](https://medlineplus.gov/lab-tests/c-reactive-protein-crp-test/) 补充说明、[血沉](https://medlineplus.gov/lab-tests/erythrocyte-sedimentation-rate-esr/) 及[降钙素原](https://medlineplus.gov/lab-tests/procalcitonin-test/) 局限。核对超敏方法、炎症和感染的区别，避免用单项结果判断病因、评分或选药。 |
| 096–098 免疫 | 按[免疫球蛋白定量检查](https://medlineplus.gov/lab-tests/immunoglobulins-blood-test/) 核对总 IgG、IgA、IgM 与针对具体病原体的抗体。不能从总量推断感染日期或保护程度。 |
| 099–103 凝血 | 区分 [PT 秒数与 INR](https://medlineplus.gov/lab-tests/prothrombin-time-test-and-inr-ptinr/)、[APTT](https://medlineplus.gov/lab-tests/partial-thromboplastin-time-ptt-test/)、[凝血因子](https://medlineplus.gov/lab-tests/coagulation-factor-tests/) 与 [D 二聚体](https://medlineplus.gov/lab-tests/d-dimer-test/)。复核方法、样本与干扰因素，不提供抗凝剂量或排除血栓的个人结论。 |
| 119–122 肝炎 | 参照 [CDC 乙肝血清标志物及脚注](https://www.cdc.gov/hepatitis-b/hcp/diagnosis-testing/index.html) 核对接种后例外、核心总抗体与 IgM。按 [CDC 丙肝检测](https://www.cdc.gov/hepatitis-c/hcp/diagnosis-testing/index.html) 核对抗体反应性、近期暴露和 RNA 检测。不引入美国筛查安排或组合结果判读表。 |
| 常识 4 篇 | 炎症和感染、凝血时间与因子、[流感抗原与分子检测](https://medlineplus.gov/lab-tests/flu-influenza-test/)、[肝炎抗原与抗体](https://medlineplus.gov/lab-tests/hepatitis-testing/)。不把常识稿重复计入指标覆盖。 |

## 来源与许可

- 10 页 NLM 检验科普和 1 页 [MedlinePlus Genetics 的 FGA 摘要](https://medlineplus.gov/genetics/gene/fga/) 分别对应 [NLM 使用政策](https://medlineplus.gov/about/using/usingcontent/) 公有领域清单内的不同类别。后者更新于 2012 年，仅引用正常功能段解释蛋白转化，专业复审时优先复核时效性。未引用第三方百科、外链正文或图片。
- 2 页 CDC 临床说明按页首日期登记。依[机构材料条款](https://www.cdc.gov/other/agencymaterials.html)保留来源、免费获取及无背书声明，核对原意、翻译与第三方权利。未把页面可访问性当作审核许可。
- 本批按具体来源 ID 绑定两个 CDC 链接及 FGA 摘要，拒绝乙肝与丙肝链接互换或套用 NLM 检验路径。核对日期表示编辑查阅时间，不能替代独立签核。按稿件 ID、段号、摘要、审核范围、原文版次、结论、审核人和日期另行留证。

## 本地校验

```powershell
python -B -m unittest discover -s docs/health-knowledge/hk4
python -B docs/health-knowledge/hk4/audit.py --batch 6 --sheet > .p0/HK4-sixth-review.md
python -B docs/health-knowledge/hk4/audit.py --summary
python -B docs/health-knowledge/hk4/audit.py --batch 4 --summary
```

汇总先校验各批摘要，再按 ID 取指定批次结束时的最新稿件。sources 只计现用正文来源 URL。linkOnly 只计引用已标为仅供核查机构的稿件，数值为零不表示许可已通过。第四批仍有 7 篇，后续采用第五批修订。离线运行不联网，手动点击来源可能留下浏览记录。
