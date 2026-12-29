# 桌面 CI 分层正式推进候选（2026-12-29）

本次用户要求推进 CI 拆分。冻结 main f50aacf25121cc007ac95fa923b6a50aa2444809、产品 cae76e58754a0efd96514ecf2ce5a293b0126c17。基于 [f863de2 原候选完整迁移证据](main-ci-desktop-resume-20261229.md)。旧 [PR #18](https://github.com/ybochuan/HealthDesk/pull/18) 已与 main 分叉且不可直接合入，旧 [run30](https://github.com/ybochuan/HealthDesk/actions/runs/52310355969) 四路绿、Release 672通过/3失败/4忽略、aggregate失败保留。新候选只承接f863de2的最小技术路径与原Release测试修复，不把旧历史无关修改带入主线。

本轮额外决定仅一个：**暂不开启 03:43 每日自动 full CI**。减少非必要Windows构建，保留可按需 workflow_dispatch，以及正式 PR、main push、v* tag、merge_group 的完整验证。原 trusted base draft preview 条件与五路聚合严格断言不变；Android独立CI现有影响规则不改（本次含workflow/共享相关路径，仍按保守策略触发完整8模式；不是伪 N/A）。

实际检查：从 f863de2 精确导出当前相关11个源并重算 Git blob，全部相符。既有Node 25/25全通过。修改拓扑测试明确不准自动nightly，初始5/6通过、1/6预期失败；仅删除workflow顶层两行schedule/cron、相应调整既有断言，原四套 Node 测试最终25/25，exit0；真实PyYAML检查7job不变。原七段脚本字节 hash、权限、缓存和Release门均原样。原主线PROGRESS历史只新增本段。

后续单次正式新PR hosted 验证：Windows五路（web-contract, rust-default, candidate-isolated, candidate-p4, release-verify）均success且aggregate verify成功，Android实际适用完整策略通过才算合并候选可决策。测量旧串行与新的 5 路关键路径，若Release实际红保留日志，不缩减核心测试/生产授权。当前未执行本候选 Windows CI，尚无新性能数据，不启日用/发布/生产功能、不修改 main 或分支保护，不应把此文件当通过声明。

## 首轮实际 hosted 结果与二次候选

冻结首轮 PR #23 head 3696828633e307466ca9914550bf3daa278d51d2；Windows run 52460692873（44m03s，失败），Android run 52460692895（15m10s，11/11 全绿）。Windows impact 9秒，Web10m44s，隔离20m38s，P4 27m40s，默认4m09s失败，Release43m41s失败，aggregate按设计失败。相对于之前串行73–88分钟仅是本轮失败耗时对比，并非全绿性能证明。

1. 旧 run 52310355969 天气 broker 59/59，28.41s；本轮 57/59，42.55s，两个正向本机回环请求 I/O。四源 blob 完全相同：transport_tls.rs fb8782e、transport_tls_tests.rs 765073e、Cargo.lock 71dd7d1、Cargo.toml 7b05b27。未证明 Windows I/O 根因，保留4s有限截止、全部断言和生产逻辑；仅该 broker suite 单线程调度，不重试或跳过。其他 lane 并行不变。
2. Release 原生676通过、6忽略，二进制57通过、实际链接与OCR model/DirectML读取哈希通过；随后原严格 regular-file provenance 拒绝 DirectML。锁定 ort-sys 2.0.0-rc.15 [上游动态链接实现](https://github.com/pykeio/ort/blob/v2.0.0-rc.15/ort-sys/build/dynamic_link.rs) 先尝试 symlink，再 copy。高置信是链接文件形态，尚无Windows lstat直接证据。新CI helper仅在唯一锁定Cargo build-script linked_paths来源匹配时复制同字节为普通文件，缺失/空/无关/歧义一律拒绝，原provenance文件字节不变。不部署、无生产代码修改。
3. 本地 Node24.24 五组32/32（拓扑两条先分别预期RED→GREEN，DLL helper5/5，实际合成symlink先被原provenance拒绝、再经CLI正规化并验证同hash；BOM/CRLF JSONL兼容，非法JSONL拒绝）。PyYAML实际7 jobs、原4 triggers，原默认与Release冻结脚本仅许可上述增量，其他五路脚本、权限/缓存和聚合语义不变。Windows runner是否具有该链接权限、实际Cargo linked_paths以及原始失败是否消失均须新 hosted CI 证明；实际启动smoke上一轮尚未执行，未宣称合格。
