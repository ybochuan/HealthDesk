# SD02-A Windows 真实边界验证及接线门禁（候选）
- 候选基线 92e6d9463a9c5764d8a82040e3fcc28434f00d58；隔离工作树 detached；main、原候选、D6、日用 profile 不改。
- 实际源码：Accounts::capture_member/revalidate_member 绑定 account/actor/member/epoch/token/OperationGuard；Vault::operation_guard 绑定 AccessBarrier generation/独立弱引用 SessionLease/有效期，非续期。MemberAuthority 是 native-only，不能序列化成 IPC 身份。
- SD02-A test-only Gate 增加真实 access_context 对象，仍不是 Accounts/Vault 完整接线。测试真实跨线程 OS barrier、lease drop、同成员重新登录旧票无效、预览读取/回执重放前后检查、事务落账前撤权原子回滚与提交后撤权无回执交付，重登后原操作 reconcile。
- 生产前置：以真实 MemberAuthority 捕获原生文件路径和选定 bytes；实际 Accounts mutex 下复验权限及 ticket 绑定；source partition 只来自 native account/member，epoch/session token/guard 仅临时，不进入持久 source id；验证 UTC/当地日界不依赖系统当前时区。单一事务共用 Vault.db(token)；不要直接借用现有 test-only CandidateDb create/reopen 或 synthetic CandidateEvent。
- ActivityEvent 当前 serde deny_unknown_fields，validate 仅识别 manual 与 tcx* action，ordinary_export_records 以 tcx 作为 imported，web ActivityEvent union 无 sport*；必须先扩展为严格版本化 sport 引用事件再接线。由 native 事实生成 Activity（Minute、精确距离、缺测、offset/midnight），validate/replay 关联 sport_link/head/operation；manual/TCX/sport 同一重叠与 revision/operation id 域，先复验统一回放，再原子写入，不将 synthetic JSON 作为真实事件。备份 copy_rebuilt_known_core 必须同事务重建 sport tables，重开时对原 source/hash/count/range/receipt 全量校验；legacy 未标记数据不改，不复制未知 DDL。
- marker：90 个 legacy raw=1–10 与 v11–15*(成员+100、柜+200、接入0/400/1200/2800)，拟 +3200 的80个值，与既有集合无交集但**未获批**。必须单一严格 codec 替代 member_records::base_version/check_schema/set_base、cabinet_links、ingest_ledger、private_space/history 等重复读写；所有 flag 变化保存其他已知位，未知 bit/形状拒绝，不允许降版；p4_weather_history::layout / scope_v2 header 另有 archive-only 规则不可混淆；避免 marker开后只比表名。profile_schema 在任何候选写入之前应确保 marker 与 exact DDL 双向绑定。迁移应仅在经批准候选 synthetic fixture 上用 IMMEDIATE 事务同时创建全 DDL、验证、更新 marker。任何中间失败保持原字节/版本；不启用本轮产品代码。
- 旧二进制门禁：必须锁定可信旧 EXE SHA、依赖 manifest、版本与独立 synthetic 根，先确认旧可打开原有正常 encrypted fixture；再针对批准的复制数据库构造候选 marker/DDL 并以真实旧 EXE 确认打开/写入/备份/恢复拒绝且 DB 前后 SHA 不变。旧 opener 单元测试≠旧 EXE；当前未执行该门禁。
- 最终放行：实际 Windows 默认与候选应用构建、真实 Vault/member A/B/A、掉线/OS 锁/闲置、真实 ActivityEvent/manual/TCX overlap/undo/revision/operation 冲突、全部合法 feature 实际数据组合、单成员及家庭备份与 W12/R2/R3/私密域、不截断，WebView2 probe 与候选 UI/IPC 均需独立证据。默认不增加业务 IPC 或真实 profile marker。

