# SD02-B · 成员授权、普通导出与家庭备份边界

起点 [74a5887](sd02-b-xml.md)，远端 main 为 f50aacf25121cc007ac95fa923b6a50aa2444809。继续沿原取证树开发。只在同时启用 test 和 sport-workbench-candidate 的库测试中接线，未注册新 IPC。全部账户、成员、文件、共享药柜均由测试在随机临时目录中创建和清理。

## 从实际入口验证

1. 新增 account.rs 通过 Accounts::authenticate、add_member、enter 取得原生会话。每次调用先 capture_member，再临时借用 current 返回的 Vault，调用后 revalidate_member。活动仍由原生事务提交。Desk 在独立库测试中持有临时 Vault，在账户测试中只借用它，不能删除账户根目录或持有成员密钥。切换成员、锁定再解锁、退出再登录后均拒绝旧票据，目标成员未写入活动。
2. 旧普通导出以 source_imported 区分旧 TCX 和手录。首次三项账户测试中两项通过，export_source_and_revision 得到 Manual entry，预期 FIT。候选在 Vault::export_snapshot 中按当前成员重新审计账本并比对完整活动事件。活动 ID、当前来源格式、来源 ID 和来源版本按确定顺序加入快照摘要，映射本身不序列化。没有候选头的普通库保留旧摘要。普通目录、预览、提交均使用当前主来源格式，不允许调用方提供标签。
3. 两个 FIT 来源的投影相同，附加和切换仍分别改变快照摘要。旧确认提交返回 export 过期错误且未发布文件。三种格式分别从 Accounts::ordinary_export_catalog、prepare_ordinary_export、commit_ordinary_export 生成 JSON 和 CSV。六个文件核对来源标签，并检查不含来源、操作、批次和会话标识、文件名、连续指标名及坐标字段。重复提交被拒绝。篡改分块摘要后目录和提交均拒绝，目录文件数保持不变。
4. 另以等值 Biking TCX 和 FIT 核对来源。TCX 两圈 50.05 + 1184.51 米，与 FIT 的 123456 厘米相等。切换主源后目录及打印预览变为 TCX，活动引用、修订不变。打印确认仅核对原生路径，无物理打印。切回 FIT 后撤销附加会使旧 CSV 确认失效，只有一条活动事件。撤销根批次后目录为空。
5. 正式家庭备份只接受已识别的成员布局。测试先用现有格式备份两个成员，再给其中一个合成成员写入带隔离哨兵的 TCX 数据。单成员备份失败且列表不变。家庭菜单再次备份两人返回 restore.schemaUnsupported，没有部分发布。旧入口重新进入该成员时同样拒绝，数据库文件字节不变。

升级前的 .hdfamily 经 preview_family_backup 和 restore_family 恢复到新账户。两个成员标识均已重建，所有者的手录活动按事件逐条相等，普通目录仍为手录。第二名成员的历史为空，未带入备份后导入的 TCX。共享药柜唯一批次重新分配标识，库存仍为 3。此项验证的是升级前备份。

## 复验

使用 [Linux 隔离清单](sd02-b-xml.md)，临时去除 Tauri 并切换动态 OCR，复用持久 CARGO_TARGET_DIR。分别取两种清单日志中 Running unittests 的可执行路径作为 TEST_BIN，按同一过滤器执行回归。

```bash
python3 docs/sport/inventory.py
python3 -B docs/sport/marker_test.py
python3 docs/sport/schema_test.py
python3 docs/sport/check_native.py
python3 docs/sport/check_native.py --slice
python3 docs/sport/check_native.py --library
"$TEST_BIN" --test-threads=2 ordinary_export:: tests::version_one_profile_and_backup_keep_measurements tests::recovery_after_process_exit_at_three_boundaries accounts::family_backup::family_budget_tests accounts::family_backup_tests::ia4_backup_preserves accounts::family_backup_tests::ia4_member_restore accounts::family_backup_tests::family_menu_only accounts::accounts_ingest_tests::recovered_family
node p1/web/scripts/error-codes.mjs --check
(cd p1/web && npm test)
```

首次候选清单 32+2 通过。增加等值切换测试后，用相同隔离清单和 cargo test --lib --features sport-workbench-candidate activity::sport_slice 重跑，30/30 通过，含本轮新增 5 项。旧 Activity/TCX 3 项与旧格式 2 项均通过。默认库 3+2 通过。两种配置下普通导出、家庭与进程恢复的同组回归各 28/28，不重复累计。合成错口令负控出现预期 SQLCipher HMAC 日志。前端 420/420，独立契约 3/3，6404 个 marker 输入、4 组 DDL、源清单、错误码均通过。

## 未通过的发布门禁

本批不将候选表塞入现有家庭文件，不放宽 family_backup.rs 的 open、current_format、scope_v2 和 w12_copy 验证。带增强来源的成员仍不能通过正式菜单重进、备份或恢复。上批隔离重建不提供正式 .hdfamily 的增强格式兼容性。正式方案要先核定版本与组合域，再验证来源分区重绑定、成员重映射、全量及限定范围恢复、旧发行版拒写和恢复后重新授权。Windows WebView、真实桌面文件选择和 SD03/04 UI 未实测。+3200 仍为提案。
