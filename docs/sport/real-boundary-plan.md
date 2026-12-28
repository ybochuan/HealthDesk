# SD02-A RB：真实成员权限与运动旧边界验收候选

基线：已通过隔离 Windows 的 4a264f70f78c092baa9a9509d1561e4ea4c953e5。
本分支只新增真实 Accounts / Vault / ActivityEvent 验收测试与文档。初次提交只做 Rustfmt 语法/格式检查 exit0、原静态 inventory 90/57/237/173、声明性 SQL schema 4/4。D6 两版本编译/签名与ISO完成后，精确0a1103b在实际 Windows 完整原生 lib 编译并执行，**RB8/8、默认OFF 0、既有针对性10/10，均退出0**（见末节证据）。绝不打开真实用户档案、安装或启动真实日用程序、运行新迁移、注册业务 IPC 或写 +3200；独立已验证候选 fix/sport-workbench-sd02a-dot-20261228 不改。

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

仅写临时根内的现有 schema，测试源通过 sport_tests.rs 的 feature/test-only hook 引用。未使用 mock Vault/Account；未利用 D6 或其他版本 lib artifact 冒充精确源证明。RB01–08 均已在精确源码以真实原生 lib 实跑通过；未接生产 sport 新类型。

## Windows 实证指令（已实跑）
在本独立候选的源码根（精确 SHA），设置实际 Rust/MSVC/Windows SDK，独立或明确复用兼容的 **本候选** target，单 worker；不覆盖 D6 target / 日用 profile。先保存 git clean/HEAD、Rust/Cargo/MSVC 版本、target 路径和日志，再运行：
```powershell
$env:CARGO_BUILD_JOBS='1'
cargo test --offline --locked --manifest-path p1/core/Cargo.toml --lib --features sport-workbench-candidate sport_tests::real_boundary_tests:: -- --test-threads=1 --nocapture
if($LASTEXITCODE -ne 0){throw 'RB failure'}
cargo test --offline --locked --manifest-path p1/core/Cargo.toml --lib sport_tests::real_boundary_tests:: -- --test-threads=1
if($LASTEXITCODE -ne 0){throw 'default fence failure'}
```
实际 8/8 与默认 feature 0 tests（见日志；确认每个 RB 测试名字）。另从同一候选 EXE 列名并精确执行10条既有 native regression（见末节）。其余原生和完整应用 feature 矩阵仍待独立验证。当前不应解锁 marker/真实日用 profile/业务 IPC。要证明实际 sport 事务连接，下一候选必须经批准扩展 native ActivityEvent 与 ledger 统一事务，且补真正 pre-commit/post-commit fault injection、真实 multi-process、旧EXE拒写且文件前后hash一致、全备份/恢复、UI与默认门禁。此分支仅验现有边界。

## 2026-12-28 真实 Windows 原生 lib 验证（已执行）

精确源码 `0a1103b81600cb61aee8e039defa66318fadda47`，工作树清洁且所有生产源码、测试源、Cargo.lock 在编译前后不变。Windows/MSVC 14.51.36231、Windows SDK 10.0.26100.0、rustc 1.100.1 (20ddd0171)、Cargo 1.100.1 (3acc79c0c)。单 worker、`--offline --locked`、禁止 incremental，独立 target 和 TEMP `.p0/sport-rb-lib`，未借用 D6 target 或已装应用。预检 D:74.86GiB 可用、RAM16.75GiB；收尾 D:72.31GiB、隔离 TEMP 空。全4个固定OCR模型SHA核准后复制至候选模型目录；采用现有 release wrapper 所规定的 ORT_CACHE_DIR 固定分发，onnxruntime.lib（359948106 bytes SHA256 62264c006c6071c95d0a2a08e50082015f8da1dfa2de08a8909086c6f76d0a47）与 DirectML.dll（18527776 bytes 9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1）匹配已审查锁定媒体；Cargo --offline，已核验缓存完整，未设置会令 ort-sys 跳过本地链接的 CARGO_NET_OFFLINE env。离线 metadata exit0。

