# H9 · 单条手录体重的桌面旧路径原子回执准备（2026-12-29）

冻结产品 main f50aacf25121cc007ac95fa923b6a50aa2444809；实施总纲 V2.1 e5eac8c071facbe85e1a98a7d0f0c65a64e65a7e 和原生接续 3ca2c136f07412cd8a115888fd99acb071219381。依赖前置 H9 Android 原行 overlay 0cddb470、手录展示交集 d83e3bb、E/T08 SQLCipher 切片 9974096，保留其原证据，不复刻/累计。此单独测试候选只为**旧 R0/R3 单条体重的真实原子落账+回执核对的原生前置**；不是新 OD1 receiver、wire、账号授权、生产接线或端到端验证。未修改原 R0/R3、产品代码/IPC/schema、main、CI、实际 Windows/手机。

## 审查看到的具体缺口

- 主线 R3 测试 m3_confirmation_fences_and_atomic_revision_conflict 的阶段 1/2 取消回滚，阶段 3 最终 gate 关闭时已提交、回执未送，原测试为两事件、once=false 且同一 Vault；linked_device_inbox_no_implicit_write_and_durable_one_shot 是 fixture.scale 原场景。accounts_device_tests::m3_scoped_manual_roundtrip 覆盖真实 account route、两事件、已返回回执后的登录/恢复/异成员；R2 lost_reply_then_fresh_accounts_session_recovers_same_receipt_only_in_original_profile 是另一既有文件导入路径。此批不改这些用例、不重跑后宣称新覆盖。
- R3Inbox::confirm 在 IMMEDIATE 事务内按同一原 gate 和 commit_tx 提交，第三 is_live() 在提交后。旧 r2_receipt.ns 是 partition + generation + source namespace，r2_fact.ns 是 partition + source namespace（无 generation）。device_consumed() 查询 :R3:<partition>:*，一次许可已提交后，新代次/来源名字不能重用同一许可；但 device_counts() 精确匹配 receipt partition/gen/ns/instance/bid，随后才验原内容、摘要及 positions。错 locator/读取不到不表示未入账，也绝不构成再次发送授权。E 9974096 已实测真 SQLCipher 分区和 namespace SQL，本批新增 host 重点是这两个原 SELECT **在一次消费跨代与精确 receipt 查找组合上**的区别，而非重复 E 的分区生成/加密/归档测试。
- R0 manual 旧 wire 有原记录 external_id、源版本数字，但没有 Android 原操作 UUID、完整 native digest/作者/原保存时刻。源格式必须保持，不重建缺失字段、更不把 numeric revision 或本地 projected kg 作 H9 ID。旧 R3 合法 replay 的 device_grant/window 不能转授 OD1；r3_local_receipt 先验证真实原当前 member scope，再用 historical_scope 和 copy_guarded 核链，其本机历史回执不等于活设备 ACK。

## 新 host 实证

锁定 17 个源 blob（主线真实 R3/ledger/account grant/receipt/test、R0 contract/样本、Core/lib/Cargo manifest/lock）。源码读取逐字检查。**16/16 主机测试**（SQLite 3.55.0）：

- 8 个 preflight：真源锁定哈希、缺文件/篡改/链接拒绝，固定 HEAD/非 detached/dirty 拒绝，单独合成 git checkout 中仅将精确一个测试追加到原 tests.rs（旧原始字节保留，BASE 用合成 commit 单独验证机械行为，不宣称产品 checkout已编译）。
- 8 个实际原 SQL 测试：从原冻结 ingest_ledger 提取 3 条原始 r2 DDL、device_consumed SELECT 和 device_counts SELECT 原句，不修改；:memory: 只写合成形状行，新库未消费、文件来源不消费、同 partition 旧 gen 已消耗但新 gen receipt 未命中、其他 namespace 不冒旧回执、错 partition/instance/bid 不命中、事务回滚后无消费、只读查询前后 SQLite 序列化一致。合成 payload 仅 {}，不是合法 ledger payload；未构建真实 head/proof 或执行完整 Rust device_counts，不得把存在性测试当作可验证回执。无 SQLCipher/Windows/native Rust 通过，无真实数据/设备。

## 新完整 Core 原生测试（已编写，未编译/运行）

仅在隔离测试树追加 h9_single_receipt_test.rs 内容至既有 p1/core/src/r3_delivery/tests.rs：

**h9_single_manual_once_lost_final_reply_reopen_and_exact_receipt**

1. 原 M3 shape 挑一条合成手录 g，调整为 H9 Android prepared fixture 的同一显示输入 61000.0g、2026-12-29 08:15 Asia/Shanghai (+480)；synthetic external_id 独立，不假称等于 Android 随机 native ID 或已证明同源。调用真实 validate_device 与 canonical digest，预期原值/时间保持、投影 61kg/原日、旧 revision=1，不造 operationId。
2. 用独立 create_dir 随机 temp root 开真实 Vault，人工合成 fixture grant（不是账号认证）、once=true。真实 upload pending、旧 history/receipts/device_consumed 均未持久化；review 原 event/projection 保真。第 3 次原生确认 gate 关闭窗口，预期确切 session.locked、且实际 member 事务已提交；原 R3 回执不得返回 live committed。
3. 保存单事实、单 receipt 原逻辑 JSON 与完整 native chain tail，退出全 Vault/inbox 作用域；重新构建 Vault、登录同一合成 profile（旧 token 拒绝）。精确 device_counts 命中/原 counts 重放、错误 digest 冲突，错旧 namespace/instance/新代次/错历史账号成员绑定 locator 不命中。无窗口时 receipt 拒绝，新合成窗口仅演示旧 R3 exact replay（不是 OD1 或发包）；新 grant 代次或新 batch 被旧 once consumption 拒绝。最终 chain/history/receipt 全等，原数据未被重复落账或重算投影。

**此测试只覆盖直接真实 R3/Vault 内核逻辑**，不触真实 Accounts/device registry/授信证书/接收设备。合成 DeviceGrant、synthetic gate closure 不代表实际合法 current member grant、断网/进程崩溃或物理断电；未实现 H9-B/C、T08、新普通 archive 或 source/target identity mapping。确认回执的真实交付与手机端原 scope 核账还需独立 H9/D + M4 实际隔离联调，不能用合成 replay 宣称“已同步”。

## 复验

先由操作者明确隔离环境，只使用本候选目录外一份真实 f50aacf… 的干净 detached checkout（不操作日用分支）。本机没有 Rust/cargo 编译工具、完整 Core 依赖及 Windows，新增 Rust 样例当前 **0/1 编译/运行**；只做下列源锁和 host 测试。

    python3 preflight.py --snapshot /path/to/frozen-source
    python3 test_preflight.py --snapshot /path/to/frozen-source
    python3 preflight.py --stage /path/to/clean-detached-fixture-checkout

stage 严格拒 HEAD/原 blob/路径链接/分支/dirty/二次添加，不执行 Cargo 或进程联机。完整 Core 条件准备且获批准后，在 staged checkout 的 p1/core 用冻结 Cargo.lock/原构建工具、严格 offline/locked 执行：

    cargo test --offline --locked --no-default-features --lib r3_delivery::tests::h9_single_manual_once_lost_final_reply_reopen_and_exact_receipt -- --exact --nocapture

另跑真实 R3/ledger/accounts 原套件作为回归，不重复累计。真实 Windows 隔离合成 root、实际完整 Rust/SQLCipher、构件/命令/测试失败保留记录，才能将新增 1 项从未验改为 native 合成通过；真实 API36/成员/设备授权与 M4/H8/H9 新合同、T08 等仍需各自门禁。
