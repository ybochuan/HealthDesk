# 路线 E · F1 原生加密档案前置验收（2026-12-29）

**结论：新增真实 Rust + bundled SQLCipher native 切片 5/5，通过；完整 Windows/Core Vault、family backup/copier、普通正式格式、Android T08 非空升级/恢复及真实双端对账仍未验。** 这不是完整 F1/T08 结项，不把前期 F0 21条纯 SQLite 或20条模型重复计入。本独立分支仅本目录测试/文档，未修改任何生产源码/Schema/marker/Cargo.lock/IPC、旧档、真实凭据、真实私密数据、Windows、手机或 CI。新普通两表只是 **test-only 限域测量 fixture**，不是批准正式产品格式或完整备份。

## 1. 冻结原输入与真正 native 工具链

- 精确产品树 cae76e58754a0efd96514ecf2ce5a293b0126c17（M5–M7 及新Android CI策略已合）；frozen-sources.json 列出 32 个实读文件的 Git blob SHA、SHA-256、字节数及 **17 个精确原 Rust 文本切片的行号与 SHA**。实际预检依次验证32/32和17/17，生成原切片 crate lib.rs SHA c42a0bc1638b3e03dcde03bb153a5b8f50f2209cb869e37ce86f72c630fda01e，与真正编译输入一致。
- 原主线 p1/core/Cargo.lock SHA 98b75387a74939b202807043c811761dc473ff2483d21d58a17449ab7b61ac79。独立小 crate 只需其闭包40个官方公网 crate，逐一从 crates.io 核对原锁 checksum 后解包并逐文件检查；实际37个被选依赖 **全部原主线同 name/version/source/checksum**，没有升级/放宽或未审依赖。此目录 Cargo.lock 是独立测试 lock，SHA 3dc90b1604e83193da64eecbbfde387f8c578f3ceac233105b3a35bb85f20966，绝非产品 lock 替换。运行双套严格 offline/locked。
- 云重挂后历史共享工具目录已消失，获授权仅一次恢复官方 Rust 1.101.0 (2026-12-24 manifest SHA b750ac42a1da37e4f7cb272b27926dccfd7832a5c502ec5706a4bb9c6e1f441f)，官方固定 rustc/cargo/std 三 archive 逐一哈希，87个安装 regular bin/lib/libexec payload 逐文件核对。同一只读工具可供其他开发线复用。
- 实际从原锁编译 rusqlite0.37.0、libsqlite3-sys0.35.0 **bundled-sqlcipher-vendored-openssl** 与 openssl-src300.6.1+3.6.3，实验只增 test-only hooks instrumentation，不改原依赖文件或生产功能。运行时真实 cipher_version=4.6.1 community；实际 libsqlcipher.a、libcrypto.a、libssl.a 与测试 executable 哈希在 native-slice-evidence.json。ldd 只有 libgcc_s/libm/libc/loader，无系统 SQLite/SQLCipher/OpenSSL 动态库。不是 Python sqlite 或 mock crypto。

## 2. 已执行的五个 native 测试