| 核验 | 实际结果 |
|---|---|
| 真实候选全 lib 编译及 RB 精确过滤 | 编译 16m42s，28个既有编译 warning；8/8、0失败、681 filtered、13.19s，exit0；**首次即通过，无编译或测试补丁** |
| 默认 feature 不启用 RB | 同 target 实际默认 lib 编译42.88s，0 RB测试、681 filtered、exit0。仅证明该测试模块围栏和默认 lib 的编译，非默认全套/应用回归 |
| 既有行为追加针对性回归 | 实际列出精确测试全名后，确认十个唯一名字、与RB不重叠，复用完全相同候选 native test EXE，`--exact --test-threads=1 --nocapture`；10/10、0失败、679 filtered、16.11s，exit0；错误密码 HMAC 日志属于预期负控 |

RB01–08 覆盖真正的 Accounts/Vault、已存在的真实 ActivityEvent 与 SQLCipher 成员根；追加回归为：
```
activity::tcx::tests::import_switch_restore_undo_and_conflicts
activity::tcx::tests::source_precision_and_bounds
activity::tests::activity_cross_midnight_overlap_lock_and_backup
tests::account_and_member_boundaries
tests::ia1_archive_is_not_deletion_and_old_sessions_cannot_resume
tests::ia1_account_identity_and_concurrent_member_edits
accounts::network::tests::captured_member_lease_is_frozen_and_never_refreshes_either_idle_clock
accounts::network::tests::real_menu_renewal_member_switch_and_login_retire_every_prior_lease
accounts::family_backup_tests::ia4_member_restore_rejects_unknown_layout_without_publishing
accounts::family_backup_tests::family_snapshot_excludes_active_selected_member_without_partial_output
```
共18条独立真实原生有界回归通过（不与4a的隔离目标或其他阶段计数合并）。**仅证明现有成员权限、旧运动业务和备份边界，仍未实现真实 sport/FIT→Vault/ActivityEvent 生产连接。** 真实多进程/故障注入、真实旧EXE拒写、未来sport schema备份/恢复、+3200 marker未批准、完整应用 UI/IPC及真实设备均待后续专项。无真实用户数据、日用程序、生产 schema、marker 或业务 IPC 修改。

### 实跑证据 SHA256（Windows 文件原始字节）

本地日志/名单及 native test executables 保存在本候选 `.p0/sport-rb-lib`，不发布真实资料或执行产物：
```
ebfab0dc67111f88410ea17a6d97e5f8085695d3313f80d68ff74e639b116db5  rb-first.log
20a8b1f103759ce441c53629c051fb0d7cc74a90566a7faaa78f3ed5ca9b10de  rb-off.log
c325f798fb08f7c2e99e331cdc5b6119833645eda99888c6c8aa078075fde1c5  rb-regression.log
243f304c2cd6df938a33d781fe7b45cb55e6de036efca9190e486ea6386bf354  rb-regression-exact-names.txt
a3b4cdcef38f26ceb24a8c7696d26d14f7b15c34a55c21e241480f8e34cb7a95  healthdesk-ca6391a6e18d5b0e.exe (107969024 bytes)
75e6b8e3423fea5a0dd8e8e26f643d35299de7b7c7f32005054aa43f86ad2e98  healthdesk-4959fba003b07191.exe (107858432 bytes)
7d5ce5b975bcc407296adce822a6cf16f31c08e9414f6a9d1895a9b7a667e0e4  p1/core/src/sport/real_boundary_tests.rs
95881c33b6dd3caf2504da8fbb3397f093943a9be3a0cbda75eaa0c17fd2c594  p1/core/src/sport_tests.rs
12e6b3cb5f2032424d63da8f126408b8c68d02736c0313d44c57a47813767f8a  p1/core/Cargo.lock
```
