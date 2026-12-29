# 医学参考库维护台账 v1（工程候选）
冻结发布预检候选 dbfd5b2f5e17a6fd80a8875bc32f9ea7a68edd42；catalog blob f83bbc197c23899e39a7b74947315265439273b7、SQLite blob 3bd3e332473780b0ff5a14206b43ef44c0a07b07 均保持原样。生成器仅读取目录、输出到 stdout，不访问网络/个人数据，不修改医学正文、规则、数据库、生产入口、签名或 CI。快照含来源声明、指标/段落/规则关联和内容哈希，不复制段落正文或阈值值域。

|对象|数量|人工状态|
|---|---:|---|
|来源|34（26个声明Web edition）|未核对|
|指标|33|原目录维持|
|双语段落|93|无单独核实出处；候选为所属指标来源|
|规则|10（3个声明来源）|原informational；未临床核对|

用 source id + metadataSha256、段落 indicatorId/position + contentSha256、规则 ID + hash 定位；内容或顺序变更需重新核对；任何声明出处不能等同核实。先审有明确规则的三个来源（4+2+4条）和覆盖较广的 nlm-results / cn-reference-intervals-2024，再逐段核对实际来源和出处、版本、日期、许可。未知项保留 null；不要覆盖已有人工审核；审核记录独立保存，生成新版本快照先对比差异。严禁据 URL/title 推断医学准确性、商业发布许可。

在 p1/core/medical-reference 运行：
```bash
python -B -m unittest -v test_build.py test_release.py test_maintenance_inventory.py
python -B build.py --check
python -B -X utf8 maintenance_inventory.py > inventory.snapshot.new.json
```
独立云端 Python3.12.16 / SQLite3.55.0 实测 11/11（前批6+本批5；新测试含7个坏引用/字段/重复ID负例及重复JSON键、合法变更后94段、单段指纹变化）。固定快照 SHA256 41bcf34666ebcc3560fff40b32b9fce639ce69ac4184eee6411f134d4be59755（UTF-8 LF），已独立复算。冻结基线测试单独执行，不注册全局CI。仅工程验证；不宣称临床、版权、来源网页可用性或正式发布通过。
