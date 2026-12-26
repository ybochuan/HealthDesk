# W-S3-B2 · 归档 scope v2 元数据与旧路闭锁（首轮边界）

基线 `2a2cde7d0695dcab0698a577e32d23e629de8f78`，参照[B1完整证据和已审scope v2方向](w12-scope-s3b1-evidence.md)。仅隔离 SQLCipher 合成档案/代码，不触及个人真实档案、真实供应商、主线、日用安装。所有新 scope 仍无真实写入/恢复入口，后续 metadata helper 与受权源/目标复制/家庭清单独立。

## 实际旧路径漏洞与最小边界

- `profile_schema` 旧版只校验 W12 和几个已知域，普通档案可被插入新 `member_archive_scope_v2` 并仍被当 live 打开；旧普通备份完整性核验也会无视新 header、报告“成功”。旧 Full raw-copy 遇未知范围对象最终布局拒绝，但已经创建了目标 SQLCipher 临时文件。B2 必须让 archive-only scope 与新元数据唯一权威明确分流，不能默认为 Full。
- 新 `scope_v2::reject_legacy_header` 拒绝 main/temp schema 中整个大小写不敏感的 `member_archive_scope_*`保留对象（表、视图、索引、关联触发器及未来版本，即便 header 样子合法）；`profile_schema` 在任何档案迁移/初始化前调用，旧 Full preflight/manifest/domains/verify_backup/check_known 亦防止直接脚本/内部 raw Connection 越过 `open`。不创建/发布目标，不删/改可疑源密文。正常旧无 W12 v1 和已有 W12 v1 不改清单；B1 的显式 Full/HealthOnly/HealthOnlyRestore 均按原闭锁边界。此阶段旧 read-only 路径也禁止打开新 v2 header，待真正 v2 专用读取/范围计划后单独接入。

## 原生真实证据（小批保全）

- 当前隔离Linux实际SQLCipher核心，Rust 1.101.0，锁定依赖；与 B1 相同，仅临时副本剔除 Tauri GUI/rapidocr-core、tauri-build、构建脚本及1个依赖OCR模型的引擎测试/2行lib OCR接口；产品 Cargo 及 OCR 文件无改动，系统 OpenSSL 3.5.10，独立 target。原产品空缓存 `cargo check --locked --offline --manifest-path p1/core/Cargo.toml` exit101 缺 argon2；未完整 GUI/OCR/Windows。实际日志 SHA256 `44971f478979ae8363acfd6b8f575762a25f6e2aefde94a6369a464eb0bad4c2`。
- 真实 RED：仅初始3项实际行为测试，`cargo test --manifest-path <隔离副本>/p1/core/Cargo.toml --lib w12_s3b2_ -- --test-threads=1`，exit101，0/3、2.14s；旧设置核验/live打开本应拒绝实际成功（lines210、188），raw legacy preflight 尾部目标存在（line234）。日志 SHA256 `7dfdd4afa674e842ec9042d3d78f294b8e78d9dd8d4f9813e511f0f0cb8fa2d1`。
- 真实 GREEN：同步4个实际W12修改文件（lib.rs 仅临时OCR入口剔除），`cargo test --locked --offline --manifest-path <隔离副本>/p1/core/Cargo.toml --lib w12_s3b2_ -- --test-threads=1` exit0，3/3，0失败/忽略、623过滤，2.28s。实际 live/普通旧备份核验/错误目标创建全部闭锁，保留原/恶意副本 bytes，普通原v1备份核验通过。日志 SHA256 `a26d4f601ecbeae6480f431603400d14d268220d4c8753b0cf336f497b61cf7e`。
- 本首轮只保全旧路/Live隔离真实GREEN。随后严格一行归档header、规范字段/指针与完整性校验、独立合成 metadata 读写实验和其他权限/范围验收另行补充。本批不改动旧清单、不开放B3加密部分复制、接收者或生产许可。

## 第二轮：唯一 scope v2 元数据合同（实际加密合成验证）

