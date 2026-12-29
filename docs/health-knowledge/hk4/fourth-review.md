# HK4 第四批医学与权利复核清单 · 2026-12-30

[20 篇双语编辑草稿](fourth.json) 共 40 段，15 个来源页。每篇附一项医学复核问题。AI 辅助起草，未获独立编辑、双语、医学及版权签核，禁止分发。仅限非孕成人基础教育。原文页日期保留日或月精度，查阅日期不代表医学审核日期。

## 医学复核顺序

| 范围 | 复核重点 |
|---|---|
| 尿液检验 7 篇 | 白细胞酯酶、尿红细胞、尿白细胞、管型四个指标方向。另有镜检、上皮细胞、结晶常识。核对试纸与镜检、每视野与每体积、污染与真实发现的区别。不得由此自动判读感染或建议抗生素。 |
| 肝胆 5 篇 | 直接和间接胆红素、前白蛋白三个方向，另有肝功能组合及胆红素去向。重点核对反应方法与化学形式的区别。总量、分项和尿液分别保留，不引入相减公式或营养评分。 |
| 血脂与心血管 8 篇 | Lp(a)、同型半胱氨酸、BNP、NT-proBNP、CK 五个方向。另有血脂分项、脂蛋白运输及急诊复测常识。勿将脂蛋白颗粒与胆固醇含量、两种利钠肽或 CK 与肌酐互换。急诊稿不计入肌钙蛋白 I/T 两个候选方向。 |

- 采样干扰参照 [NIDDK 血尿页](https://www.niddk.nih.gov/health-information/urologic-diseases/hematuria-blood-urine) 的诊断段。[AUA/SUFU 2025 修订指南](https://www.auanet.org/documents/Guidelines/PDF/2025%20Guidelines/MH%20Unabridged%2002.2025FINAL.pdf#page=2) 仅检索到摘要片段，PDF 未能直接打开，待专业人员核对。未据此添加诊断标准。
- 肝胆条目交叉核对 [NLM 肝功能组合](https://medlineplus.gov/lab-tests/liver-function-tests/) 与 [前白蛋白检验](https://medlineplus.gov/lab-tests/prealbumin-blood-test/) 的用途及限制。直接和间接分项仍需核对目标地区实验室方法。
- [肌钙蛋白检验](https://medlineplus.gov/lab-tests/troponin-test/) 仅用于复测概念及紧急求助。复核时特别检查中英两版均不会鼓励等待复测或依据一项结果排除急症。

## 许可隔离

- [MedlinePlus 使用政策](https://medlineplus.gov/about/using/usingcontent/) 分别列明检验资料和授权百科。11 个 NLM 检验页与 2 个 A.D.A.M. 百科页分别记录。另有 1 页 [NIDDK](https://www.niddk.nih.gov/copyright) 和 1 篇 [AAFP 综述](https://www.aafp.org/pubs/afp/issues/2022/0700/office-based-urinalysis.html)，后者日期取期刊 2022 年 7 月期，未虚构具体日。
- [AAFP 使用条款](https://www.aafp.org/about-site/using-aafp-content) 和百科限制涉及 7 篇。直接胆红素、间接胆红素、白细胞酯酶、尿红细胞、尿白细胞、管型和试纸与镜检对照稿，均须另核权利或替换依据。仅留链接和原创解释，不转载原文、图像及表格。其他 13 篇同样未获签核。
- 本批校验来源域名、路径与机构是否相符，独立标记受限条目。该检查只能发现登记错误，不能授予使用权。审核时按稿件 ID、段号、摘要、原文版本、权利范围、审核人及日期另行留证。改写后需重审。

## 本地复查

```powershell
python -B -m unittest discover -s docs/health-knowledge/hk4
python -B docs/health-knowledge/hk4/audit.py --batch 4
python -B docs/health-knowledge/hk4/audit.py --batch 4 --sheet > .p0/HK4-fourth-review.md
```

最后一行只生成本地审阅稿。校验器不联网，手动打开来源链接可能留下浏览痕迹。