| 新增实测 | 具体证据 | 保留边界 |
|---|---|---|
| actual_cipher_wrong_key_and_damage_never_rewrite | 真实原 lib.rs encrypted_db/valid_pass/discard_created/regular_path；真实文件加密 header、鉴密读取、错误口令与损坏盐拒绝，源/损坏副本 SHA/完整字节维持，create_new 拒覆盖，integrity/cipher_integrity 真执行。 | 不是完整 Vault/profile schema、Keystore、断电或真实用户档。 |
| original_scope_parser_and_reserved_header_on_native_cipher | 实际 transfer.rs RequestedScope/parse_scope_intent：Full/HealthOnly 原义保留，新 OrdinaryOnly、未来版本拒绝；原 scope_v2 的 main_reserved/temp_reserved/reject_legacy_header、原 HEADER_DDL/layout_header、原 schema_objects 真 Rust + 真 SQLCipher 文件，精确 v2 header layout 正向、无header旧布局不误拒、混合大小写 TEMP marker拦、只读字节不变。 | 旧 v2 用单 header layout fixture，不是真实完整封装、manifest/binding/Scope_v2 pack 或 family 恢复；不能称旧 Full/HealthOnly copier 已实跑。 |
| file_backed_ordinary_positive_exact_layout_and_no_probe_of_excluded_source | 两个真实加密源（普通相同，假排除 absent/present），原 encrypted_db、rusqlite hooks 的 **真实 SQLite authorizer** 允许仅 ordinary_fact 两字段，拒 metadata/排除存在性查询（在已鉴密后安装）；源读列轨迹相等、正常 denied=0，主动 metadata negative 被拒；真实 SQLCipher 生成新独立两表 fixture、密码正向读/错密拒、exact schema/digest/逻辑行相等，旧原 header reader 拒新 marker，新 fixture reader 反向拒旧布局、源和各 artifact 失败前后完整字节不变。 | 仅一普通合成域与一个中性排除哨兵；未调用实际生产全量 copier、未覆盖真实普通对象全集、未检查/写真实私密表，不比较不同随机盐的加密 bytes 必须相等。新 marker 仅测试，未绑定产品。 |
| draft_reader_exact_shape_tamper_and_revoked_stage_are_rejected | 真加密副本额外表、摘要篡改、错误 row 拒；gate 第二次（事务写入后、commit前）撤销，test-only stage事务退出、原 discard_created清理独占新文件，无半产物，原 artifact 保全。 | 不是正式 staging::Writer/原子发布事务或真实用户锁屏/断电。 |
| original_rust_partition_and_receipt_sql_on_cipher_no_live_ack | 实际 r3_delivery::historical_scope、原 ingest_ledger::DeviceOrigin/fact_ns/receipt_ns、原DDL/原 receipt SELECT：原 owner partition/generation查得到，同一partition下一generation receipt查不到，新owner/member partition查不到，原同fact在不同receipt代次唯一约束拒，事务rollback，真加密文件回读/完整字节保全。 | 合成原SQL行不是经真实 R3 validate_payload/verified_payload/head chain/device_counts 完整校验；不签任何ACK、授权、网络、自动重发或新绑定。 |

**真实 RED→GREEN：** 原 Rust切片和真实 bundled SQLCipher 保持，先使用普通 fixture 函数的故意缺实现 stub，初次实际编译 1m35s，3 passed / 2 failed（只新普通正向/撤权测试失败）exit101，RED log SHA f2aa4950e639d7ff30c02e8bd2bcbef2f9e0628b9e813e65fa577a307ed1576b。补 test-only probe、额外 gate撤销检查后使用同锁同 native cache，真正执行全部5项：5 passed / 0 failed / 0 ignored，4.93s，exit0，GREEN log SHA a33b756b052096231a6391088f6bbe1459a5b93590be3fa7d89c2e3bde62da90。错误口令/损坏页的 SQLCipher HMAC 日志为预期 synthetic negative；无真实内容。测试源 SHA bd6f289428b4ae46046418d1bf5bfbd8d79c867b6a46e13430e68c46e8eb3778。所有证据是 native slice 5项新增，不重复累计旧 F0/T08 模型。

## 3. 完整 Core 的真实测试入口已经冻结，尚未编译和执行

native_archive_tests.rs 是 **未来独立完整 Core test-only 模块**（不编入正常项目；只在 Git archive 的隔离复制件临时追加 cfg(test) 模块声明）。本云虽恢复了 Rust 和真 SQLCipher，完整原 p1/core 依赖 Tauri2/wry/GTK3/WebKitGTK4.1/libsoup3/JSC4.1、OCR 等。云宿主实际 pkg-config 四项缺失，未安装系统依赖或从云移用 Windows；因此下列3项 **UNRUN_UNCOMPILED**，不假称已通过或类型编译：

