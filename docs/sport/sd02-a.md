# SD02-A · 单场 FIT 的隔离原生验证

起点 bda4c6b41137e094a2147e85ed98ae73cb60469c，速度契约 6967927b9a7bd000bca51192270afde9ffa83448，U07 参考 0a6138637f15bf6f76a06b6ef692248093dc1b1d。原 18 个合成文件的来源与双端重跑命令见 [SD01-B](contract.md)。

## 边界和可执行入口

本批仅在 Rust 的 `cfg(all(test, feature = "sport-workbench-candidate"))` 下编译。p1/core/src/activity.rs 末尾的四行将隔离模块作为子模块加载，以直接调用现有私有的 list、validate 和 insert。inventory.py 对原文件全文和这段固定后缀逐字比较。普通二进制和仅打开 feature 的非测试程序均不编入本批写入器。无新增业务 IPC、Web 改动、真实成员库入口、移动合并、设备或供应商请求。

- p1/core/tests/sport/slice.rs 的 Desk::new 只接受空参数，创建随机临时目录和新 Vault。测试用 profile 标识来自原生 unlock，profile 与会话 lease、OS barrier 代次、单调期限同时有效才允许读写。未实现 Accounts 家庭菜单、真实 WebView 或锁屏事件集成。过期及失效票据在下一次访问时清理，重新登录和关闭时释放。原文件暂存用 Zeroizing，不落盘。
- preview 复用受限 FIT 字节解析器，先检查 4 MiB、20 票、16 MiB 暂存，解析后检查单场 4096 和累计 16384 观测。输入只含授权 token、bytes 与明确核对的固定偏移。UTC 不推定当地时区。未确认、超出 ±14 小时拒绝，不支持可变偏移。展示状态由同一活动校验器和分区内来源身份判断。预览不写数据库，commit 仅接 token、票号、操作 ID、预期事件数。
- 提交以原文件重新计算 SHA256，重新解码并比较规范事实摘要。身份为成员内本地文件分区、文件 SHA、session/0 和来源版本 1。时间向下取起始分钟，跨度四舍五入且至少一分钟，距离 cm 半入到米再表示为三位小数 km。无 GPS，无日步数推算。复用原 ActivityEvent 的 create 投影和 expected=0，sportImport 动作只记入原生 link/operation。这里没有扩展日用事件格式，正式接入前仍需版本化回放及旧修订、导出保护。
- transaction IMMEDIATE 在同一合成 SQLCipher 库中写入候选八表、原活动事件、不可变来源及摘要、圈、分块、关联、主来源、操作和回执。仅测试库使用哨兵 0x53443241，现行 profile_schema 不接受此值。没有分配 +3200。原生 API 只追加，未提供修改源事实的路径。分块按指标最多 256 点、65536 B，保留原样本顺序和真实零/缺测。commit 前在同一事务内比对重建的规范事实、活动事件和回执，撤权或错误回滚。重放仅接受同一成员、操作、票号摘要和预期版本，重新发票须另行核对。撤权后不交付已提交结果，不回滚已成立事务。
- 关闭写连接后按该测试对象自己的路径和口令以 encrypted_db 只读重开，仍由同一会话 guard 授权，重验精确结构、主来源、活动、回执、来源与分块摘要。核对通过后只保留只读连接。这验证数据库连接重开，不证明进程重启后登录已支持新格式。

## 复验

沿用 [SD01-B 的 Linux 隔离清单](contract.md)，使用 Python 3.12、Rust stable 1.101.0、Node 24、JDK 21、Kotlin 2.1.21。Linux 清单在临时目录排除 Tauri 并改用动态 OCR，SQLCipher 与原库代码不替换。根目录运行以下命令，复用构建缓存时可指定同一临时 CARGO_TARGET_DIR。

```bash
python3 docs/sport/inventory.py
python3 -B docs/sport/marker_test.py
python3 docs/sport/schema_test.py
python3 docs/sport/check_native.py
python3 docs/sport/check_native.py --slice
python3 docs/sport/check_native.py --library
node p1/web/scripts/error-codes.mjs --check
(cd p1/web && node --test tests/{activity,activity-overview,tcx,calendar}.test.mjs && npm test)
```

