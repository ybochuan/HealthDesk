# SD02 / T01：旧运动事务辅助入口（独立候选，2026-12-28）

基线 `d7236fb053034a65c6bc917b3c53c19ba5bff9f7`。仅抽取现有 ActivityEvent 手录与 TCX 事务内核。没有新 sport 事件、表、marker、运行权限、依赖、IPC、UI 或生效开关；未经下一门禁，不合并/发布。

- `activity::manual_in_tx` 读当前事务内的唯一旧事件历史并返回 Replay 或 Appended。公开 `Vault::save_activity` 仍先拒绝 TCX 动作，然后取得原 operation guard，持有唯一 IMMEDIATE 事务：精确重放不提交，仅在返回前验权；新写仍提交前后验权。相同操作不同内容仍冲突。
- `activity::tcx::change_in_tx` 在同一事务内读取、核预期长度并按既有规则规划整批（包括附加/主选/撤销）；两个写入器均通过私有 `append_checked` 完整回放后追加。首条到末条写入都是调用者事务的一部分，任一错误应终止整个外层写入。未改旧业务校验器、序列化器、时钟格式、TCX 归一化、排序或 operation/batch 生成。
- 新测试 `activity::transaction_tests::t01_actual_member_owns_rollback_and_commit` 仅 `test + sport-workbench-candidate`：真实 Accounts/MemberAuthority/Vault、合成成员根、明确外层 rollback/commit、重放与逐字节金样、预期冲突和旧公开入口精确重放。**该完整 crate 测试尚未在 Windows 执行。**

## 此提交的实测边界

1. Dot 云 Linux，原基线 activity.rs / activity/tcx.rs 的实际领域函数、Moment 与共享 exercise：先编译 RED，Cargo 返回 101，仅报告 E0425/E0433（缺 manual_in_tx、tcx::change_in_tx 和 ManualWrite；12 处引用，不是 12 个用例）。
2. 替换为本候选同一源代码片段及测试的 exercise，真实 rusqlite 0.37.0：内存 SQLite、独立磁盘 SQLCipher 4.6.1 分别运行。手录与 TCX 附加/选择/撤销、距离/时间与 RAW 精度、精确重放及 operation/重叠/预期版本冲突、整组 rollback/commit 通过。加密库正确密钥可重开，错误密钥拒读。将金样距离 2.200 改成 2.201 后退出 101；恢复金样 `cargo run --locked --offline` 退出 0。未测试 Windows、实际成员库或真实用户设备。云探针没有假装授权成功：它只运行事务与回放，**不调用或模拟 Accounts/权限**。
3. 源码核对：旧事件与旧 schema SQL、validate/list/insert、ordinary_export 投影、TCX 时间/来源/整批规划和旧测试均未实质变更；两个公开入口保留原事务与 guard 顺序；新内核不创建/提交事务，也不导出公开 API。

## 下一门禁：真实 Windows 合成根

```text
cargo test --manifest-path p1/core/Cargo.toml --locked --offline --lib --features sport-workbench-candidate activity::transaction_tests::t01_actual_member_owns_rollback_and_commit -- --exact
```

另需在本候选精确 SHA 重新执行既有 RB01–08、10 条原生定向回归与默认 OFF 查询，记录实际执行数量、无跳过和 gate。父基线的 18/18 不得复用作本候选成绩。不得用本候选宣称 FIT 已接入、旧 EXE/schema 兼容、真实设备导入、默认放行或整机验证。