# SD02-B · 合成测量共存与单成员恢复

从候选 51c85b4b3187027220e921911aa830ef059c9cf1 继续。远端 main 为 f50aacf25121cc007ac95fa923b6a50aa2444809。冻结对照仍为 60c81e0c5292b1539a0c7206244ca6dab2437584。前批的[家庭归档](sd02-b-family.md)描述其当时边界。

## 本批覆盖

- 编译条件为库测试和 sport-workbench-candidate 同时启用，增强备份还要求线程显式绑定随机临时账户根。仅合成数据。测试哨兵 0x53443241 不进入通用打开或迁移规则。+3200 仍未分配。
- 在 v11 和已知运动八表之外，允许原有 measurements、audit、daily_changes 非空。使用原生读取、完整性、外键、创建审计及修订回放检查，再逐列重建、重开和比较。保留序号、时间、内容、操作回执，重算目标成员分区和请求摘要。用血压手录及一次更正验证先写测量和先写运动两种顺序。家庭混合包同时核对共享药柜、另一成员隔离、主来源和撤销。
- 其他非空业务表、私密扩展和未知结构仍拒绝。私密安全卡合成测试确认导入遭拒，原私密存储仍在，未生成运动备份。私密读取器按自身版本规则工作，无法将测试哨兵视为 v11。恢复测试直接核验完整布局及无 private_* 对象，未修改私密读取器。
- 单成员 .hdb 通过 Accounts::backup_member_with_receipt、settings_verify_backup、add_member 和 restore_member_receipt。限定备份只由测试内部 sport_backup 生成。绑定写入原账户事件表，匹配账户、来源成员、随机备份 ID、范围及加密文件摘要。验证单一绑定、独立密码、文件类型、256 MiB 上限及无旁文件。跨账户复制不能获得源账户回执。
- 备份先绑定再发布。恢复使用原写锁、独立新密钥和新成员 ID，在一个账户事务内写入成员、创建审计和暂存证明。登记后模拟中断，损坏暂存文件不发布，恢复原字节后重新登录可完成发布并回查操作。该测试在进程内注入错误及重新登录，未模拟掉电。原生未启用候选的读取器继续拒绝增强库。

## 本地回执范围矩阵

| 备份范围 | Full | HealthOnlyRestore | 旧 add_member 恢复 |
|---|---|---|---|
| Full | 许可 | 许可 | 许可 |
| HealthOnly | 拒绝 | 许可 | 拒绝 |

允许的非空表均属于健康数据，因此两种范围的业务内容一致。权限差异来自原生持久回执。未实现携带天气的 W12 scope-v2 增强文件、限定家庭包、跨账户移植回执或通过省略未知数据完成恢复。原有 W12 用例单独回归。

## 复验

Linux 临时清单沿用 check_native.py，使用真实 Rust 库、SQLCipher，排除 Tauri 并将 OCR 改为动态加载。生产清单、依赖和锁文件未改。DEFAULT 取 --library 输出中的测试程序，CANDIDATE 是该临时清单生成的候选库测试可执行文件，SPORT_FIXTURES 指向通过 fixtures/sport-contract/v1/encode.py 生成并比对清单的临时目录。可用以下命令复验。

```bash
python3 docs/sport/inventory.py
python3 -B docs/sport/marker_test.py
python3 docs/sport/schema_test.py
python3 docs/sport/check_native.py
python3 -B docs/sport/check_native.py --library
"$DEFAULT" --test-threads=1 accounts::family_backup_tests::ia4_member_restore accounts::family_backup_tests::member_backup_round2 tests::restore_new_profile_and_reject_damage tests::private_locked_backup_and_independent_restore tests::scope_copy_tests::s3c_durable_receipt_full tests::scope_copy_tests::s3c_member_explicit_health_only_restore p4_weather::history::tests::w12_member_backup_roundtrip
python3 -B docs/sport/check_native.py --legacy
cargo test --offline --manifest-path /tmp/sdlib/Cargo.toml --lib --features sport-workbench-candidate activity::sport_slice::account::member_ -- --test-threads=2
"$CANDIDATE" --test-threads=2 activity:: sport_tests:: accounts::family_backup::family_budget_tests accounts::family_backup_tests:: s3c_family_mixed_scope_no_silent_fallback_and_isolated_members w12_s3b3_ordinary_both_explicit_scopes_rebuild_real_core w12_s3b3_wrong_scope_stale_source_and_member_revocation_never_publish
node p1/web/scripts/error-codes.mjs --check
(cd p1/web && npm test)
```

初始两项均失败，含测量的成员无法导入运动，返回 input.invalid，纯运动单成员备份路径返回 storage.failed。修复后两项通过。新增矩阵首次运行有一项因私密读取器不认识哨兵而失败，改用完整结构断言后通过。错口令引起的 SQLCipher HMAC 日志符合预期。

中间组合运行 69/72，包含上述矩阵失败及家庭中断、XML 进程退出两项 storage.failed。当时边测试边重编了同路径程序，两项子进程失败的原因未独立确认。固定最终可执行文件后组合复跑 73/73，0 失败、0 忽略，耗时 156.37 秒。运行中记录并于结束后复核程序 SHA-256 为 93e693e56b22f7b7b19ab770759f27108f287c80458ddd756e071353942b2b9c。73 项包含运动候选 41 项，其中账户 16 项、本批新增单成员 7 项，均不重复计数。矩阵覆盖 3 种许可和 1 种拒绝，另测旧入口拒绝提升范围、错口令、失效令牌、调包、异账户、缺失测量审计及登记后损坏暂存文件。

旧版独立进程共 4 项通过。原库提交前可读，提交后拒绝且字节不变。旧核心对单成员和家庭备份的校验、恢复均返回 restore.schemaUnsupported，两个备份字节不变，未新增成员或账户。家庭外层清单仍可预览。最终候选生成的两种文件再次交给同一旧程序，拒绝对照通过。

默认库 3+2 项、默认备份定向 8 项、独立契约 3 项、DDL 4 组、6404 个版本输入、来源清单和错误码检查通过。前端 420/420。原生测试命令使用临时清单，复验环境可通过 check_native.py --slice 运行活动与版本子集。

## 后续门禁

逐域核对其他普通健康记录、正式版本组合和 W12 范围文件，补实进程终止和重启。仍需 Windows 完整 Tauri、发行版旧 EXE 拒写、文件锁和中断恢复实测。未启用真实成员、设备、联网、业务 IPC 或 UI，未安装、发布或合并 main。
