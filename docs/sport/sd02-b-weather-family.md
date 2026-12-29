# SD02-B · 合成天气历史与限定家庭恢复

开工核对 candidate/sport-workbench-v2-sd01 为 b59dcc3542b3aec0745164bdad4aa279b9786143，main 为 f50aacf25121cc007ac95fa923b6a50aa2444809。沿用[混合家庭](sd02-b-family.md)、[单成员](sd02-b-member.md)及[睡眠和跨进程](sd02-b-continuity.md)路径。此前 69/72、73/73、83/83 和 W12 的 70 项通过、1 项忽略均保留在对应冻结点。各轮重叠，不累加。

## 同库与范围

仅在 Rust 库测试、sport-workbench-candidate 和线程绑定的随机 sd02-accounts 合成根下使用。运动仍写入同一 SQLCipher 成员库，沿用现有活动事件、运动八表、操作回执和账户事件。没有同步发送、另一份业务库或新 IPC。参考 V2.1 e5eac8c 和 H8/H9 审计 3ca2c13，未改手机、统一合同或其他候选。

- 合成天气经原生 store::enable 与 save_with_links 写入，使用 HealthDesk 自有样本和一条实际合成体重记录。已有非空 W12 可以随后导入运动，也覆盖先导入运动再保存天气。原先只有空 W12 结构时仍走原有路径。
- 以原生 v11、运动 DDL、W12 DDL 和按需加入的归档头建立结构对照。已选普通成员也须匹配已知布局。按明确的成员与范围选择处理，不依据私密数据存在与否调整范围。未选成员不打开。对运动成员，除已验证的测量、审计、更正、睡眠、活动、运动及 W12 外的其他非空业务表继续拒绝。
- 范围归档调用原 W12 预检、来源证据、seal_fixture 和 verify_scope。限定家庭沿用原家庭容器和逐成员 Binding，单成员使用本地加密账户事件绑定源账户、成员、文件、范围及摘要。通用 profile_schema、旧 Full 与 HealthOnly reader、正式版本谓词未改。
- Full 逐列复制四张天气表并验证授权。恢复时先比较副本和源，再按原逻辑关闭启用状态，必要时新增 restoreDisable 事件。HealthOnly 仅写空天气结构与明确省略证明，HealthOnlyRestore 目标不含 W12 表。健康范围仍须通过来源回放。限制包不得提升为 Full。
- 运动、活动和已支持的日常记录在关库重开后按列比对，跨成员仅重算来源分区和派生请求摘要。天气内容在复制后逐列核对，范围包重开再验原生域摘要，恢复目标重开再比对锁定后的天气域摘要。保留原账户事务、租约、暂存证明和发布前校验。

## 待批准设计

测试继续使用 0x53443241，仅在精确结构和合成根内识别。正式版本组合、空天气结构的迁移、更多普通域、范围选择与新版本 IPC 的发布仍待设计批准。未分配 +3200，未开放真实厂商、联网、BYOK、设备或生产入口。Linux SQLCipher 验证不覆盖 Windows 完整 Tauri、旧发行 EXE、断电及真实文件锁。

## 复验

Rust 1.101.0、Node 24.22.3。复用 Linux 临时清单，排除 Tauri、动态加载 OCR。按 p1/fetch-ocr-models.ps1 固定摘要核验四个构建资源。首次 npm 缓存目录不可写，改用临时缓存。首次原生编译缺四个嵌入资源，补齐并逐个验 SHA-256。生产清单和锁文件未变。

```bash
python3 docs/sport/inventory.py
python3 -B docs/sport/marker_test.py
python3 docs/sport/schema_test.py
python3 -B docs/sport/check_native.py
python3 -B docs/sport/check_native.py --continuity
python3 -B docs/sport/check_native.py --library
python3 -B docs/sport/check_native.py --legacy
node p1/web/scripts/error-codes.mjs --check
(cd p1/web && npm test)
```

首轮定向 0/6，六项均返回 restore.schemaUnsupported。加上限定家庭子进程用例后，首次接线编译遇到 E0603，测试代码越过了 layout_header 可见性。改在 scope_v2 下用受控测试模块调用，未扩大原函数可见性。

第一次可运行的七项组合通过 6 项。撤权用例在刷新家庭菜单后复用了旧票据，返回 session.locked。改用 Accounts::refresh 返回的新票据，原菜单失效规则不变。

## 专项核对点

