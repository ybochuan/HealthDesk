# HK4 第三批医学复核清单 · 2026-12-30

[逐段双语稿及依据](third.json) 仅供独立编辑与专业人员审阅。AI 辅助起草，20 篇均未签核，不得分发。限非孕成人的基础概念，不含成员资料、筛查计划、诊疗算法或推荐。14 个正文来源页与补充复核线索分开计数。

## 审阅方式

在候选根目录运行以下命令。最后一行在本地已忽略目录生成审阅稿，运行时不会打开外部链接。点击来源链接会由浏览器访问外部站点。

```powershell
python -B -m unittest discover -s docs/health-knowledge/hk4
python -B docs/health-knowledge/hk4/audit.py --batch 3
python -B docs/health-knowledge/hk4/audit.py --batch 3 --sheet > .p0/HK4-third-review.md
```

每篇均列适用边界、医学复核问题、两段中英文本、来源定位、版权条款位置及逐段摘要。复核问题与来源元数据一起计入摘要。摘要只校验本地版本，不保证网页仍与查阅时相同。签核另行留存稿件 ID、段号、摘要、审核范围、原文版次、结论、审核人和日期。问题或正文改动后需重审。审阅单不能签发发布许可。

## 待核对的医学问题

| 范围 | 核查依据及限制 |
|---|---|
| 尿液与肾功能 11 篇 | 8 个指标方向和 3 篇检查常识。区分尿肌酐与血肌酐、白蛋白浓度与 UACR、估算与实测滤过率。核实尿亚硝酸盐阴性的局限、尿酮体的严重情况提示是否充分。三项既有 ID urine-acr、creatinine-serum、egfr 均不重映射。 |
| 血糖代谢 5 篇 | 4 个方向与 1 篇报告阅读。核实随机血浆、负荷前后、空腹条件及外源胰岛素的影响。不混用指尖、静脉及传感器结果，不推算剂量。尿糖与尿酮体按尿液样本计入上一行。 |
| 癌症筛查 4 篇 | 以 [NCI 筛查概述](https://www.cancer.gov/about-cancer/screening/patient-screening-overview-pdq) 风险小节和 [Screening Tests](https://www.cancer.gov/about-cancer/screening/screening-tests) 开篇的有效性条件互核。检查筛查与症状就诊、假阳性与过度诊断、检出与死亡风险的区别。不外推美国筛查年龄和频率。 |

### 版本与交叉核对

- [NIDDK 肾病检查页](https://www.niddk.nih.gov/health-information/kidney-disease/chronic-kidney-disease-ckd/tests-diagnosis) 标注 2016 年 10 月复核。已另查 [KDIGO 2024 指南](https://kdigo.org/wp-content/uploads/2024/03/KDIGO-2024-CKD-Guideline.pdf#page=34) 实践要点 1.1.1.1–2，核对有风险或已患慢性肾病人群的两类检查及偶然异常的复查语境。不得推为全民筛查安排。指南只作编辑核查，不复制表格、分期或阈值。
- [NIDDK 糖尿病检查页](https://www.niddk.nih.gov/health-information/diabetes/overview/tests-diagnosis) 标注 2022 年 7 月复核。两页均保留月份精度。[ADA 2026 第 2 章](https://pmc.ncbi.nlm.nih.gov/articles/PMC12690183/) 2.3 仅查到检索片段，全文访问出现人机验证。列为血糖和 A1C 持续明显不一致时的干扰因素复核线索，未作已核全文依据。未修改旧库两条待查血糖规则。
- 正文其余 12 页采用原站更新日。美国公众教育页面仅用于术语、采样和局限说明。若增加地区性建议、概率、阈值或特殊人群内容，需另查目标地区原始指南并独立评审。

## 许可与来源

- 10 页 [NLM 检验资料](https://medlineplus.gov/about/using/usingcontent/) 对应公有领域清单中的检验信息。保留原页署名链接，不延伸至第三方百科、图片或外链。
- 2 页 [NIDDK 材料](https://www.niddk.nih.gov/copyright) 对照复制内容、标识与图形段。核查联合资助及第三方权利例外，保留机构来源，不使用机构标识。
- 2 页 [NCI 材料](https://www.cancer.gov/policies/copyright-reuse) 对照文字复用、原题链接和商标限制。患者版摘要另核原页 Permission to Use This Summary。仅作自主表述的文字参考，不使用图像，不将改写稿标为官方摘要。正式分发前仍需逐项核实署名格式、翻译及许可。
