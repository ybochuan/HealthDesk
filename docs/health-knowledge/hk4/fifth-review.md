# HK4 第五批医学与权利复核清单 · 2026-12-30

[第五批稿件](fifth.json) 内 articles 为 20 篇新稿，revisions 为沿用第四批原 ID、领域及选题的 7 篇修订稿。每篇各有两段中英对照和医学问题。AI 辅助起草，四项签核仍为空，全部禁止分发。范围限非孕成人概念，不做诊断、筛查安排、正常值对比、剂量或自动换算。

## 新稿审阅顺序

- 甲状腺与内分泌。PTH、TSH、FT3、FT4、总 T3、总 T4、皮质醇、ACTH 共 8 个方向。对照 [TSH](https://medlineplus.gov/lab-tests/tsh-thyroid-stimulating-hormone-test/)、[T3](https://medlineplus.gov/lab-tests/triiodothyronine-t3-tests/) 与 [T4](https://medlineplus.gov/lab-tests/thyroxine-t4-test/) 检验资料，复核调节信号、游离与总量的区别。皮质醇稿需复核采样时刻和标本差异，避免被误用作压力评分。
- 贫血与营养代谢。血清铁、铁蛋白、转铁蛋白、总铁结合力和 25 羟维生素 D 共 5 个方向。按 [铁检查](https://medlineplus.gov/lab-tests/iron-tests/) 与 [铁蛋白检查](https://medlineplus.gov/lab-tests/ferritin-blood-test/) 比对储备、运输、结合能力和炎症干扰，避免把所有贫血归因于缺铁。
- 7 篇检查常识。贫血与铁检查、血细胞比容和血红蛋白、B12 摄入与吸收、MMA、抗体与激素、采样差异、骨代谢。B12 和抗体常识不增加指标数，不覆盖旧血红蛋白或血细胞比容 ID。
- 13 个新增 [NLM 检验页面](https://medlineplus.gov/about/using/usingcontent/) 取页尾更新日，仅用检验科普正文查证，不继承到站内授权百科和第三方图表。修订中沿用第四批 bil 与 hem 两条资料，后者按 [NIDDK 政策](https://www.niddk.nih.gov/copyright) 另审。

## 七篇修订的证据变更

保留原版及其受限提示，按 ID 对应修订版。14 段中重写 12 段，保留 2 段既有证据。下列三篇的原文首页均标示 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)。本批将其信息改写为双语科普，未使用图表，未获原作者背书。逐段链接、版权归属和改写说明随审阅稿展示。许可范围只绑定指定 DOI，不能扩大至期刊或数据库。

| 原稿 | 替代出处 | 复核限制 |
|---|---|---|
| 直接、间接胆红素 | © 2021 Guerra Ruiz AR 等，[胆红素检测综述](https://doi.org/10.1515/almed-2021-0047)，重氮法和尿检段 | 区分反应条件与化学形式，不引入相减公式 |
| 白细胞酯酶、尿白细胞 | © 2021 Advani SD、Polage CR、Fakih MG，[尿液检查综述](https://doi.org/10.1017/ash.2021.167)，化学检查及镜检段 | 不以反应等级换算计数，不由单项决定用药 |
| 尿红细胞、管型、试纸与镜检 | Bunjevac A 等，© Croatian Society of Medical Biochemistry and Laboratory Medicine，[尿沉渣制备比较研究](https://doi.org/10.11613/BM.2018.010707)，方法与结果段。后两篇亦参照 Advani 等 | 红细胞稿收窄至单研究中的离心影响，管型稿改为镜检分类。不能据此规定统一实验流程或推断病因 |

独立审核时需按原 ID、修订摘要、证据版本、结论、审核人及日期留证。上述三篇期刊文献的作者署名、变更说明、第三方材料及中文语义需逐一复核。第四批受限原稿不可恢复为可分发状态。当前没有任何签核或发布入口。

## 离线校验

```powershell
python -B -m unittest discover -s docs/health-knowledge/hk4
python -B docs/health-knowledge/hk4/audit.py --batch 5
python -B docs/health-knowledge/hk4/audit.py --batch 5 --sheet > .p0/HK4-fifth-review.md
```

最后一行只写本地审阅稿。校验不联网，手动点击外链可能留下浏览记录。
