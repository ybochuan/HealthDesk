# HK4 来源证据补录 R2 · 工程登记（2026-12-30）

本轮冻结观察见 [预检交接](source-evidence-r2-preflight/README.md)，原初稿、带占位符模板与故障历史完整保留。源证据 [source-evidence-r2.json](source-evidence-r2.json)，独立校验器 `source_evidence_r2.py`，不改R1、原始来源及冻结台账。

## 补验结果

精确父 fcb955f1a40f4531edfe6b9f0f5fdb739b8c7206，独立 Dot 云重连后从 Git 重新构造合成隔离目录、69/69输入 Git blob 逐字核对，Python 3.12.16。旧107/107退出0；生成20证据记录（56引用段、8权利阻断段），使用旧 ledger/audit 计算逐源与批次绑定及 canonical SHA256 `f4d425c42afc2141f4f9784bd8162400a0b6f10f7d5b307363a99415b56302c3`。新增8项测试以空验证器 RED（14失败断言、2错误、退出1，未实现行为），独立实际模板写入计算摘要后 GREEN8/8退出0；完整回归115/115退出0。运行 R2 入口返回下列真实计数，旧audit汇总仍237/474/160、144指标、approved0。实际 R2 JSON 文件 SHA256 `cefdd07effa26804ad461eb3343d76714f122e2d72e07cbe639fc4bff39607db`。

- 20/20原网页被研究代理读到；18条原页概念定位、2条仅元数据及明确权利阻断（8段）——源正文不作为AI素材、不分发或入包；只读补证不等同权利批准。
- 日期性质明确12条（含3月精度）、展示日期性质未知6条、无网页日期2条；用户同意日期未注明及来源待核实可备注，原值保留。合计R1+R2 39条旧缺权利定位均已有线索/阻断备注（无缺定位，但权利批准0）；37条概念位置已查，另2来源权利阻断，初始105欠概念核查中余68（含受限2）；103日期性质欠确认中已确认27，余76，其中10已备注展示日期性质未知。
- All 4 reviews are pending; sourceReviewStatus pending; rightsStatus pending. 禁止分发、入包及连接读者，本轮无真实业务或个人健康数据、不改主线和运行库。内部参考声明/缺字段备注并不解决受限来源的权利或医学核查问题。

运行命令（仓库根）：`python -B docs/health-knowledge/hk4/source_evidence_r2.py` 及 `python -B -m unittest discover -s docs/health-knowledge/hk4`。
