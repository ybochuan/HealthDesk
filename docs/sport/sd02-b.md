# SD02-B · 多来源与恢复的合成验证

起点为 [SD02-A](sd02-a.md) 的 87d2da522d95533ac8d299ab111758c15111ad98。工作分支 candidate/sport-workbench-v2-sd01。远端 main 回读 f50aacf25121cc007ac95fa923b6a50aa2444809，沿用上批记录的差异和 60c81e0c 原取证树，未合并或变基。

## 入口和边界

只在 Rust 库测试同时启用 sport-workbench-candidate 时编译。测试从原生 Desk 新建隔离 Vault，调用真实活动事件校验和 SQLCipher。默认构建、生产清单及锁文件、日用 IPC、真实成员、Android、R0、前端均未改。仅用隔离哨兵 0x53443241。+3200 仍待审核。

- slice.rs 和 ledger.rs 让提交和附加共用会话、预览票据、重算哈希、预期事件数、去重与事务。只可附加到已有候选来源头的 FIT 活动，未覆盖任意旧手录活动。附加检查旧版分钟投影的半开区间，首尾相接拒绝。原 limit.fit 的 4096 点在分钟投影后恰好止于午夜，最初用于附加正例时被拒绝，保留为负控。改用原 encode.py 的 activity(count=303) 输出十六进制 overlap.hex，解码 SHA256 为 3be9485055b14d19266b679ada48bb51dcb6221e7612566a4048f788a9530f59。旧 18 份清单未改。
- sources.rs 按活动和操作前的来源版本回放。每次操作推进来源版本，防止切回同一来源后旧操作被接受。只有摘要改变才按原活动修订规则写 correct，重叠则回滚。撤销仅允许最近仍有效的附加，当前附加源须先切走。最后撤销根批次写 voidResult，保留原事实和历史回执。后续手录修订导致回放冲突时保守拒绝，目前会阻止该成员的候选读写，待设计逐活动冲突核对。计数通过 ordinary_export_records 的有效记录与来源头关联验证，未开放增强普通导出。
- backup.rs 逐成员创建新的加密临时文件，重建白名单九表，重开后逐行逐列比较。按成员顺序绑定文件摘要，清单只驻留测试进程。恢复到新成员时重算分区与对应请求摘要，保留历史回执和来源。负控包含缺成员、顺序变化、错口令、文件损坏、错误版本、跨成员授权和预算。旧 open 只读和读写均应拒绝哨兵，前后文件字节一致。仅支持 v11 隔离活动样本，拒绝其它非空业务表。未经过 .hdfamily、共享药柜、Accounts 发布或真实旧程序。
- xml.rs 只解析固定紧凑 ASCII 标签、顺序和属性的合成子集。TCX v2 单场 Running 或 Biking、多圈多段、整秒、两位小数距离、心率。GPX 1.1 仅 creator=test 的单条 walking，多段，可缺海拔，仅接受两个坐标均为字面 0 的占位，坐标不进入事实。时间要求显式且一致的 ±HH:MM，严格递增，最多七天。限定 4 MiB、256 段、4096 点。外部引用、实体、路书、扩展和未知结构拒绝。两份输出逐字对照 run.facts、walk.facts。仅预览，无 XML 提交、通用 XML 兼容或真实设备声明。旧 TCX 仍走原入口。

## 复验方法

同 [SD01-B](contract.md) 使用 Linux 隔离清单，去除 Tauri、OCR 动态加载，仅验证库。TEST_BIN 取 --library 输出 Running unittests 括号内的默认测试二进制路径，使用共享的持久 CARGO_TARGET_DIR。

```bash
python3 docs/sport/inventory.py
python3 -B docs/sport/marker_test.py
python3 docs/sport/schema_test.py
python3 docs/sport/check_native.py
python3 docs/sport/check_native.py --library
"$TEST_BIN" --test-threads=2 ordinary_export:: tests::version_one_profile_and_backup_keep_measurements tests::recovery_after_process_exit_at_three_boundaries accounts::family_backup::family_budget_tests accounts::family_backup_tests::ia4_backup_preserves accounts::family_backup_tests::ia4_member_restore accounts::family_backup_tests::family_menu_only accounts::accounts_ingest_tests::recovered_family
python3 docs/sport/check_native.py --slice
node p1/web/scripts/error-codes.mjs --check
(cd p1/web && node --test tests/{activity,activity-overview,tcx,calendar}.test.mjs && npm test)
```

清单核对通过，6404 个 marker 输入、4 组 DDL、独立契约 3/3。默认库 3+2 和家庭、普通导出、进程恢复 28/28。前端专项 25/25，已包含于全套 420/420，错误码检查通过。错口令负控会产生 SQLCipher HMAC 日志。

候选库 23+2 全通过，其中隔离纵切 20 项（上批 10 项，本批新增 10 项），另 5 项为默认库同组回归。XML 初始空实现使黄金测试失败，落地后两份事实逐字一致，Biking 变体通过。拒绝 1811 个截断前缀、26 个变异输入、超长字节、257 段和 4097 点。256 段共 4096 点通过。原始 XML 合成文件由固定清单校验。

## 后续门禁

继续 SD02-B，先核对正式版本分配、旧版实际拒写和组合域兼容。需完成跨进程恢复、家庭格式及共享药柜等价回放、真实授权失效、普通导出来源版本绑定、XML 票据与提交。当前全量回放未做大库性能验收。Windows Tauri、WebView、实际旧二进制、SD03 核对入口和 SD04 详情均未验证。保持候选关闭。
