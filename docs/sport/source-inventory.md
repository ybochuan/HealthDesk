# SD01-A · 2026-12-28 桌面运动工作台

独立分支 candidate/sport-workbench-v2-sd01。初始 checkout work、origin/main 与远端 main 均为 60c81e0c5292b1539a0c7206244ca6dab2437584。U07 bdfe371217a4860f9985d5e898f0196354f92251 仅作为合成测试的参考。方案 v2.0 第 9–16 节优先，Markdown SHA256 6599d38e64c90c2db4256b3f44e2e7719ccc2d9c8a3f0dabd902a41028514726，已与工作包比对。两张 PNG 与 HTML 留在工作包，禁止复制演示数据进业务。

## 版本与结构

在含基线对象的仓库根运行 `python3 docs/sport/inventory.py`。legacy-contract.json 列出 90 个旧 raw、所有 handler 的 cfg、57 个命中源文件的 Git 原文 SHA256、命中行及静态 DDL 对象名（含测试、其他库，动态 SQL 必须看原文）。源文件按基线 SHA 和路径用 git show 取回。清单只供溯源，不能将扫描命中当作运行时允许的表。完整结构权威是 lib.rs:397–433 的 sqlite_schema(type,name,tbl_name,sql) 排序比较、CRLF 归一和 raw 一致，包含自动索引，禁止只比表名。

- p1/core/src/lib.rs profile_schema 先挡 W12 archive-only 头并检查 p4_weather_history::layout。001.sql v1，reports v2，daily v3，follow v4，sleep v5，activity v6，routine v7，episode v8，encounter v9，medication v10，alerts v11。只读不升级。verify_copy_layout 仅在 allow_legacy 时重放 v1–10，body_profile::CREATE 按已有表追加。v11–15 对照 copy_rebuilt_known_core 重建结果。private_space 与 private_space/history 通过 set_base 切换 v12–15，保留既有私密域校验和权限。
- v1–10 无标记。v11–15 各有 16 种组合，成员 +0/100，柜 +0/200，接入 +0/400/1200/2800（手录回执依赖设备，设备依赖 R2）。member_records::{ensure,base_version,check_schema,set_base}、cabinet_links::{marked,ensure,check_schema}、ingest_ledger::{marked,device_marked,manual_marked,ensure,mark_device,check_schema} 各自读写。member_records::check_schema 只看表存在，不能推断普通打开已做完整 DDL 对比。另查 family_backup、p4_weather_history/transfer、scope_v2/restore、shared_cabinet_io，账户 accounts/accounts_device、药柜、参考库和天气缓存版本不占用成员位。
- +3200 与旧集合无交集，拟 3211–6315 中 80 个值。**未批准迁移**。现有 set_base 会丢未知位。必须先统一所有 reader/writer，验证 marker 与精确结构双向绑定、IMMEDIATE 原子升级、撤销不降版、旧程序实拒写、单成员与家庭恢复重开，256 MiB/成员及总限额不得截断。未做任何成员库变更。

## 入口与旧行为

- main.rs generate_handler 原 236（无条件 172、条件 64），本批 237（173、64）。只增主窗 probe sport_workbench_available，Cargo 空 feature 默认关闭，无业务 handler、无新增 capability。probe 仅说明编译选择，未接 UI。未来 sport_import_preview 复用 ingest_package_preview 的 raw/token，commit/cancel/reconcile、activity_detail/stream_page、source_select/import_undo 仅候选，绑定主窗、Vault 当前成员与代次，提交和交付再验。拒绝 caller 路径、身份、事实或摘要授权。锁定、撤权、切人清票，不续期。
- ActivityPage.vue、TcxPreview.vue → tcx.ts → main.rs save_activity/change_tcx → activity.rs/ activity/tcx.rs。手录 create/correct、作废/恢复，tcxImport/Attach/Select/Undo 共用 activity_events 回放、版本、操作 ID、重叠与撤销约束。8 MiB 在选择入口，Running/Biking/Other、1–100 活动、1–500 圈、固定 offset、最多 7 天。各圈秒按纳秒加 500000 再整除 1000000 取 ms，起点整分向下，跨度加 30000 整除 60000 至少一分钟。米数精确求和后半入到米，缺项不补零。距离/步数计开始日，分钟按当地午夜拆分。运动步数与每日步数独立。
- p1/web/src 的 App、Desk、HealthCalendar、ActivityOverview、ActivityPage、activity.ts、v2.css、base.css、app.css、window-stage.css、chart-theme.ts 与 messages.ts 已存在。保留 read generation 和返回路径。ordinary_export 现有 source_imported 只认识 TCX，增强前须显式处理。现有依赖见 p1/core/Cargo.lock 与 p1/web/package-lock.json，未引入 SDK 或运行时。
- Node 24.22.3，在 p1/web 运行 npm ci --cache /tmp/npmcache --no-audit --no-fund，node --test tests/{activity,activity-overview,tcx,calendar}.test.mjs 25/25，npm test 420/420。根目录 node p1/web/scripts/error-codes.mjs --check 通过。原生应跑 cargo test --locked --manifest-path p1/core/Cargo.toml --lib activity::，含 activity_cross_midnight_overlap_lock_and_backup、source_precision_and_bounds、import_switch_restore_undo_and_conflicts。Windows、WebView2、备份、旧二进制仍独立待验。