| 用例 | 核对内容 |
|---|---|
| w12_sport_member | 全量恢复、全量降为仅健康、限定恢复及限定升全量遭拒。检查相同运动操作回执、测量、天气内容、关联和关闭记录 |
| scoped_family_sport | 不含 W12 的运动成员可按健康范围走原限定家庭入口 |
| w12_scoped_mixed_family | 两名普通成员、两名运动成员，各自一份全量和一份限定。每人含体重、修订血压、跨夜睡眠和不同的天气样本。核对 GPX 与 FIT 回执归属、旧分区拒绝、旧令牌拒绝、目标新身份、共享药柜一份且批次重建、库存 3 |
| scoped_family_rejects_selected_unsupported_layout | 选中含私密扩展或陌生表的其他成员时，两种范围均拒绝。只选普通布局上的运动成员可发布 |
| w12_damaged_history_cannot_be_omitted | 删掉天气关联事件后两种备份均拒绝，不留已发布文件 |
| w12_sport_withdrawn_transfer_rights | 撤销合成备份许可阻止全量，撤销恢复许可阻止全量恢复。两次均可明确使用健康范围 |
| scoped_family_exit | 同一测试程序在成员暂存后、发布准备完成和发布后分别直接退出 88。父进程各登录两次，检查源备份深验、暂存清理与目标发布边界。仅最后一处有新账户，核对测量、活动、天气内容及关闭事件 |

另在混合家庭中拒绝提升范围、重复映射和旧恢复入口。发布前截断一个暂存文件，恢复失败后工作目录为空、备份字节未变，同名重试成功。

## 固定构件与结果

--continuity 先跑新增 7 项，再跑原冻结组合加新增项，最后单列 w12_ 筛选。三轮使用同一测试程序及通过清单核对的合成文件。子进程直接执行 current_exe。多组统计重叠。

- 新增定向 7/7，耗时 98.29 秒。默认库 3+2、独立合成契约 3/3、DDL 4 组、6404 个原始版本输入、来源清单 90/57/237/173、错误码检查及前端 420/420 通过。
- Linux 旧核心 60c81e0c5292b1539a0c7206244ca6dab2437584 通过 6/6。保留原提交前可读、提交后拒写、两成员家庭包和单成员包拒绝四个对照。新增带天气、测量和运动的单成员及四成员范围包。旧程序使用源家庭包实际 ID 在独立合成账户内深验、尝试恢复并重登。单成员深验及恢复、家庭深验返回 restore.schemaUnsupported。旧菜单能预览范围包，未提供逐成员选择的旧恢复入口返回 input.invalid。归档逐字节不变，未创建新成员或新账户。
- 原组合加新增项通过 90/90，失败 0、忽略 0，耗时 233.54 秒。含运动候选 53 项，新增 7 项已在其中。包括 XML 恢复与重放、提交回滚及丢失响应、附加来源切换撤销、过期修订拒绝、两次登录的恢复核对。负控错口令和损坏文件出现预期 SQLCipher 校验错误。
- W12 筛选通过 57 项、失败 0、按原标记忽略容量项 1，耗时 134.60 秒。包含同源键重复保存、显式范围、先前省略拒绝提升及回滚。此次按 w12_ 单列，账户组由上面的 90 项覆盖。
- 构件运行前后 SHA-256 均为 280dcb8d9457586c45626b93ba55cf3847b269612188a7a56ab82fcbe371d15c。另留相同摘要的副本，待组合和旧核心运行结束后，单独执行下列原容量压力测试，1/1 通过，耗时 93.82 秒，复核摘要未变。4096 条合成天气、20480 条关联，查询冷暖各 30 轮，八组 p95 最大 92 ms，原门槛 300 ms。82 页遍历约 1.15 秒，备份 29.85 秒，恢复 42.15 秒。这项只测原 W12 容量，未对满容量运动混合库作性能承诺。

```bash
env -u HD_W12_PRESSURE_SEED "$RUNNER" --exact --ignored p4_weather::history::pressure_tests::w12_capacity_pressure --nocapture
```

## 下一步 Windows T01（未执行）

建议在独立 Windows 合成目录，以同一冻结 Git 树和锁文件验证完整 Tauri 默认构建及显式测试构件，记录工具链和各自文件摘要。检查默认入口保持关闭，使用旧发行 EXE 验证拒写和字节保全，复测文件占用、暂存中断、重新登录、重复提交与回退。测试哨兵仍只允许出现在库测试中。Windows 门禁、真实设备和正式发布分别取证，未开展真实档案或供应商验收。