## 2026-12-28 Windows 实测（北京时间）
- Windows/MSVC 14.51.36231、Rust stable 1.100.1 (20ddd0171)、Cargo 1.100.1、Python 3.14.11。仅 1 worker，独立 target、离线 registry；临时 harness Cargo.lock 中 41/41 个依赖名、版本、source、checksum 与生产锁完全匹配。
- 从精确 92e6d94 detached 源不改代码实跑：fixture SHA 18/18、inventory 90/57/237/173、schema_test.py 4/4；SQLCipher candidate 4/4、contract 3/3，OFF 各 0，全部预期 exit0。编译 openssl/SQLCipher 7m59s，未使用全 Tauri/NSIS。错误密码 HMAC 日志为预期拒绝。
- 独立真实 guard 测试 4/4；随后移入候选测试 target、合成 Gate 使用真实 lease/barrier/guard，增加准确的跨线程 fault injection。红测（改 Gate、未改 preview/replay 退出检查）3 项中 1 正 2 红：预览解析后未二次验权、回执命中路径未二次验权。修复两处后绿测 11/11（原候选4+真实守卫4+中途撤权3）及共享 contract 3/3，OFF 各0，两个 exit0。中途撤权测试：真 barrier 在落账前失效则 9 表全空；落账后失效则禁止回执交付，重登再 reconcile 得同一回执且不重复写。上述仅 test-only 权限合成对象，不证明真实 Accounts/Vault 或真实提交故障边界。
- 下列日志均保存在独立工作树 .p0/sport-isolation，SHA256 是原始 Windows 文件：
  - candidate.log 622626db8c739a1642637bd35b5be6284798d5153f1818df44471b493232f1a5
  - default.log a751b52552e268f7f7bf93af0cbd262f45f0c4c625ad64f5cda7dbbabfe85793
  - real_guard.log 13ff5a69fdf0af7f24598a76c82a9b7bbc01d49299336af66ddbD211d4dfbff
  - guard-red.log f77eb069889c2683c4ce691665c4c77afd771dee5427d77818578e17e6cb2582
  - guard-green.log 85b590840f7ff9d63c4980d02634047fb401a1bec903477a2a2160499c885822
  - guard-default.log 544f2262af45fb4fa563c774a0c5572e04c8fb5c938ec1a9a8187b0e60fc8403

实跑的四个改动文件 checkout 字节 SHA256（Windows CRLF，因此与远端 LF 的 blob 摘要不同）：
```
c732b6dfe3059f4778dd1591655ad3e5d6a187dad5b8605982b156e1294b8945  p1/core/src/sport/access_guard_tests.rs
55f5fdfd771d463ed85262d59329b62a723a8be473436b2ce5694b21ef540d59  p1/core/src/sport/candidate.rs
2ded7a1908336b7ceadf255f00dd4ee19d2083589ffe31461d136ee14c01af01  p1/core/src/sport/candidate_tests.rs
a8276e6d05fad0e4ff5d8beebe8fb9dc587411d3638de855188525a201be8a0a  p1/core/tests/sport_candidate.rs
```

Windows 手动复现：首次在独立 worktree 内创建新 .p0/sport-isolation/{src,fixtures}（拒绝已存在的目录），复制 p1/core/Cargo.lock，按 sd02a-dot.md 的临时 manifest 写入精确 dependency（测试 path 改为 ../../p1/core/tests/...），创建 src/lib.rs 空文件，使用已准备本机 Rust/MSVC/SDK 环境。不要将 CARGO_TARGET_DIR 指向日用项目或 D6。PowerShell：
```powershell
$env:PYTHONUTF8='1'
$h=(Resolve-Path .p0/sport-isolation).Path
$env:CARGO_TARGET_DIR="$h/target"
$env:CARGO_BUILD_JOBS='1'
$env:SPORT_FIXTURES="$h/fixtures"
$actual=@(python -B fixtures/sport-contract/v1/encode.py "$h/fixtures")
if($LASTEXITCODE -ne 0){throw 'fixture encode'}
$expected=@(Get-Content fixtures/sport-contract/v1/fixtures.sha256)
if(Compare-Object $expected $actual -SyncWindow 0){throw 'fixture SHA mismatch'}
python -B docs/sport/inventory.py
if($LASTEXITCODE -ne 0){throw 'inventory'}
python -B docs/sport/schema_test.py
if($LASTEXITCODE -ne 0){throw 'schema test'}
cargo test --offline --manifest-path "$h/Cargo.toml" --features sport-workbench-candidate --test sport_candidate --test sport_contract -- --nocapture --test-threads=1
if($LASTEXITCODE -ne 0){throw 'candidate'}
cargo test --offline --manifest-path "$h/Cargo.toml" --test sport_candidate --test sport_contract
if($LASTEXITCODE -ne 0){throw 'OFF'}
```

**结论：仅候选隔离 Windows 原生库与真实守卫组件通过，不能视作 SD02-A 产品放行。真实成员 Vault、ActivityEvent、Windows 老 EXE、全应用构建及 backup/restore、+3200 marker 均待验证。**
