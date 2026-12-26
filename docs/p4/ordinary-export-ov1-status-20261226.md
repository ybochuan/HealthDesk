# OV1 第一批 · 普通来源原生投影（7/14 类定向合成通过）

基线 `2e2406626b9cb86d489a8f279396a0e015507fef`，首次云重启前 RED 及未验证恢复检查点 `5a9e87281fec94614c20f7cabd590728281c6a5f`。本提交为**未注册的原生候选模块，七类已独立合成验证；不代表14类交付、生产导出关闭任意旧payload、WA27解除或供应商实际授权。**

## 已实现
- `ordinary_export/contract.rs`: 版本化 deny-unknown-fields 的 request/selection，固定 zh/en、csv/json/print、严格日历日期/64位原生 stamp、14类枚举、全类型 RowRef/正修订、lab report/index、routine 计划与夜睡绑定字段。闭集 optional 字段，真实来源/范围/重复、≤50,000行、print≤10、选择≤4MiB 与文件≤16MiB 有界解码和构建；此批遇剩余七类别/未来 row refs 统一 fail-closed，旧 `data.headers/rows/scope` 不被此合同接受。
- `ordinary_export.rs`: 从账户当前成员 Vault 真正 SQLCipher 的普通已验证快照读取真实测量/确认报告/复查记录。daily 5种值原始精度、时区/场景/时间顺序，筛掉作废；lab 使用已确认 `Report::result` 原始值与版本、无文件名/原件/未选择range/flag；plans用当前普通来源版本重建状态与所选关联编号，源结果作废/恢复后不自动复活旧完成版本。逐项 note/reason 仅选中才输出。当前已开放账户 member name opt-in 通过 native 账户库 display_name 和 revision 查询，非 renderer 值。冷编验证真实 member/token/stamp/记录修订与跨成员时拒绝。
- `labels.rs` 固定当前已有中英标签，跨语言 goldens 用真实 `visit.ts` + `messages.ts` 生成、双边逐 cell 验证；保持 CSV BOM/旧公式保护（仅扩大同一原生 `csv_cell` helper 可见性）、JSON HealthDesk/1 字段和值、行编号/链接、默认匿名。选择乱序时按原生有效记录顺序，绑定 canonical selection、stamp、姓名及生成字节摘要；print只生成内部预览、没有文件字节，用户问题独立且有界。此处未创建一次性许可或发布任何文件；没有可调用 Tauri 入口。
- 合同未来7类（sleep/activity/routine/episode/encounter/medication/reaction）可结构化解析但明确不支持投影。既有正式 Visit/prepare_export/commit_export/文件writer路径未切换，未完成所有类前**禁止将该候选入口注册或使用旧renderer cells作为候选fallback**。最终在同一OV2整合中迁移并废弃旧宽松 API，依据 OV0 [实施/验收契约](ordinary-export-provenance-wa27-20261226.md)，保留业务回归。现有普通文件 writer 来源缺口在当前root/主线仍存在。

## 实际验证（仅随机合成档案）
| 校验 | 结果 |
|---|---|
| 实际 native 先 RED | 6/6 预期失败、未实现 projector，原日志暂存在云端丢失前保全。 |
| 初次恢复编译与试跑 | Rust 实际库冷编4m12s；5/6，唯一失败是测试 golden 查找漏写 `outputs` 层（对照为Null），未修改产品投影。 |
| native GREEN | 9/9、exit0，增量13.20s，测试1.66s；7类 native/各语言匿名实名4份8行逐cell及相同JSON projection；真实CSV公式和精度、范围/版本/stamp/成员、W12已持久哨兵不进输出、未来类型fail-closed、50,001条早拒、print不发表字节等。 |
| 旧 native writer 4正负控 | 4/4：scoped_export、在途撤权回收、H41诊断、私密权限/重锁/跨成员。旧公式及票据语义原样保留。 |
| frontend golden + 全量 | 2/2，初次399/401 两失败为硬编码非错误字面量盘点，按现行脚本同步后 401/401。 |
| frontend build | TS/Vite exit0，20.93s；原有大chunk警告。 |
| 代码盘点 | 官方 --sync/--check exit0；104码/26域/65旧串全部迁移；512非错误标识、1488出现、135文件；对照确认运行业务错误码/旧串/域定义无变化。 |
| 完整 native headless | 实际 618 通过、0 失败、4 忽略，81.39s，exit0；非测试库 `cargo check --lib` exit0（23.40s）。 |
| 未验 | 剩余七类、完整OV2 Tauri IPC/原生确认/重锁/物理Windows/OCR/远程真实许可/WA27。 |

实际命令与首轮失败及复验摘要见 [OV1 raw evidence](evidence/ordinary-export-ov1-green-20261226.txt)，[RED](evidence/ordinary-export-ov1-red-20261226.txt)，[golden](evidence/ordinary-export-ov1-golden.json)。完整 native 测试后仅整理新增测试文件末尾空行，最终精确源码再次定向 9/9（1.93s）并完成非测试库检查。隔离 Linux Rust/SQLCipher harness 去掉 Tauri/OCR宿主依赖与唯一OCR硬件测试；其它 native 源精确相同，181个锁定依赖元组均为原lock 558包子集。任何当前已知文字复制、用户自己将其录入普通备注/OS打印，不属于这个来源投影的内容DLP，不能声称通用明文/再分发禁止已通过。下一批应逐域补齐其余7类及全能投影golden；无破坏的最终切换必须一次通过正式权限、确认和写出回归。
