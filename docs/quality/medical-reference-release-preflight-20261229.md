# 医学参考库离线发布预检（候选）

产品 main f50aacf25121cc007ac95fa923b6a50aa2444809。冻结内置 SQLite blob 3bd3e332473780b0ff5a14206b43ef44c0a07b07，catalog f83bbc197c23899e39a7b74947315265439273b7，实际完整性与目录完全匹配（33指标/34来源/9类别/93双语段落/10条 informational 规则；无可比较规则）。第二轮 Windows Release 参考相关原生 tests 13/13（同源码blob），不是运行中UI、临床审核或正式联网。真实生产更新渠道未部署。

缺口：已核对现有34来源都无结构化核对日期，26仅Web edition/内容包1等标记，93段落缺独立出处ID。单位为原始显示字段、尚无普遍结构化LOINC/UCUM及样本方法映射；不从工程检查推断医学或许可准确性。本候选不修改目录、内置SQLite、医学文本、原值、客户端协议、签名或渠道。

release.py prepare 原来核验 PRAGMA/完整性与版本但不能发现额外结构和坏内容；仅离线发行工具增加一次有界读取、SQLite内存只读校验、锁定当前schema、逐行ID类别及lookup、复用build.validate、重复JSON键，并对**同一经过验证的字节**计算hash；Python需3.11+且SQLite支持deserialize，失败即停，客户端原最终校验保留。真实旧CLI在6个合成坏包均误生成 manifest（RED），修改后全部拒绝且不生成文件；正常固定包 manifest 哈希与原包一致。Python3.12.16/SQLite3.55.0：test_build 4/4、test_release 2/2（包含6负例），build.py --check成功；两个内容blob不变。正式密钥/发布跳过，未构建日用版本。

维护台账先人工核对后填： source_id、source_url、source_declared_version、section_or_rule_id（段落现先以indicator_id+顺序+文本hash固定）、exact_locator、checked_at_utc、checked_by、source_revision_state、replacement_source_id、clinical_reviewer、clinical_review_date、clinical_status、license_evidence_url、distribution_scope、license_status、notes。未知字段留空，临床/许可均待审核；不得从URL或工程测试推导。医学内容及规则变更另行人工审阅，不改变历史报告，不解除 informational 围栏。
