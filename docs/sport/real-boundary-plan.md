# SD02-A RB：真实成员权限与运动旧边界验收候选

基线：已通过隔离 Windows 的 4a264f70f78c092baa9a9509d1561e4ea4c953e5。
本分支只新增真实 Accounts / Vault / ActivityEvent 验收测试与文档，**未编译、未执行、不属于已通过阶段**（仅 Rustfmt 语法/格式检查 exit0；原静态 inventory 90/57/237/173、声明性 SQL schema 4/4）。D6 0.1.3 编译优先，待其资源释放再以该精确 Git tree 在 Windows 执行完整原生 lib 测试。绝不打开真实用户档案、安装或启动真实日用程序、运行新迁移、注册业务 IPC 或写 +3200；独立已验证候选 fix/sport-workbench-sd02a-dot-20261228 不改。

## 静态源码审查

| 现有界面 | 位置/约束 | 运动接线取舍 |
|---|---|---|
| 原生身份 | accounts.rs:342–364 validate_member / capture_member / revalidate_member；MemberAuthority 内含 account/actor/member/epoch/token/OperationGuard；非序列化身份 | 保留 native-only ticket，捕获后权威派生 partition；不接收 renderer 的 member/account/epoch/hash/facts 作为授权 |
| 实际会话 | accounts.rs:335–342 current 同步两个时钟；enter/leave/lock/resume 替换或释放真实 Vault weak lease；access_context.rs:31 OperationGuard 非续期、OS barrier generation | ticket TTL 300s 必须受捕获 guard 最早 deadline 限制；切人/重登/锁定立即清票。不可复用 network_member_binding 作为运动身份（它含网络 policy） |
| 跨连接 | accounts.rs:152 member_lease 共享打开、edit/archive/backup 路径 exclusive；archive access_epoch+1。活跃共享 lease 可同时允许多个 native 连接 | 不能凭预览缓存判定有效 revision；成员 IMMEDIATE transaction 内重新读取当前真实 event/head/operation。双连接测试不是双进程实证 |
| 旧文件模式 | accounts_ingest.rs R2 menu ticket + target revision/epoch + account reserve commit 再成员 ledger commit；main.rs:888 raw bytes 仅限8MiB，R2对应家庭菜单 | 只参考 raw body/Zeroizing/TTL；不得将家庭菜单 route/reservation 或双库事务复用成运动成员提交。运动始终当前已开 member；Rust 对真实 bytes parse/hash，不接受 caller 声称的摘要。若需可信 native picker 另批审批与能力验收 |
| 已有原生活动 | activity.rs:85 ActivityEvent strict serde(edit,at,tcx)；validate 是私有完整回放，统筹全局 operation、目标 revision、有效区间；activity/tcx.rs:255 change_tcx 独立 IMMEDIATE | 不在 sport tx 内调用 save_activity/change_tcx（会嵌套事务）；先引入受控的 native tx-level replay/append，单次提交引用同一成员DB；新事件必须严格版本化，旧事件 serde 和原结果不变 |
| 旧 TCX & 导出 | tcx::check/unique/selectable/rollback 仅了解 tcx 与 manual；activity::ordinary_export_records 以 primary.tcx 判别来源；p1/web/src/activity.ts 仅有旧 action union | 统一 manual/TCX/sport select/undo/revision 和重叠回放；绝不可将 synthetic CandidateEvent 写作真实 ActivityEvent，也不允许把 FIT伪装成TCX。后续 export/view 增量契约需同步 |
| 真实 IPC | main.rs:353/361 guarded/guarded_async 保留 OS stamp；:385 Accounts mutex；sport_workbench_available 仅探针 | 后续必须同时守 OS stamp、主窗、MemberAuthority、ticket、事务、结果交付，不能只用 OS stamp。现阶段不新增业务 IPC |
| 恢复 | lib.rs:519 copy_rebuilt_known_core 先验证活动列表再重建后重开核对；family_backup、scope_v2、private_space 等均使用实际现有 schema codec | 未来批准迁移后再扩展同一事务的 sport copy/reopen/replay；源/分块/receipt digest全量校验。+3200 marker 与旧EXE拒写、备份恢复、完整feature矩阵仍独立待验 |

## 测试矩阵（真实库入口、合成临时目录）

| ID | 试验 | 通过条件 |
|---|---|---|
| RB01 | 家庭菜单、无效 token、已开成员 | 前两者 denied、真 token capture/revalidate 成功；注销不保留票 |
| RB02 | 真成员 A→B→A，再另一账号 | B 初始空，旧权限/旧 token 不复活，A 原事件保留；同一活动/操作在另一账号独立写入 |
| RB03 | 真 OS barrier 跨线程失效后 resume_locked | 本次 guard/authority/current 拒绝；新 token 重开原事件，旧写拒绝 |
| RB04 | 两个真实 Accounts/成员连接同时打开同成员 | 操作幂等重放；第一连接修正后第二连接过期 revision 与另一重叠活动拒绝；真实读回一致。不是两个独立进程的证据 |
| RB05 | 真实 manual→TCX attach→select→undo | attach不抢主来源、重复来源拒绝、select精确距离/分钟/导出来源、undo恢复手录；不是 FIT 接入 |
| RB06 | 真实成员DB中的**永不提交**坏事件负控 | 合成 CandidateEvent 或旧结构 sportImport 均由当前真实 activity::list 拒绝；显式 rollback，schema/raw marker/活动一致 |
| RB07 | 真实成员备份、验证、还原为新成员 | 原有手录/TCX event 精确一致，原成员与另一成员保持隔离；不是未来 sport schema 备份 |
| RB08 | 两个真实 Accounts：成员打开/锁定时尝试 archive | exclusive lease 拒绝；注销才允许归档/恢复，旧 authority 拒绝，原 event 保留 |

仅写临时根内的现有 schema，测试源通过 sport_tests.rs 的 feature/test-only hook 引用。未使用 mock Vault/Account；未利用 D6 或其他版本 lib artifact 冒充精确源证明。本次所有 Rubric **待编译及实跑**。

## Windows 实证指令（待资源释放）
在本独立候选的源码根（精确 SHA），设置实际 Rust/MSVC/Windows SDK，独立或明确复用兼容的 **本候选** target，单 worker；不覆盖 D6 target / 日用 profile。先保存 git clean/HEAD、Rust/Cargo/MSVC 版本、target 路径和日志，再运行：
```powershell
$env:CARGO_BUILD_JOBS='1'
cargo test --locked --manifest-path p1/core/Cargo.toml --lib --features sport-workbench-candidate sport_tests::real_boundary_tests:: -- --test-threads=1 --nocapture
if($LASTEXITCODE -ne 0){throw 'RB failure'}
cargo test --locked --manifest-path p1/core/Cargo.toml --lib sport_tests::real_boundary_tests:: -- --test-threads=1
if($LASTEXITCODE -ne 0){throw 'default fence failure'}
```
预期 8/8 与默认 feature 0 tests（实际以日志为准，不允许只看 exit0；确认每个 RB 测试名字）。现有真实 native regressions 后续运行 activity::tests、activity::tcx::tests、account_tests、family_backup_tests、sport_tests 以及完整应用 feature 矩阵。当前不应解锁 marker/真实日用 profile/业务 IPC。要证明实际 sport 事务连接，下一候选必须经批准扩展 native ActivityEvent 与 ledger 统一事务，且补真正 pre-commit/post-commit fault injection、真实 multi-process、旧EXE拒写且文件前后hash一致、全备份/恢复、UI与默认门禁。此分支仅验现有边界。
