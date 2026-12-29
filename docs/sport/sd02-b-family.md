# SD02-B · 家庭归档中的运动成员

本批从 [008de13](sd02-b-accounts.md) 继续，main 为 f50aacf25121cc007ac95fa923b6a50aa2444809。仅使用随机临时目录、合成账户及合成 FIT、TCX、GPX。未改正式格式号、启动参数、依赖、权限或业务 IPC。+3200 未分配。

## 哪些路径可用

| 场景 | 行为 |
|---|---|
| 普通构建或库测试未显式选定临时账户根 | 沿用原打开规则，拒绝隔离标记 |
| 显式候选，普通成员 | 原成员布局、原复制策略和发布校验 |
| 显式候选，v11 基础库，只有活动和运动八表 | 通过原生家庭菜单的全量备份、校验、恢复和重新登录路径 |
| 原有成员含其他非空业务表 | 首次安装候选表之前即拒绝事务，不丢弃原数据 |
| 限定范围归档或单成员备份 | 没有新增增强格式支持，继续执行原规则 |

识别新布局需要同时满足库测试、sport-workbench-candidate 和当前线程显式指定的 sd02-accounts 随机合成根。作用域结束自动撤销。Vault::unlock 仅在该作用域内接受精确哨兵 0x53443241，通过 SQLCipher、表结构、外键、活动事件、操作、来源和事实重建校验后才可返回连接。通用 open、profile_schema 和已有版本谓词未放宽。inventory.py 对两个接线文件新增内容固定摘要，并逐段移除已核对的插入行，仍对照 60c81e0 原文件全文摘要。原证据文件未改。

## 备份与恢复证据

- 第一次 mixed_family_roundtrip 在原路径返回 restore.schemaUnsupported。接线后通过 Accounts 的 backup_family、preview_family_backup、settings_verify_backup、restore_family 和 enter 实测。外层继续使用原 .hdfamily 全量清单、64 KiB 分块、成员租约、共享药柜、配额和原子发布流程。成员上限 256 MiB，家庭上限 1 GiB，最多 64 人。外层版本不能证明内层可读。
- 合成家庭包含普通所有者和一名导入 FIT 并附加 Biking TCX 的成员。以 TCX 为主，逐成员在新加密库重建并关库重开，逐表逐列比较。恢复时按新成员重算分区及请求绑定。发布前重新检查每个运动成员的文件摘要和逻辑回放。普通成员仍经原 w12_copy 校验。
- 恢复目标使用新账户、新成员和新药品批次标识。普通所有者无串入活动，库存保持 3。旧令牌和旧成员分区不能读取目标运动。重建后原活动修订、主来源回执和事实一致，切回 FIT、撤销附加后导出来源为 FIT。
- 销毁测试作用域后，旧入口拒绝 GPX 归档的深度校验和恢复。另测错误确认摘要、删除来源块、发布前截断暂存成员文件，均拒绝操作。暂存损坏后原归档逐字节未变，使用同一目标账户名重试成功，GPX 回执仍可查询。含已启用提醒的成员拒绝首次运动写入，重新登录后提醒保持启用。
- 未实测 Windows 已发行 EXE、覆盖所有组合域的正式迁移、物理断电、大文件峰值和 WebView。默认用户不能用此候选打开增强成员。下一步应验证原有其他健康数据与运动数据共存的完整复制及恢复，覆盖单成员与限定范围的授权和拒绝矩阵，再审查正式版本与 UI 门禁。

## 复验命令

沿用 [Linux 隔离清单](sd02-b-xml.md)，排除 Tauri 并动态加载 OCR。复用持久 CARGO_TARGET_DIR。CANDIDATE 和 DEFAULT 为两种清单编译的库测试二进制，运行过滤器时保留合成文件或让测试自行生成。

```bash
python3 docs/sport/inventory.py
python3 -B docs/sport/marker_test.py
python3 docs/sport/schema_test.py
python3 docs/sport/check_native.py
python3 docs/sport/check_native.py --slice
python3 docs/sport/check_native.py --library
"$CANDIDATE" --test-threads=2 activity:: sport_tests:: accounts::family_backup::family_budget_tests accounts::family_backup_tests:: s3c_family_mixed_scope_no_silent_fallback_and_isolated_members
"$DEFAULT" --test-threads=2 accounts::family_backup_tests::family_menu_only accounts::family_backup_tests::family_restore_round2_ready_gate accounts::family_backup_tests::family_explicit_cross_account_file accounts::family_backup::family_budget_tests
python3 -B docs/sport/check_native.py --legacy
node p1/web/scripts/error-codes.mjs --check
(cd p1/web && npm test)
```

账户专项 9/9。上述候选过滤器合计 64/64，包括运动专项 34、旧活动与版本 5、家庭模块 23、家庭配额和混合范围各 1。账户专项已包含在 64 项中。实际使用与 --slice 相同的独立清单编译库测试并直接运行过滤器。默认库 3+2 和家庭定向 4 项通过。独立契约 3/3，6404 个版本输入、4 组 DDL、源清单和错误码核对通过，前端 420/420。错口令负控产生预期 SQLCipher HMAC 日志。

增加独立旧版进程交接分支后，--legacy 重编候选并生成经深度校验的混合家庭文件。交接仅在指定临时目录和测试变量同时满足时执行。冻结 60c81e0c5292b1539a0c7206244ca6dab2437584 Linux 核心通过 3 项对照。提交前库可读，提交后库拒绝且字节不变。家庭对照使用独立临时账户，外层可预览两个成员，深度校验及恢复均返回 restore.schemaUnsupported，家庭文件字节与账户目录项集合保持不变。此结果不代表旧 Windows EXE。