- 精确归档专用 SQL DDL 沿用 B1 §6：`member_archive_scope_v2(slot,payload,digest)`，STRICT、slot 恒等 1、payload 1–131072 bytes、digest 小写64 hex；实际 reader 对 SQLite 系统对象逐项比原生固定 DDL（包括该表附属索引/trigger/views、整个保留前缀）、实际单行及 TEXT 类型；额外 main/core schema、任意 temp 对象、attached DB 均拒绝。真实 SQLCipher 文件头非 plaintext、存在 cipher integrity/SQLite/FK检查，且从 native owner 拥有的 Connection 验证；新 helper 现在仍不接文件选择/IPC/外部包发布，不能代替未来真实 staged-file lease 验证。
- Canonical JSON 唯一字段顺序和 closed enum，`format="HealthDesk-member-archive-scope/2"`、`version=2`、`sourceAccount/sourceMember/backupId/family/createdMs/schemaVersion/requestedScope/sourceWeather/includedWeather/coreDomains/coreDigest/includedMemberDigest`；每项还绑定独立 native expected identity/scope 与真实 core schema/version、原 typed-cell digest，不能来自同一个待验 header。绝不把 metadata 当 authority。不接受缺失、重复、未知、非规范或错类型字段；改 scope/身份后重算合法摘要仍不接受。Header 摘要严格沿用 B1 `SHA256("HealthDesk-member-archive-scope/2" || NUL || canonical JSON)`（独立测试向量输入 `{}` → `9f24a242cafda2d4ec18a0b141ca0b9a0a00e54f9d5a18d3eee16ffd2c6dec4f`），Core/实际包含域/天气有独立前缀 `HealthDesk/member-archive-scope/v2/{core,included,weather}`。含 W12 四表的 archive_kind=1、`backup_manifest` 必须完整精确等于 canonical `{"version":2,"scopeManifestDigest":"<唯一header摘要>"}`，无第二份权威或循环摘要。仅精确核对的唯一新 header 与 W12 指针字段不进入 typed-cell digest。
- 源覆盖封闭 `noWeatherPresent/completeHistory/previouslyOmitted`，请求 `full/healthOnly`。真正无 W12 的合成归档两种明确范围均有 v2 header，目标无 W12。Full+Complete 完整四域及独立 included history proof（snapshot/link/event + 状态+revision）；再次校验来源结构/事件链，并不推断转移许可。曾省略不可声明 Full。显式 HealthOnly+存在历史或 previouslyOmitted 必须固定空四表、disabled、revision=1、archive_kind=1、原件/关联/事件0行；唯一 omission reason 为 `explicitHealthOnly`。**省略归档内容与 header 都不携带任何原天气摘要、ID、数量、payload、关联或事件**；仅实际健康域摘要及固定目标空骨架纳入 includedMemberDigest。通过两份相互独立 synthetic SQLCipher 文件、真实原 Full v1 备份与原件逐字节比对验证；未复制真实健康数据，也没有实现从 Full 源提取健康域的实际 partial copier。
- 仅纯 reader 合同与固定 DDL 编入非test库；独立 CoreEvidence 的 fixture 构造器、seal_fixture 仅 `#[cfg(test)]`。测试中的独立核心证明来自 native 合成目标封装前实测 layout、typed-cell hash/expected identity/scope，不代表未来生产源→目标复制证明、接收者授权或 StageProof。**现行 member/family backup/restore 仍旧 v1/Full，显式 HealthOnly/HealthOnlyRestore 按 B1 返回 unavailable；任何 v2 header 一律被旧/live 路径拒绝，无注册的新 v2 IPC、归档写入或发布**。没有默默改写旧 v1 文件与清单。
- 测试新增6组：普通两种范围加密重开及旧路拒绝、实际旧 Full（独立合成原件＋关联）合法重建后测试封装/指针/错误范围/原件保全、显式省略不含源天气任何内容、未知 schema/缺唯一行/额外表/索引/触发器/大小写未来表/临时表/重复及错字段/错误摘要及重算合法摘要的身份和 core篡改、曾省略 lineage 不可升级 Full及撤权失败回滚、plaintext/in-memory/attached/temp shadow 拒绝。合成包字节不含 SQL header/测试成员标记或健康备注；不声称明文 sidecar/真实产品路线已验。
- 实际 test-first RED：仅注册6组中最初4组、未实现 reader/封装结构及方法，编译失败 exit101（47 error，expected 未定义 API），日志 SHA256 `5955a0b5f760b0a0acd7242f99926f547607a05b0a72ed31c4ea8491b864a29f`。并非假称4行为用例已执行；上一节3个已知真实行为 RED 的实际失败仍是首门禁依据。
- 最终实际锁定 SQLCipher core-only `cargo test --locked --offline --manifest-path <隔离副本>/p1/core/Cargo.toml --lib w12_s3b2_ -- --test-threads=1` exit0、**9/9、0失败/忽略、623 filtered、7.24s**（包含上节三个实际首门禁）；日志 SHA256 `40a3acff4f60f27d46e973159e99ca3c366ae2ccbd768c52f32b067cb6ede519`。官方 Rustfmt 1.12.0/1.101.0 对新增/实际改元数据及 transfer.rs 检查通过；`git diff --check` exit0。新公共错误码没有引入；原 inventory 尚未随总集成处理，当前检查实际拒绝：非错误字面量 1426→1435、扫描文件132→133；未修改 baseline/规则，最终合体必须按真实 union 同步。
- 下一批 B3 要先从实际 member/family 源加密包认证、旧 v1/新 v2 read 路由、逐员 consent+recipient 与冻结源 preflight、core 白名单重建证明及未来 staged file ownership 构造独立证据；未来 keeper 必须在 seal 返回错误时销毁自身 staging、审计/commit fence、加密 family per-member manifest、备份单员不可影响共享柜及锁闭恢复。禁止把本 synthetic sealer 揭盖发布为产品入口；目前没有动态接收者、真实供应商、跨账号 Full 或 HealthOnly API 的批准实施证据。

