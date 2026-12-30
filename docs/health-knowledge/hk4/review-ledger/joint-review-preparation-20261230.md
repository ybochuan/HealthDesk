# HK4 全量审阅准备联合候选（2026-12-30）

独立父 `eff5bbdc6cbe4e224a7eea9a7f5a83699c1f0d2a` （R2实际115/115）；精确附加以下互不重叠的独立证据/文档文件：
- 问题 overlay `079ff8b85593d7fe2949e8f0b5d8e91699fa4068`（4路径）
- 参考提示与来源替换预研 `5e9b370231dc7e0d27b024894f39fab852fd871b`（2路径）

现行237篇、474段、144/144指标方向、161来源 ID /160原页的冻结台账不改变。56个早期缺复核问题已补成独立拟题 overlay，原181历史问题保持；237/237 拟题齐备。R1+R2 初始39缺权利定位均有定位线索/阻断说明，其中2来源有明确复用限制需替换/授权、4篇8段受影响。初始105缺独立概念核查说明中的37条已核对定位，余68（含2受限）；103有日期但性质缺记录中27确认，余76（含10已备注原页展示但性质未明）。两条无日期按原网页未标注日期保留null、核查另记；未确认来源标注待核实。原台账数据与四审批准0保持，不能把来源定位或拟题齐备当医学、双语、权利、编辑通过。统一参考性声明及来源备注方案已单独保存，待双端阅读器后续实施；受限内容不能仅靠免责声明消除复用限制。

## 联合验证

在 Dot 云隔离副本由精确 Git blobs 重建 R2 69个输入、真实激活5路径，再读取6个独立候选文件并逐字核对。Python 3.12.16；执行：

```sh
python -B -m unittest discover -s docs/health-knowledge/hk4
python -B docs/health-knowledge/hk4/review_questions.py
python -B docs/health-knowledge/hk4/source_evidence_r2.py
```

真实全量123/123、零失败、退出0；两入口均exit0。不是把原来多个候选测试重复相加，而是最终组合树单独实际执行。四审0、所有来源权利pending、distribution blocked；未修改正文、原台账、R1或R2、运行库、主线/日用版，未发布或入包。未调用Codex，不占晚间M8。

## 组入的精确文件
- `docs/health-knowledge/hk4/review-questions/README.md`：`b56e2e4c463d73508154d5b364759a4a066c9b87`
- `docs/health-knowledge/hk4/review-questions/questions.json`：`98bf7d23f1caed2fa1473f418399ba60686301ff`
- `docs/health-knowledge/hk4/review_questions.py`：`a66fdebe5a77415419bb9ef572899898a38a1869`
- `docs/health-knowledge/hk4/test_review_questions.py`：`e3b26de62575c1831c11dc6015df9baa0e9f8b25`
- `docs/health-knowledge/hk-reference-disclaimer-and-source-notes-20261230.md`：`b6d9c3594110f394354a5ddc1fc461ee0ee9a9c9`
- `docs/health-knowledge/hk4/review-ledger/restricted-source-replacement-precheck-20261230.md`：`e321795f2470f2cd37620f32dbfb16f56e3a38a3`

进一步核对计划：继续68个旧源概念定位缺项（其中2受限改为独立替代），76日期性质未知继续查证或备注，不造日期；专业逐题比对仍需有证据的编辑、医学、双语、权利决定，不靠数量或免责声明替代。
