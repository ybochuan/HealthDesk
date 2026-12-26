# W-S3-B2 · 归档 scope v2 元数据与旧路闭锁（首轮边界）

基线 `2a2cde7d0695dcab0698a577e32d23e629de8f78`，参照[B1完整证据和已审scope v2方向](w12-scope-s3b1-evidence.md)。仅隔离 SQLCipher 合成档案/代码，不触及个人真实档案、真实供应商、主线、日用安装。所有新 scope 仍无真实写入/恢复入口，后续 metadata helper 与受权源/目标 copia/家庭清单独立。

## 实际旧路径漏洞与最小边界

- `profile_schema` 旧版只校验 W12 和几个已知域，普通档案可被插入新 `member_archive_scope_v2` 并仍被当 live 打开；旧普通备份完整性核验也会无视新 header、报告“成功”。旧 Full raw-copy 遇未知范围对象最终布局拒绝，但已经创建了目标 SQLCipher 临时文件。B2 必须让 archive-only scope 与新元数据唯一权威明确分流，不能默认为 Full。
- 新 `scope_v2::reject_legacy_header` 拒绝 main/temp schema 中整个大小写不敏感的 `member_archive_scope_*`保留对象（表、视图、索引、关联触发器及未来版本，即便 header 样子合法）；`profile_schema` 在任何档案迁移/初始化前调用，旧 Full preflight/manifest/domains/verify_backup/check_known 亦防止直接脚本/内部 raw Connection 越过 `open`。不创建/发布目标，不删/改可疑源密文。正常旧无 W12 v1 和已有 W12 v1 不改清单；B1 的显式 Full/HealthOnly/HealthOnlyRestore 均按原闭锁边界。此阶段旧 read-only 路径也禁止打开新 v2 header，待真正 v2 专用读取/范围计划后单独接入。

## 原生真实证据（小批保全）

- 当前隔离Linux实际SQLCipher核心，Rust 1.101.0，锁定依赖；与 B1 相同，仅临时副本剔除 Tauri GUI/rapidocr-core、tauri-build、构建脚本及1个依赖OCR模型的引擎测试/2行lib OCR接口；产品 Cargo 及 OCR 文件无改动，系统 OpenSSL 3.5.10，独立 target。原产品空缓存 `cargo check --locked --offline --manifest-path p1/core/Cargo.toml` exit101 缺 argon2；未完整 GUI/OCR/Windows。实际日志 SHA256 `44971f478979ae8363acfd6b8f575762a25f6e2aefde94a6369a464eb0bad4c2`。
- 真实 RED：仅初始3项实际行为测试，`cargo test --manifest-path <隔离副本>/p1/core/Cargo.toml --lib w12_s3b2_ -- --test-threads=1`，exit101，0/3、2.14s；旧设置核验/live打开本应拒绝实际成功（lines210、188），raw legacy preflight 尾部目标存在（line234）。日志 SHA256 `7dfdd4afa674e842ec9042d3d78f294b8e78d9dd8d4f9813e511f0f0cb8fa2d1`。
- 真实 GREEN：同步4个实际W12修改文件（lib.rs 仅临时OCR入口剔除），`cargo test --locked --offline --manifest-path <隔离副本>/p1/core/Cargo.toml --lib w12_s3b2_ -- --test-threads=1` exit0，3/3，0失败/忽略、623过滤，2.28s。实际 live/普通旧备份核验/错误目标创建全部闭锁，保留原/恶意副本 bytes，普通原v1备份核验通过。日志 SHA256 `a26d4f601ecbeae6480f431603400d14d268220d4c8753b0cf336f497b61cf7e`。
- 本首轮只保全旧路/Live隔离真实GREEN。随后严格一行归档header、规范字段/指针与完整性校验、独立合成 metadata 读写实验和其他权限/范围验收另行补充。本批不改动旧清单、不开放B3加密部分复制、接收者或生产许可。