1. actual_v1_and_scoped_v2_member_copiers_keep_legacy_meaning：实际 Vault/create ordinary + 已有 synthetic opaque private-envelope fixture，真正原 Vault::backup、scope_v2::pack Full/HealthOnly、verify_scope、旧读者拒新 probe/新 reader 拒旧、原 archive 及 source 完整 bytes 维持。旧 Full/HealthOnly 保持原来含独立 envelope 的含义，不重解释、不改真实私密授权。
2. actual_scoped_family_restore_keeps_old_receipt_and_remaps_owner：原 Accounts backup_scoped_family/restore_scoped_family、真正原 ingest_ledger::commit_tx/file-backed verified full ledger copy/device_counts、错误密码/旧路径模式拒绝、新账号与成员 remap、原回执定位 vs 新代次新owner 不等；不是真实授权/ACK。
3. draft_ordinary_sqlcipher_probe_noninterference_and_legacy_refusal：真实已鉴密 Vault 源的普通 measurement/audit 列读 trace、原 schema gate 与真 SQLCipher 新 probe 读/写、旧格式拒绝、篡改副本保全；只是试验有限域，不是正式普通新格式。

完整宿主另核真实旧既有测试 accounts::family_backup_tests、p4_weather_history::scope_v2::tests、ingest_ledger::tests、r3_delivery::tests 中原 family 选择/错密/盘满/进程中断/旧版、真正账本复制与 R3 授权回执的用例。既有真实用例属于回归，不冒充新完成范围。完整测试须真实执行并独立审查，在用户授权的合成宿主/原档副本；若代码、锁、平台依赖失败，保留红灯，不修改生产代码绕过。

## 4. 复跑（不写源工作树、不自动联网）

运行脚本需要 Python3.12+。用完整授权 Git checkout 的冻结commit或32文件精确导出根。默认 preflight 实际已执行，32文件/17片段、37锁身份、40 vendor档案与87工具payload校验均成功；当前完整Linux Core 缺依赖明确报告。

~~~sh
python3 run_native.py --source-repo /path/to/authorized/HealthDesk --mode preflight
# 如已有经审核的 .crate，重用，不重复下载；缺失直接停
python3 prepare_vendor.py --archives /path/to/verified/crates --out /new/isolated/vendor-root
# 仅显式 --download 才从官方公网取缺失的固定40件。不会访问生产仓库。
python3 run_native.py --source-repo /path/to/authorized/HealthDesk --mode slice \
  --tool-bin /path/to/verified-rust/prefix/bin --vendor-root /path/to/verified/vendor-root --out /new/synthetic/evidence
# --source-root /path/to/exact-source-export 也可作 preflight/slice
~~~

--tool-bin slice 仅接受对应 2026-12-24官方 manifest/三 archive/87 bin/lib/libexec payload (含 rustc/cargo exact SHA)；独立 offline 构建临时 CARGO_HOME/TARGET、锁全程重验，证据目录必须新建。此脚本 preflight、source assembly、vendor 和 tool验证均已真实执行；实际 RED/GREEN 使用等同冻结输入和独立离线cargo命令，不冒称重新完整执行此新包装器。新 --mode slice 可复验5项。

完整原 Core（当真正独立宿主具备原依赖时）：

~~~sh
python3 run_native.py --source-repo /path/to/authorized/HealthDesk --mode full-core \
  --tool-bin /path/to/authorized/rust/bin --cargo-home /path/to/dedicated/offline/cargo-cache \
  --out /new/full-core-synthetic-evidence
~~~

全量测试入口从 Git archive 提取固定产品树，不写用户checkout；test-only rusqlite/hooks 只为 source read authorizer，不改生产 Cargo.toml/锁，--locked --offline --no-default-features。若缺完整依赖，直接BLOCKED；只在明确新 evidence目录保留真实输出。禁止读取真实私密、用户档案或授权令牌。

**推进边界：** 真实完整 Core/F1 还需通过上述测试、全量普通 domain allowlist/copier/schema/独立格式审批、实际 old/new 执行件拒绝且保全、源/目标私密非干涉与全组原生历史 receipt proof。Android T08 仍需真正同包同签递增版本、SQLCipher非空 Room v6 八基础表与M5/M6 lazy布局、Keystore/错密/失钥/墓碑/unknown送达、防重复及明确恢复的手机/桌面真实验收；本5项不能替代。