## 最终扩展回归（同一精确冻结源码）

前一候选 `96d01fe91c8b4fefc3761b2a91a0866049c62871` / tree `841de4bf59fe4bbd73429b8be381cf7d33f72292` 已逐项读回源码与证据；此追加仅为证据，不修改实际 Rust、权限、应用或公共进度文档。

- 同一隔离的 SQLCipher core-only 副本，`cargo test --locked --offline --manifest-path <隔离副本>/p1/core/Cargo.toml --lib -- --test-threads=4`：**632项，628 passed、0 failed、4 ignored、0 filtered，129.27s，exit0**。实测覆盖本轮全部9例、W12旧Full及其受权拷贝、家庭/共享药箱、成员隔离、私密空间/原件、旧版本兼容、故障注入与中断恢复；旧原件不触碰真实用户数据。四个原有 ignored 不改动（`pre_p5_perf_recent_report_and_analysis_transport`、`w12_capacity_pressure`、`pre_p5_perf_weather_file_cache`、`previously_acquired_public_city_samples_decode`）。负控中的 SQLCipher HMAC/解密故障日志是合成故障注入，最终结果以退出码和上述总数为准。日志 SHA256 `3c8224cf141565081406de8e88ba32ccfc90bdc7bc0e573efdb21352575535c9`。
- 同一临时副本非test默认库 `cargo check --locked --offline --manifest-path <隔离副本>/p1/core/Cargo.toml --lib` exit0（27.43s），日志 SHA256 `7bb2c491318b2e03f1d64d85cff61c6ab751f1c97fccf989c4923ff3f7b4cd30`。原产品完整 Tauri/OCR/Windows 不算验证；非挂载 v2 只读内核未暴露 writer/构造器或生产 API，不把合成封装验证标作正式 WA25/实际部分备份、跨账号恢复、真实天气许可。未启动远端CI、未打开真实健康库、未改变 main/日用。
