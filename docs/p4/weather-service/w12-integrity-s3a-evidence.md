# W-S3-A · W12 历史来源完整性与当前动作许可分层

基线 `7eb372d2be82e39308937abdeaf8615653e16032`，参照独立方案 `1cd42b9849488c9a17abb1dfcff5e6c86b6c56c1` 中 [§2/§7 A 批](https://github.com/ybochuan/HealthDesk/blob/1cd42b9849488c9a17abb1dfcff5e6c86b6c56c1/docs/p4/weather-service/w12-transfer-review-v1.md)。本候选只限 A 批，不表示 WS1–W12-B/C/D/E、WA20–28 或任何生产许可通过。仅使用程序自有合成 fixture、临时加密档案。未读真实个人资料，不向任何天气供应商发请求，不启用账户服务、原件保存或公开转交。

## 实际源码追踪

- `p1/core/src/p4_weather/history/store.rs` 的 `validate_projection -> check_policy -> NativeOrigin::archival_rights` 当前同时承担持久行的数据摘要、历史来源字典和在线许可意义。撤权（fixture 自有测试 grant，非真实许可）即令 `journal::verify_all` 返回错误，因此已存在合规历史被错误归入完整性失败。
- `p4_weather_history/transfer.rs::manifest` 被 `verify_backup/check_known` 与实际复制路径共用。设置中心 `Accounts::settings_verify_backup` 对单成员/家庭的只读完整性校验不应成为新的许可判断；反之仅能校验并不授予转交许可。
- `copy_guarded` 当前 `CopyIntent::Backup/Restore` 只有全域；旧恢复不具有可核实收件人/目标账号 proof。有天气且当前许可不通过必须阻断全量，不能悄悄另走健康范围，也不能因检查成功开始备份或复制。所有来源仍为真实 deny；自有 fixture 的既有测试恢复是合成操作，不能用其扩大权利。
- `journal::Pages` 历史、Links、Reverse 投影，`resolve`、`runtime::Detail` 与新的 Link/Revive、保存授权须保留独立动作门。仅健康 Targets 不是天气内容，也不代表天气许可。普通导出、AI 和移动路由保持原封闭数据模型。
- `accounts.rs::create_member` 在注册事务提交并 `stage.registered()` 后调用 `check_stage`；`family_backup.rs` 在正式 `publish_dir` 前也调用它。当前批不得放宽这个共同的旧完整恢复关卡。后续 D 批须单独定义权威提交点/持久计划证据：合法已登记密文按完整性 proof 保留收尾，尚未发布的家庭恢复动作按当时权利/接收者授权核准。当前没有真实外部策略线性化点，不能声称已解决权威并发撤销。

## 最小执行计划与红绿测试

1. 在 `history/closeout_tests.rs` 写并实际运行三条原生 SQLCipher 负控：旧源撤权时 `store::verify` 仍验证原行但读原件、分页、关联反查/resolve、旧 fact 新写入、revive/attach 全部拒绝且行/原件/事件不变；单成员及家庭旧包仍通过完整性校验但新建/恢复 Full 全部拒绝且旧包字节不变；重新签算 payload digest 也不能自造历史 policy/terms/署名。原 h43 不修改，仍必须通过。前三个新用例在原始源码上预期前两项失败、第三项通过；实际 RED 以退出码和真实断言位置为准。
2. 分离冻结的历史来源证据与当前许可；历史证据只接受原项目已审的 authored fixture 精确 provider/product/policy/terms/credit 及原 schema、时间、源键/摘要、规范 JSON、索引、修订/作废和链接审计。未登记来源版本且自报署名不能成为可信历史；保持原件，不自动删、改写、迁移。五个真实供应商不建立历史字典或当前权利。结构/来源校验不受运行时许可撤回影响。
3. 明确 `journal::verify_all` 及 `manifest/check_known/verify_backup` 只读校验角色；操作调用点使用独立历史读取和全量复制动作校验。保持已锁定恢复和当前精确模式受限。
4. 在备份复制前/目标读回/发布绑定 receipt、恢复复制前/目标读回/proof/check_stage 重核相应动作许可。当前 CopyIntent 无明确范围或身份授权，旧 Full 无权拒绝，未实现 HealthOnly 或新跨账号路径。当前使用保守无权限错误，不将合法撤权归类为数据损坏；真正的范围/接收者错误 DTO 与产品提示在后续 B/C 与注册表统一。
5. 追加 fixture 独立撤销能力负控（archiveNew、retainExisting/display、privateBackup、authorizedFamilyRestore），不将合成许可作为真实 source authority；运行所有新增用例、h43及实际 W12 核心原有正负回归和普通导出/AI/备份原件哨兵，不降低原始 DDL/签名/时钟/成员边界。
6. 记录精确源码、真实测试命令与输出。实际 native 全体与 Windows/W12显式feature 尚须独立编译和物理验收；测试 harness 若只能编译 Linux 核心库，必须明确排除 GUI/OCR 与不能验证的功能。严禁用纯 Python/JS 模拟充当 Rust/SQLCipher 的真实证据。

## 实际首轮证据：已完成原生 RED → GREEN，扩展回归待跑完

- 基线为 `7eb372d2be82e39308937abdeaf8615653e16032`；在隔离 Linux 副本，从原产品清单剔除 Tauri、rapidocr-core、tauri-build 与相关 profile，移除副本的 build.rs、lib.rs 两行 OCR 入口和唯一 OCR 引擎测试。**没有改产品的 Cargo.toml/Cargo.lock/lib.rs/DDL**。该副本保留原版 Accounts/Vault、W12、实际 rusqlite bundled SQLCipher、所有其他库测试与夹具，未伪造 DB/会话/天气解析器。锁依赖图 558→181 包，新增或改 version/checksum 对象 0；Rust 1.101.0，Linux 系统 OpenSSL 3.5.10（`OPENSSL_NO_VENDOR=1`），独占 target。
- 原产品 `cargo check --locked --offline --manifest-path p1/core/Cargo.toml` exit 101 缺 argon2（原始空缓存；尚未编译本体 GUI/OCR）。日志 SHA256 `0f96fcc167a3e351129529fa8893888c6da55083af0d30177053d249ad4c7517`。
- **实际 RED**：在隔离副本上 `cargo test --manifest-path <隔离副本>/p1/core/Cargo.toml --lib w12_s3_ -- --test-threads=1`，exit101，1/3 通过，2/3 在新增断言真实失败：`closeout_tests.rs:205:72` 历史完整性验证、`245:87` 已有成员包设置页完整性核验均返回 `input.invalid`；伪造来源 policy/terms/署名并重算摘要负控通过；实际测试4.33s。日志 SHA256 `f48d281057f028f4e2610b4a1c85ee3debb70290c34ffeb0ea9e515532d86fda`。
- **实际 GREEN**：同期隔离副本仅同步本候选本轮六个原生 W12 文件并逐文件 cmp，`cargo test --locked --offline --manifest-path <隔离副本>/p1/core/Cargo.toml --lib w12_s3_ -- --test-threads=1`，exit0，3/3，0失败/忽略，613过滤，5.59s。日志 SHA256 `3701c3a27512b410016d5382254b8b902071543e2d69579d83e27d5fe500816d`。
- 当前变更：`HistoricalSource` 固定版本证据类型不再依赖 `NativeOrigin` 是否编入；只认现有 authored fixture 精确字段，并继续验证全部结构、时间、摘要、索引及审计。Release 能进行只读完整性检查，不增加任何读取/新增/复制/供应商权限或 producer。历史证据元数据不是实际供方签发证明；未知来源拒绝，不删除原密文。当前动作仍由仅程序自有测试/隔离候选的封闭 gate 决定，普通 Release/五真实来源保持全部拒绝。
- `verify_all` 独立于当前授权；`verify_for_action` 对现有读、写/新增关联、备份、旧全量恢复单列边界，切勿用 manifest 校验等同授权。旧全量恢复没有接收者 proof，合成路径保守同时需 privateBackup、familyRestore、retain；真实来源仍关闭。完整备份/恢复拒绝时返回已有 generic `internal.unavailable`，不是 `input.invalid`；明确范围 DTO/HealthOnly、动态供应商权利/受权接收者、真实权威提交点和前端文案尚未实现。
- 本条保全的是以上3/3真实GREEN的精确源码，后续逐权限、收据、历史全量、原生恢复与egress回归另补，不能先把它们写为通过。未完整Tauri编译、未Windows实机、未合主线、未开真实服务、未运行完整远端CI。

## 实际第二轮扩展证据（首轮产品源码 5 文件未改；仅追加测试）

2026-12-26：在同一精确 Linux SQLCipher 原生隔离副本上，追加逐能力撤销/证据互不替代、撤销后历史游标不复活、受限来源空关联/不存在 ID 不泄漏存在性、已有单次收据撤权失败后不可重放、新收据允许一次确认。分别验证 archiveNew 撤销但 read 和 Full 备份、受控自有 fixture 家庭恢复仍可进行，恢复后 W12 disabled；display、retainExisting、privateBackup、familyRestore 分别撤销时按旧动作矩阵拒绝。所有许可仍仅限程序自有合成数据，旧 Full 同号/不同号无接收者区别时保守要求两个转移许可，不是新受信接收机制。

以下每个命令以相同锁依赖副本、`cargo test --locked --offline --manifest-path <隔离副本>/p1/core/Cargo.toml --lib <filter> -- --test-threads=2` 执行；统计有重叠，**不相加当成独立验收项**。

| filter / 命令 | 实际结果 | 日志 SHA256 |
| --- | --- | --- |
| `p4_weather::history` | exit0，32 passed（含新增5条全部）、0 failed、1原有容量压力 ignored，585过滤，21.92s | `67280b57c252e7822d40df5d3191d7ef4891db47e964b9514e05bcba738bcf30` |
| `w12` | exit0，25 passed，0 failed，1原有压力 ignored，592过滤，27.86s。包括 H41诊断哨兵、实际恢复登记及校验摘要、备份绑定中断、家庭预算/布局校验。 | `8a1698547968aef03bfda8d23c4bdb038d43c69816f7380de07d5fef3a54604f` |
| `consent_binds_exact_http_bytes_locators_stay_local_and_publication_once` | exit0，1/1，0.82s。现存合成 W12 哨兵不进入实际 AI evidence/本地合成 HTTP 传输；未联系真实 AI 供应商。 | `858212ffcca6ec3b2c24e636d094a22318485343cb30e51b5cc8dc4d0a3bbc4d` |
| `standard_mtls_pair_and_one_shot_receipt_requires_desktop_confirmation` | exit0，1/1，2.85s。现存合成 W12 哨兵不进入 R3 本地合成 mTLS提交错误、pending / committed receipt，旧授权拒绝。 | `5332c815d1eaa30304849f0f25a2afe62be31b8cf57af9c63b621e1c17a66f5f` |
| `cargo check --locked --offline --manifest-path <隔离副本>/p1/core/Cargo.toml --lib`（非 test 默认） | exit0，25.11s；无 fixture producer 编入的 Linux 默认核心可编译，不等同 Windows Release/显式候选构建。 | `c41206e97c78d0590bcbc559c6c4287405bf33b0d8fb783b509c1822f5f992ca` |

实际运行 `node p1/web/scripts/error-codes.mjs --check` exit0（104码、26域、65旧字面量0遗留、490 non-error literals /132 files），未更改公共错误码或弱化扫描。`git diff --check` exit0。未运行显式压力用例，额外权限检查的性能回归需在最终整合和物理 Windows 独立测量。原实际产品 GUI/OCR Cargo 本体未完整编译；禁止以这份 Linux 核心验证替代。

### 剩余 egress 观察（非本批新增）

普通 `export.rs::Vault::export_snapshot` 仍是既有 Session 的固定健康投影，不开放 W12；本批没有将存储完整性接口接入普通导出。需要单列 WA27：现有 `prepare_export/commit_export` 接收 renderer 自报的通用 `ExportData.headers/rows/scope`，执行 shape、摘要、stamp、会话/时效校验而未从 native 健康字段重新生成导出内容。因此正常现有导出链路未新增 W12，但不应宣称已有可信 native 机制可阻止恶意 renderer 在此前合法读到原始内容后自填任意导出行。后续需以真实健康导出选择及原生投影/受权派生导出契约修补并做哨兵负控；本批只限 W12，不更改通用 writer/前端产品逻辑。