完整桌面工具链另跑 `cargo test --locked --manifest-path p1/core/Cargo.toml --features sport-workbench-candidate --lib activity::sport_slice`。Windows、GLib/Tauri 壳、真实旧版拒写和真实文件均未实测。完整能力仍关闭。

## 实际结果与限制

- 先加入未实现接口的测试，编译失败。首次实现后 5/5。扩充损坏测试后 7/8，发现单改 timer_ms 为零时未与规范事实比对。修复为起止、elapsed、timer、原始事件摘要和精确结构一起复核，同组 8/8。再补预览状态、跨成员转移票据、累计观测上限与提交后撤权，最终 10/10。候选 activity:: 同时跑旧 Activity/TCX 3/3。
- 正向覆盖 base.fit 的 SHA、59000 ms 时段、56500 ms 计时、123456 cm、+08:00 兼容投影 08:00–08:01 和 1.235 km、取消、丢回执核对与同操作重放。terminal.fit 保留终点，limit.fit 跨午夜，4096 个点分成 17 块，最大 256 点。3 份持久化事实均与 Kotlin 黄金字节逐字比较。
- 负控包含 6 个坏 FIT、缺失/越界偏移、错票、取消后提交、票据超时、字节或摘要或解析版本变动、错会话、旧 lease、跨成员、20 张和 16384 观测上限、旧 revision、原生重叠、重复源、操作 ID 换参。写事件后、写来源后、写回执后 3 个失败点均验证结构和数据零残留。另验事务提交前撤权回滚与提交后撤权不交付。损坏读回 12 项逐项独立事务（含计时、活动事件、回执、主源、结构）加独立缺块测试。没有把 16 MiB 暂存峰值、处理器资源、并发压力或真实文件吞吐列为已验。
- 运行时没有读取真实健康档案。夹具使用 U07 清单核对，Rust/Kotlin 速度全域摘要见 [speed.sha256](../../fixtures/sport-contract/v1/speed.sha256)。独立 Rust 契约 3/3，旧 18 份文件摘要一致，6 个 FIT 正例、10 个反例、223 个截断前缀、223 个逐字节单比特改动。版本谓词 6404 项，内存结构 4/4，IPC 237 项（173 无条件、64 条件），错误码检查通过，Web 25/25、全量 420/420。
- 本轮完整 cargo test --offline --locked 加候选 feature 编译在 glib-sys 缺 glib-2.0.pc 处停止。未运行 Windows、桌面 UI、生产打包、移动历史 JUnit 或 R0。未发起远程完整 CI。

## 交接

保留合成围栏。下一步按 SD01 门禁核准正式 profile codec、旧版实际拒写、原生授权生命周期和恢复路径。正式接线前需支持带来源引用的版本化事件、持久回放与主源一致性、旧修订/普通导出的拒绝或兼容策略。再按 SD02-B 推进附加、切主源、撤销和合成备份恢复。TCX/GPX 增强解析、SD03 与 SD04 尚未实施，原有 TCX 路径保持不变。

## 提交前复核

候选隔离清单 --slice 13+2 通过，含 10 项纵切、旧 Activity/TCX 3 项及旧结构 2 项。默认隔离清单 --library 3+2 通过。用同一默认测试二进制按 [SD01 回归过滤器](contract.md) 合并执行家庭、普通导出与恢复两组，共 28/28，默认合计 33/33。两种清单的共同测试不作独立新增覆盖。

开工 main 为 60c81e0c5292b1539a0c7206244ca6dab2437584，提交前回读为其后继 f50aacf25121cc007ac95fa923b6a50aa2444809（115 提交，381 文件）。新增移动端整合、设备传输测试与更新候选等。静态比对 p1/core/src 的 activity.rs、activity/、lib.rs、main.rs，核心 Cargo.toml、Cargo.lock 和 p1/web/src 均无差异。沿原独立候选推进，未合并或变基。后续整合必须重新核对 PROGRESS.md 和 docs/error-codes.json。两边各自将 filesScanned 从 146 变为 147，应按整合树重新 --sync 和 --check，不能直接采用同值。本文测试仅覆盖原候选。
