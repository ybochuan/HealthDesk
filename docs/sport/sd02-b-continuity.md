# SD02-B · 睡眠共存和跨进程恢复

从 [单成员恢复](sd02-b-member.md) 的 8907af612e86b5846fa822fdf2a995a6819e74b7 继续。开工核实 main 为 f50aacf25121cc007ac95fa923b6a50aa2444809，旧核心取证基线为 60c81e0c5292b1539a0c7206244ca6dab2437584。仅修改运动候选测试、复验脚本与文档。以下操作使用临时合成账户和真实 SQLCipher。

## 共存规则

先录入跨夜睡眠，随后更正起床时间和导入 TCX。修复前 member_measurements_and_sport 单项 0/1，返回 input.invalid。原有非空表限制拒绝 sleep_events。本批将这一张表加入允许集合，调用原生 sleep::list 检查时间、版本、重叠、来源和回放。备份按 seq 原样写入，并在重开后逐列比较。私密扩展和其他未知域的拒绝规则保持不变。

- 手录样本跨越纽约夏令时结束，起止偏移分别为 −240 和 −300 分钟。比较单成员、家庭恢复和限定范围恢复后的完整事件。另测先写 FIT 后写睡眠。
- 合成来源样本跨越夏令时开始，执行导入、附加、切换和恢复。把第三条事件的序号改为 7，确认重建不压缩序号。目标成员以过期版本撤销遭拒，正确版本可撤销，原成员睡眠历史和目标运动回执保持不变。
- 删除原始睡眠记录、只留下修订时，首次运动导入不得写入哨兵。已含运动的损坏库不得生成全量或仅健康文件。

## 恢复中断

子进程新建临时账户，写入血压、修订、睡眠和 FIT，经原生账户菜单恢复仅健康备份。测试在以下位置直接退出，不运行 Rust 析构。父进程将子进程的合成目录移入自己的临时测试范围，通过 Accounts 重新登录两次。

| 退出位置 | 退出码 | 两次登录预期 |
|---|---|---|
| 账户事务提交前 | 84 | 只有源成员，清理未登记暂存 |
| 账户事务已提交且文件已登记，发布前 | 85 | 补发并校验目标，恰好两个成员 |
| 发布后、返回菜单前 | 86 | 保留已发布目标，恰好两个成员 |

每次核对账户成员与实际库数量、暂存清理和原备份可验证性。已恢复的目标还核对测量、更正、睡眠、活动和来源分区。进程退出不覆盖断电、Windows 文件锁或发行程序验收。

## W12 范围边界

- 原有 W12 结构的合成成员保留原路径。运动导入被拒绝，原生仅健康备份可按同一范围恢复睡眠，提升为全量遭拒。该新用例建立空天气结构，未向厂商请求数据。
- 准备 W12 仅健康选择后再导入 FIT，旧选择不得发布。对已有运动的成员重新申请两种 W12 范围也不得生成缺少运动的备份。原运动操作仍可核对。
- 运动增强库仍使用本地候选回执。W12 真实范围封装与运动同库、限定家庭包和其他健康域需另行验证。未分配 +3200，未开放真实数据、网络、设备、默认入口或新业务 IPC。

## 复验命令

```bash
python3 docs/sport/inventory.py
python3 -B docs/sport/marker_test.py
python3 docs/sport/schema_test.py
python3 docs/sport/check_native.py
python3 -B docs/sport/check_native.py --continuity
python3 -B docs/sport/check_native.py --legacy
python3 -B docs/sport/check_native.py --library
node p1/web/scripts/error-codes.mjs --check
(cd p1/web && npm test)
```

Linux 使用原有临时清单，移除 Tauri 依赖、OCR 采用动态加载。新增 --continuity 在构建后复制独立的测试程序，父子进程运行同一副本。依赖缓存齐备时可设置 CARGO_NET_OFFLINE=true。中间回归使用同类临时清单执行以下命令。

```bash
cargo test --offline --manifest-path /tmp/sdlib/Cargo.toml --lib --features sport-workbench-candidate activity::sport_slice::account:: -- --test-threads=2 w12_
```

中间账户与 W12 扩展回归通过 70 项、失败 0 项。原有 w12_capacity_pressure 标记为显式本地容量测试，忽略 1 项。该轮与最终组合有重叠，不相加。

最终 --continuity 通过 83/83，失败 0、忽略 0，耗时 151.50 秒。包含运动候选 46 项，其中本批新增 5 项。默认库 3+2 项、独立契约 3 项、DDL 4 组、6404 个版本输入、源清单和错误码核对通过。前端 420/420。冻结 Linux 旧核心 4 项通过，验证提交前可读、提交后拒写且原文件不变，以及含测量、睡眠和运动的单成员与家庭备份遭旧核心拒绝且未发布。错口令和损坏文件负控产生预期的 SQLCipher 校验错误日志。
