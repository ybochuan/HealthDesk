# SD02 T03-B5：恢复与双端合同只读证据（2026-12-30）

基线 2b97404edc7a638e88009beea2a724c464bbbcc3（tree 7783915f747b9c663812b1bef28dffac6b36d102）。云端 Linux 实际 Rust/SQLCipher 合成原生测试；252 个已跟踪输入 Git blob 逐一核验，修改后仅 r3_delivery/tests.rs 接入候选测试模块，新测试 b5_wire_tests.rs。复用 B4 辅助 manifest/锁；辅助 lock SHA256 a305ea87862ba9c5f020d4fd779117479043164a38550c1557b9c3a20ae1049b。未改产品源、schema、marker、IPC、CI、Android、主线、原始历史或运行时权限；没有联网/传输/真实健康记录。测试使用合成 Vault；实际 SQLCipher 并非 mock。现有行为回归直接 GREEN，首轮编译发现测试内两次可变借用而改正顺序，非生产 RED。

## 新增三条
- 冻结 R0 golden 的 weight、sleep_session、daily_steps 逐项通过真实 validate_device/check_batch、pending、明确确认和 receipt，重复同精确请求无第二写；3 条不同 binding 的原有事实仍存在。拒绝 sport_session/sport_ref/activity、schema_version=2 及混合批次，前后 ledger copy 相同；并未增加或定义正式运动 wire。
- cancel 清空 review ticket，旧票不得 confirm；未知批次、错误 binding/generation/member 的查询/确认全拒；显式 reject 后同批重放仍 rejected、无事实写入。这里是桌面 R3 review cancel 而非 Android 持久 outbox CANCELLED。
- 真实普通 Vault 归档恢复到另一合成 profile，原历史 copy 保持、旧 receipt 不授权新 owner，恢复并不自动打开接收窗；显式开启新窗后旧目标映射仍不可查询/确认。没有实现 sport restore/adoption，也未给源身份或 receipt 重签。

## 双端迁移限制（分树静态核对，不是 Android 原生实测）
main 82bbc8e7229e8d1dbb9c54568364e2d34082f494 的 WeightOutbox.kt (7c69d0f0ca2a90e8c1d1f7f1ee6416d62bdfc152) 92–98/134–179 行：claim 只 FROZEN；UNKNOWN/PENDING 只 query（无 body）；取消旧任务不允许 claim。OutboxTables.java (f745d44e19f538e6985377bc90eb3495ee89243d) 73–74 行 blocked 明确排除无 body 的同 revision CANCELLED。因此现有 weight 重新确认语义不能冒充运动发送的更严格历史隔离；运动迁移不得把旧 CANCELLED/UNKNOWN/历史 receipt 当授权或新任务依据。正式 sport sender 尚未实现，Android 未编译、未跑；后续需独立测试与明确新授权。

## T04 尚不放行
B1/B2 仍模型证据，完整 native fact resolver 与 adoption 没有落地；B4 已发现旧 marker 与新表组合的原生只读入口差异，test-only guard 不是产品修复，旧发布 EXE 仍待测；B5 只证明现 R3/普通恢复的回归，运动范围/mapping/隐私和未知版本正式矩阵、旧 release 兼容仍须实现并核验。不得计为完成运动同步或恢复，不分配正式 marker、不开写权限。再审 T04 A 的精确新布局/原子版本切换/事务和备份/恢复前置。

## 本轮运行对照
R3 11/11（已含新增3）；family_backup_tests 23/23（含条件 worker 注册，真正子进程由父用例驱动）；sport_tests 14/14；accounts_sport 24/24。共72条互不重叠的测试注册通过，非全仓回归。SQLCipher 错密码负控有预期日志。main 与候选的 r3_delivery.rs、ingest_contract.rs、ingest_ledger.rs 三个 blob 逐一相同，故本轮现有接受合同可用于主线承接审查；不等于整个 main 已验收。

默认 OFF 注册 681 条，无 B3/B4/B5 专项注册；本次仅列名，不重复宣称执行默认全套。
