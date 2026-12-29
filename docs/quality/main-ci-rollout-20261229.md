# 桌面 CI 分层正式推进候选（2026-12-29）

本次用户要求推进 CI 拆分。冻结 main f50aacf25121cc007ac95fa923b6a50aa2444809、产品 cae76e58754a0efd96514ecf2ce5a293b0126c17。基于 [f863de2 原候选完整迁移证据](main-ci-desktop-resume-20261229.md)。旧 [PR #18](https://github.com/ybochuan/HealthDesk/pull/18) 已与 main 分叉且不可直接合入，旧 [run30](https://github.com/ybochuan/HealthDesk/actions/runs/52310355969) 四路绿、Release 672通过/3失败/4忽略、aggregate失败保留。新候选只承接f863de2的最小技术路径与原Release测试修复，不把旧历史无关修改带入主线。

本轮额外决定仅一个：**暂不开启 03:43 每日自动 full CI**。减少非必要Windows构建，保留可按需 workflow_dispatch，以及正式 PR、main push、v* tag、merge_group 的完整验证。原 trusted base draft preview 条件与五路聚合严格断言不变；Android独立CI现有影响规则不改（本次含workflow/共享相关路径，仍按保守策略触发完整8模式；不是伪 N/A）。

实际检查：从 f863de2 精确导出当前相关11个源并重算 Git blob，全部相符。既有Node 25/25全通过。修改拓扑测试明确不准自动nightly，初始5/6通过、1/6预期失败；仅删除workflow顶层两行schedule/cron、相应调整既有断言，原四套 Node 测试最终25/25，exit0；真实PyYAML检查7job不变。原七段脚本字节 hash、权限、缓存和Release门均原样。原主线PROGRESS历史只新增本段。

后续单次正式新PR hosted 验证：Windows五路（web-contract, rust-default, candidate-isolated, candidate-p4, release-verify）均success且aggregate verify成功，Android实际适用完整策略通过才算合并候选可决策。测量旧串行与新的 5 路关键路径，若Release实际红保留日志，不缩减核心测试/生产授权。当前未执行本候选 Windows CI，尚无新性能数据，不启日用/发布/生产功能、不修改 main 或分支保护，不应把此文件当通过声明。
