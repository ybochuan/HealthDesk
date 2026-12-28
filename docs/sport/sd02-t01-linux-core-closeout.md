# SD02 / T01 — Dot 云真实 Linux core 合成验收（2026-12-29 CST）

## 结论
精确候选 2518352212ec5e0c0941e72a15eb86c5c0161a16 的真实 Rust 库（Accounts/MemberAuthority/Vault、bundled SQLCipher）通过 19 项指定原生测试：T01 1/1、RB01–08 8/8、既定兼容回归 10/10。默认不带候选 feature 的两项负控查询各 0 匹配、exit 0。候选/默认使用不同真实二进制，测试无忽略。此结果**不是 Windows 正式验收或产品放行**。

### 精确输入与环境
- GitHub 精确 commit；记录的 tree cb526d248608c03d93ad55d30eef44b28e4f78d3，通过 connector 按模块与嵌入附件实际闭包逐 Git blob 校验 217 件，不冒充完整 clone/全 Git tree 校验。首轮 212 件及漏项的原始错误保留，增加 5 个同 SHA 文件，原件未改。
- 官方 Rust 1.100.1 commit 20ddd0171 / Cargo 1.100.1，Linux x86_64。官方 channel / Rust 三组件逐 SHA256 验证；原锁 558 包，按项目 `docs/sport/check_native.py --library` 仅在 scratch manifest 移除 Tauri 壳，OCR 库切换动态加载（不运行 OCR），287/287 保留原锁名称、版本、来源、checksum，无新增。编译四件模型真实锁 SHA 均匹配；严格 `--locked --offline`，2 workers，独立 target 与 synthetic TMPDIR，测试后未留合成临时根。原产品源与原锁前后 byte-identical。
- 原锁 SHA256 98b75387a74939b202807043c811761dc473ff2483d21d58a17449ab7b61ac79；scratch 锁 a305ea87862ba9c5f020d4fd779117479043164a38550c1557b9c3a20ae1049b；217 blob 输入清单 5ec3f2ddd9ee7529241cfda583ece6498419559206e9966e950b13a44cac556f。

### 实际运行（均为本候选）
|命令门禁|观察|
|---|---|
|T01 actual member rollback+commit|1 passed, 0 failed, 0 ignored, 1.23s，cargo exit0，真实旧 ActivityEvent 手录/TCX 金样、回放/冲突、caller rollback/commit、原 marker 未改|
|RB01–08|8 passed, 0 failed, 0 ignored, 16.25s，exit0；真实合成 member/account 与 guard/boundary/backups，不代表实机OS事件|
|旧十项定向|10 passed, 0 failed, 0 ignored, 18.44s，exit0；原日志严格复核了10个具体方法（见 reconcile）|
|默认OFF RB|0 匹配，681 filtered，exit0|
|默认OFF T01|0 匹配，681 filtered，exit0|

候选 test binary 98a8a5c66322f106acdfe347c420306d0f8ca009a07305ee4466d8691153a177；默认 test binary f9d7976fc116fbb6b9af5a0f348f456a06723245719454840af5cead15798660。本次共 19 条正向执行；两个 0 匹配是独立关闭证明，不算正向用例。

### 原始失败记录（始终保留，不重复正测）
1. 第一次实际编译到 core 后因 connector 采集漏同行 #[path] accounts_device.rs 等真正源码，cargo exit 101，未执行 T01。首轮日志 d75a876d0d85266159428376e6e471556e8d502980194ef3a040f8229bc0bc88。补齐同一 commit 的 5 个文件、原 212 blob 全等、锁不变，第二轮编译及真实执行。
2. 10条原生回归原 cargo exit0、10/10，但外层过于严格的同一行解析因两个预期错密钥拒绝的 SQLCipher HMAC stderr 输出跨行，只识别8个显示名而停止。保存原 wrapper RED / 原日志与commands；独立复核原日志完整10个确定测试名、两仅允许负控3条精确HMAC诊断及独立 ok、真实 10/10/exit0、同 binary SHA。复核 SHA edc36e0edbe0c35f4ee10636206b23668d6fef0a7946300713710073d6b7f608，不重复正测。随后仅续跑两个默认OFF。

### T02 承接与剩余门槛
- T02 预案 c21942e779a333d341032f2a6148e64e985a3b92 的 15 项 Python 负控不是真 native。文档明确要求真实 Windows T01 通过后才开始正式 native T02 实现；本 Linux core 结果有价值但不改变门禁。
- T02 后续 native-only 合成 fixture：当前真实 MemberAuthority 在 selector 前冻结；用同一个原始授权和受限 file handle 匹配不可变 bytes、文件 SHA/事实 hash/locator/parser+projection 版本及已授权当地日界；真实 FIT parse/读取前后 + Accounts mutex 复验；票据仅当前 Opened，20票/16MiB总/4MiB件/TTL≤300s 且不续原更短 guard，跨A/B、账号、OS barrier、过期、撤权、路径替换、迟到结果拒绝；实际 SQLCipher 的业务表/历史/receipt/marker/schema/total_changes 均不写。五个真实方法 test-on；default-off 0。真正 Windows picker/reparse、UI/IPC、持久 sport 事件/提交、marker/备份及旧EXE 门禁独立，不提前做。
- Windows 预备未开始正式验证，未来用先前已锁定的独立 Windows checkout（2518352），完整生产原 manifest 执行 `cargo test --manifest-path p1/core/Cargo.toml --locked --offline --lib --features sport-workbench-candidate activity::transaction_tests::t01_actual_member_owns_rollback_and_commit -- --exact`，再同版本 RB/10/默认OFF；此前 Windows 预备未开始真正测试。平台 Tauri/Win32/SQLCipher 文件、物理设备与发布皆未验。未触 Windows、日用、main、CI 或 Codex。

### 独立证据保全
- 原始日志与验收脚本等35件仅留独立云端，原始归档 SHA256 a985b8fc06c566f7e3beffd7d1a64a0a80f02b95f219c241e70215094474319e；不把原始日志、工具缓存、完整执行文件、健康数据或宿主路径放进仓库。
- 持久用户私有检查点 HealthDesk-SD02-T01-Linux-core-20261229-evidence.zip：26件、89,414字节，SHA256 37df322ceb889a0f8a3d454f2b0bf34f82cf5d54d54c95acae154bc17add39ef。已保存且回读字节与ZIP完整性一致；此版本仅含合成证据、路径脱敏日志副本及逐成员原始/脱敏 SHA 映射，不冒充原始日志字节。仓库不记录其访问令牌或内部存储地址。
